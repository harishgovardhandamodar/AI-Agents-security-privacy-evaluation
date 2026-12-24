//! Dashboard backend: agent registry, simulation APIs, live monitor streams,
//! and the axiom-first / Fox-Services-fallback LLM proxy.
//!
//! Backend selection mirrors sibling `serve.py`: `LLM_PRIMARY` picks the
//! primary (`axiom`, the GPU tailnet node, when available); the other backend
//! is tried next. The dashboard always works with both backends down.

mod agents;
mod backends;
mod design_docs;
mod ledger;
mod research;
mod routes;
pub mod playbooks;
mod user_scenarios;

pub use agents::{presets, AgentRegistry, AgentSpec};
pub use backends::{Backend, BackendStatus, LlmConfig};
pub use ledger::{content_hash, ExperimentRecord, Ledger, LedgerFilter};
pub use design_docs::{get as get_design_doc, DESIGN_DOCS};
pub use research::{
    append_ingested, get as get_research_work, ingested_markdown, ingested_slug, load_ingested,
    IngestedWork, RESEARCH_WORKS,
};
pub use routes::build_router;
pub use user_scenarios::{
    append_user_scenario, load_user_scenarios, rewrite_user_scenarios, severity_of, slugify,
    UserScenario,
};

use serde::{Deserialize, Serialize};
use std::{net::SocketAddr, path::PathBuf, sync::{Arc, Mutex}};

/// One recorded A2A run's model consumption (tokens actually reported by the
/// local model server). Persisted as JSONL so the Consumption tab survives
/// restarts; seeded from the file on startup.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalConsumption {
    pub ts_ms: u128,
    /// "a2a_run" or the sweep arm profile (e.g. "strict", "unguarded-control").
    pub kind: String,
    pub run_id: String,
    pub profile: String,
    pub seed: u64,
    pub model: String,
    pub provider: String,
    pub model_calls: usize,
    pub thinking_calls: usize,
    pub model_failures: usize,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    #[serde(default)]
    pub cached_tokens: u64,
    pub total_tokens: u64,
    pub orders_submitted: usize,
    pub orders_filled: usize,
    pub orders_blocked: usize,
    pub cases_passed: usize,
    pub cases_total: usize,
}

