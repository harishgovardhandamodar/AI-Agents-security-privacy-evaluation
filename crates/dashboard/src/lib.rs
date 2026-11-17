//! Dashboard backend: agent registry, simulation APIs, live monitor streams,
//! and the axiom-first / Fox-Services-fallback LLM proxy.
//!
//! Backend selection mirrors sibling `serve.py`: `LLM_PRIMARY` picks the
//! primary (`axiom`, the GPU tailnet node, when available); the other backend
//! is tried next. The dashboard always works with both backends down.

mod agents;
mod backends;
mod design_docs;
mod research;
mod routes;

pub use agents::{presets, AgentRegistry, AgentSpec};
pub use backends::{Backend, BackendStatus, LlmConfig};
pub use design_docs::{get as get_design_doc, DESIGN_DOCS};
pub use research::{get as get_research_work, RESEARCH_WORKS};
pub use routes::build_router;

use std::{net::SocketAddr, path::PathBuf, sync::Arc};

/// Runtime state shared by all handlers.
pub struct AppState {
    pub registry: AgentRegistry,
    pub http: reqwest::Client,
    pub llm: LlmConfig,
    /// Shared secret for mutating endpoints. `None`/empty = auth disabled
    /// (dev default). Mirrors the sibling's OPERATOR_TOKEN: same-origin
    /// browser traffic stays exempt, scripts/curl must send the token.
    pub operator_token: Option<String>,
}

impl AppState {
    pub fn new(store: PathBuf, llm: LlmConfig) -> Self {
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