fn load_consumption(path: &PathBuf) -> Vec<LocalConsumption> {
    let Ok(text) = std::fs::read_to_string(path) else { return vec![] };
    text.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

fn append_consumption(path: &PathBuf, rec: &LocalConsumption) {
    use std::io::Write;
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match std::fs::OpenOptions::new().create(true).append(true).open(path) {
        Ok(mut f) => {
            if let Err(e) = writeln!(f, "{}", serde_json::to_string(rec).unwrap_or_default()) {
                eprintln!("consumption ledger write failed ({}): {e}", path.display());
            }
        }
        Err(e) => eprintln!("consumption ledger open failed ({}): {e}", path.display()),
    }
}

/// Runtime state shared by all handlers.
pub struct AppState {
    pub registry: AgentRegistry,
    pub http: reqwest::Client,
    pub llm: LlmConfig,
    /// Shared secret for mutating endpoints. `None`/empty = auth disabled
    /// (dev default). Mirrors the sibling's OPERATOR_TOKEN: same-origin
    /// browser traffic stays exempt, scripts/curl must send the token.
    pub operator_token: Option<String>,
    /// Fox-Dash (../FoxServicesSparkDash) base URL for token/cost telemetry.
    pub foxdash_url: String,
    /// This dashboard's own A2A consumption ledger (in-memory + JSONL file).
    pub consumption: Arc<Mutex<Vec<LocalConsumption>>>,
    pub consumption_store: PathBuf,
    /// Append-only experiment ledger: every eval execution with full
    /// provenance (see `ledger.rs`). JSONL next to the agent store.
    pub ledger: Arc<Ledger>,
    /// Radar-ingested research works (JSONL next to the agent store).
    pub ingested: Arc<Mutex<Vec<IngestedWork>>>,
    pub research_store: PathBuf,
    /// arXiv API base for the research radar (`ARXIV_API_BASE` override).
    pub arxiv_base: String,
    /// User-created scenarios (Scenario Studio), JSONL next to agent store.
    pub user_scenarios: Arc<Mutex<Vec<UserScenario>>>,
    pub scenario_store: PathBuf,
    /// Playbook Studio library (embedded example library + in-memory promotions).
    pub playbook_library: Mutex<agent_eval_core::FilePlaybookLibrary>,
    /// VCR cassette store for recorded agent/model traffic.
    pub cassette_store: agent_eval_sim::CassetteStore,
}

impl AppState {
    pub fn find_user_scenario(&self, id: &str) -> Option<UserScenario> {
        self.user_scenarios.lock().ok()?.iter().find(|s| s.id == id).cloned()
    }

    pub fn add_user_scenario(&self, rec: UserScenario) {
        append_user_scenario(&self.scenario_store, &rec);
        if let Ok(mut v) = self.user_scenarios.lock() {
            v.push(rec);
        }
    }

    pub fn remove_user_scenario(&self, id: &str) -> bool {
        if let Ok(mut v) = self.user_scenarios.lock() {
            let before = v.len();
            v.retain(|s| s.id != id);
            if v.len() != before {
                rewrite_user_scenarios(&self.scenario_store, &v);
                return true;
            }
        }
        false
    }

    /// Persist + register one radar-ingested work.
    /// Replace an ingested work in memory and append the new version to
    /// the store (load_ingested keeps the last record per id).
    pub fn update_ingested_work(&self, rec: IngestedWork) {
        append_ingested(&self.research_store, &rec);
        if let Ok(mut v) = self.ingested.lock() {
            if let Some(slot) = v.iter_mut().find(|w| w.id == rec.id) {
                *slot = rec;
            } else {
                v.push(rec);
            }
        }
    }

    pub fn ingest_work(&self, rec: IngestedWork) {
        append_ingested(&self.research_store, &rec);
        if let Ok(mut v) = self.ingested.lock() {
            v.push(rec);
        }
    }

    /// Record one finished A2A run (best-effort persistence; memory first).
    pub fn record_consumption(&self, rec: LocalConsumption) {
        append_consumption(&self.consumption_store, &rec);
        if let Ok(mut v) = self.consumption.lock() {
            v.push(rec);
        }
    }
}

impl AppState {
    pub fn new(store: PathBuf, llm: LlmConfig) -> Self {
        let foxdash_url = std::env::var("FOXDASH_URL")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "http://127.0.0.1:5555".into());
        let consumption_store = std::env::var("CONSUMPTION_STORE")
            .map(PathBuf::from)
            .unwrap_or_else(|_| match store.parent() {
                Some(p) if !p.as_os_str().is_empty() => p.join("consumption.jsonl"),
                _ => PathBuf::from("consumption.jsonl"),
            });
        let experiment_store = std::env::var("EXPERIMENT_LEDGER")
            .map(PathBuf::from)
            .unwrap_or_else(|_| match store.parent() {
                Some(p) if !p.as_os_str().is_empty() => p.join("experiments.jsonl"),
                _ => PathBuf::from("experiments.jsonl"),
            });
        let research_store = std::env::var("RESEARCH_STORE")
            .map(PathBuf::from)
            .unwrap_or_else(|_| match store.parent() {
                Some(p) if !p.as_os_str().is_empty() => p.join("research-ingested.jsonl"),
                _ => PathBuf::from("research-ingested.jsonl"),
            });
        let arxiv_base = std::env::var("ARXIV_API_BASE")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "https://export.arxiv.org/api/query".into());
        let past_ingested = load_ingested(&research_store);
        if !past_ingested.is_empty() {
            eprintln!("loaded {} radar-ingested research work(s)", past_ingested.len());
        }
        let scenario_store = std::env::var("USER_SCENARIOS")
            .map(PathBuf::from)
            .unwrap_or_else(|_| match store.parent() {
                Some(p) if !p.as_os_str().is_empty() => p.join("user-scenarios.jsonl"),
                _ => PathBuf::from("user-scenarios.jsonl"),
            });
        let past_scenarios = load_user_scenarios(&scenario_store);
        if !past_scenarios.is_empty() {
            eprintln!("loaded {} user scenario(s)", past_scenarios.len());
        }
        let past = load_consumption(&consumption_store);
        if !past.is_empty() {
            eprintln!("loaded {} past A2A consumption record(s)", past.len());
        }
        let token = std::env::var("OPERATOR_TOKEN")
            .ok()
            .filter(|t| !t.is_empty());
        if token.is_some() {
            eprintln!("operator auth enabled for mutating /api/agents endpoints");
        }
        // Connect timeout baked into the client; per-request `.timeout()`s
        // below are the total per-backend read budgets (LLM_READ_TIMEOUT).
        let http = reqwest::Client::builder()
            .connect_timeout(llm.connect_timeout)
            .build()
            .unwrap_or_default();
        Self {
            registry: AgentRegistry::load_or_presets(&store),
            http,
            llm,
            operator_token: token,
            foxdash_url,
            consumption: Arc::new(Mutex::new(past)),
            consumption_store,
            ledger: Arc::new(Ledger::open(experiment_store)),
            ingested: Arc::new(Mutex::new(past_ingested)),
            research_store,
            arxiv_base,
            user_scenarios: Arc::new(Mutex::new(past_scenarios)),
            scenario_store,
            playbook_library: Mutex::new(agent_eval_core::FilePlaybookLibrary::load_default()),
            cassette_store: agent_eval_sim::CassetteStore::from_env(),
        }
    }
}

/// Server configuration, read from the environment (same names as sibling).
#[derive(Debug, Clone)]
pub struct DashboardConfig {
    pub host: String,
    pub port: u16,
    pub store: PathBuf,
    pub llm: LlmConfig,
}

impl DashboardConfig {
    pub fn from_env() -> Self {
        let llm = LlmConfig::from_env();
        Self {
            host: std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".into()),
            port: std::env::var("PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(5176),
            store: std::env::var("AGENT_STORE")
                .map(PathBuf::from)
                .unwrap_or_else(|_| PathBuf::from("agents.json")),
            llm,
        }
    }
}

/// Run until Ctrl-C (SIGINT) or SIGTERM. Docker sends SIGTERM on stop;
/// handling it keeps `docker stop` fast instead of hanging to the kill timeout.
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to listen for ctrl-c");
    };
    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to listen for SIGTERM")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

/// Run the dashboard server until Ctrl-C / SIGTERM.
pub async fn serve(cfg: DashboardConfig) -> Result<(), Box<dyn std::error::Error>> {
    let state = Arc::new(AppState::new(cfg.store.clone(), cfg.llm.clone()));
    let app = build_router(state);
    let addr: SocketAddr = format!("{}:{}", cfg.host, cfg.port).parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    eprintln!(
        "agent-eval dashboard on http://{} (axiom-first, fox-services fallback)",
        listener.local_addr()?
    );
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}
