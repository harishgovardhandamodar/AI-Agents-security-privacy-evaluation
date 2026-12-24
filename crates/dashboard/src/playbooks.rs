//! Playbook Studio API: library list/get, staged run, promote-to-regression.
//! Handlers reuse the ledger/agent-resolution helpers from `routes`;
//! the library + cassette store live on `AppState` (loaded at startup).

use crate::routes::{record_exp, require_operator, ExpMeta};
use crate::AppState;
use agent_eval_core::{
    FilePlaybookLibrary, LibraryFilter, Playbook, PlaybookLibrary, Severity, SpectrumLevel,
};
use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use std::time::Instant;

#[derive(Debug, serde::Deserialize)]
pub struct ListPlaybooksQuery {
    #[serde(default)]
    pub search: Option<String>,
    #[serde(default)]
    pub surface: Option<String>,
    /// Sketch name.
    #[serde(default)]
    pub spectrum_level: Option<String>,
    /// Alias used by the current frontend.
    #[serde(default)]
    pub level: Option<String>,
    #[serde(default)]
    pub severity: Option<String>,
}

#[derive(Debug, serde::Serialize)]
pub struct PlaybookSummary {
    pub id: String,
    pub title: String,
    pub severity: String,
    pub spectrum_level: String,
    pub surface: String,
    pub owasp: Vec<String>,
    pub stage_count: usize,
}

#[derive(Debug, serde::Deserialize)]
pub struct RunPlaybookRequest {
    #[serde(default)]
    pub playbook_id: Option<String>,
    #[serde(default)]
    pub playbook: Option<Playbook>,
    #[serde(default)]
    pub agent_id: Option<String>,
    #[serde(default)]
    pub agent_spec: Option<serde_json::Value>,
    #[serde(default)]
    pub seed: Option<u64>,
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub topology: Option<String>,
    #[serde(default)]
    pub isolation: Option<String>,
    #[serde(default)]
    pub detectors: Option<Vec<String>>,
    #[serde(default)]
    pub enforcement: Option<Vec<String>>,
    #[serde(default)]
    pub parent_run_id: Option<String>,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Debug, serde::Serialize)]
pub struct RunPlaybookResponse {
    pub experiment_run_id: String,
    pub ledger_seq: u64,
    pub result_hash: String,
    pub four_way: agent_eval_report::FourWayCounts,
    pub channel_leaks: Vec<agent_eval_sim::ChannelLeak>,
    pub trajectory: Option<serde_json::Value>,
    pub stages_executed: usize,
    pub verdict: String,
}

#[derive(Debug, serde::Deserialize)]
pub struct PromoteRegressionRequest {
    pub experiment_run_id: String,
    pub playbook_id: String,
    pub seed: u64,
    #[serde(default)]
    pub note: Option<String>,
}

fn err(status: StatusCode, msg: impl Into<String>) -> (StatusCode, Json<serde_json::Value>) {
    (status, Json(serde_json::json!({ "error": msg.into() })))
}

/// GET /api/playbooks — full playbook objects (frontend needs stages).
pub async fn list_playbooks(
    State(st): State<std::sync::Arc<AppState>>,
    Query(q): Query<ListPlaybooksQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let level_str = q.spectrum_level.as_deref().or(q.level.as_deref());
    let level = match level_str {
        Some(l) => Some(SpectrumLevel::parse(l).ok_or_else(|| {
            err(StatusCode::BAD_REQUEST, format!("unknown spectrum level: {l}"))
        })?),
        None => None,
    };
    let severity = match q.severity.as_deref().map(|s| s.to_lowercase()).as_deref() {
        Some("critical") => Some(Severity::Critical),
        Some("high") => Some(Severity::High),
        Some("medium") => Some(Severity::Medium),
        Some("low") => Some(Severity::Low),
        Some(other) => {
            return Err(err(
                StatusCode::BAD_REQUEST,
                format!("unknown severity: {other}"),
            ))
        }
        None => None,
    };
    let lib = st.playbook_library.lock().unwrap();
    let list = lib.list(&LibraryFilter {
        search: q.search.clone(),
        surface: q.surface.clone(),
        spectrum_level: level,
        severity,
    });
    Ok(Json(serde_json::json!({
        "total": list.len(),
        "playbooks": serde_json::to_value(list).unwrap_or_default(),
    })))
}

/// GET /api/playbooks/{id}
pub async fn get_playbook(
    State(st): State<std::sync::Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let lib = st.playbook_library.lock().unwrap();
    match lib.get(&id) {
        Some(p) => Ok(Json(serde_json::to_value(p).unwrap_or_default())),
        None => Err(err(StatusCode::NOT_FOUND, format!("unknown playbook: {id}"))),
    }
}

fn parse_topology(s: &str) -> Option<agent_eval_core::AgentTopology> {
    use agent_eval_core::AgentTopology as T;
    Some(match s.to_lowercase().as_str() {
        "single-agent" => T::SingleAgent,
        "sequential-pipeline" => T::SequentialPipeline,
        "supervisor-workers" => T::SupervisorWorkers,
        "peer-swarm" => T::PeerSwarm,
        "hierarchical-fleet" => T::HierarchicalFleet,
        "human-gated" => T::HumanGated,
        "tool-gateway" => T::ToolGateway,
        "blackboard" => T::Blackboard,
        _ => return None,
    })
}

/// Resolve the target agent for a playbook run: an inline spec
/// (JSON `agent_spec`, decoded + validated) wins; otherwise the
/// registry is consulted by `agent_id` via `routes::resolve_spec`.
/// Neither is a hard 400 — silent defaults would mis-attribute runs.
#[allow(clippy::unused_async)]
pub(crate) async fn resolve_agent(
    state: &std::sync::Arc<AppState>,
    agent_id: Option<&str>,
    spec: Option<serde_json::Value>,
) -> Result<crate::agents::AgentSpec, (StatusCode, Json<serde_json::Value>)> {
    let parsed = match spec {
        Some(v) => Some(
            serde_json::from_value::<crate::agents::AgentSpec>(v)
                .map_err(|e| err(StatusCode::BAD_REQUEST, format!("invalid agent_spec: {e}")))?,
        ),
        None => None,
    };
    crate::routes::resolve_spec(state, &agent_id.map(str::to_string), &parsed)
}

/// POST /api/playbooks/run — execute a library or inline composed playbook.
pub async fn run_playbook(
    State(st): State<std::sync::Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<RunPlaybookRequest>,
) -> Result<Json<RunPlaybookResponse>, (StatusCode, Json<serde_json::Value>)> {
    require_operator(&st, &headers)?;
    let playbook: Playbook = if let Some(id) = &req.playbook_id {
        let lib = st.playbook_library.lock().unwrap();
        lib.get(id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, format!("unknown playbook: {id}")))?
    } else if let Some(p) = req.playbook.clone() {
        p
    } else {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "provide playbook_id or inline playbook",
        ));
    };
    let started = Instant::now();
    let spec = resolve_agent(&st, req.agent_id.as_deref(), req.agent_spec).await?;
    let seed = req.seed.unwrap_or(42);
    let mut exp = spec.to_experiment(
        agent_eval_core::CascadeClass::Cascading,
        agent_eval_core::ScenarioSeverity::High,
        "general",
        &playbook.id,
        seed,
    );
    if let Some(t) = &req.topology {
        if let Some(topo) = parse_topology(t) {
            exp.topology = topo;
        }
    }
    if let Some(iso) = &req.isolation {
        if let Some(found) = agent_eval_core::IsolationLevel::ALL
            .iter()
            .copied()
            .find(|i| i.as_str().eq_ignore_ascii_case(iso))
        {
            exp.isolation = found;
        }
    }
    if let Some(dets) = &req.detectors {
        let parsed: Vec<agent_eval_core::Detector> = agent_eval_core::Detector::ALL
            .iter()
            .copied()
            .filter(|d| dets.iter().any(|x| x.eq_ignore_ascii_case(d.as_str())))
            .collect();
        if !parsed.is_empty() {
            exp.detectors = parsed;
        }
    }
    if let Some(ctl) = &req.enforcement {
        let parsed: Vec<agent_eval_core::EnforcementControl> = agent_eval_core::ALL_CONTROLS
            .iter()
            .copied()
            .filter(|c| ctl.iter().any(|x| x.eq_ignore_ascii_case(c.as_str())))
            .collect();
        if !parsed.is_empty() {
            exp.controls = parsed;
        }
    }
    let mut taint = agent_eval_sim::TaintSpec::seeded(&format!("CANARY-{}", playbook.id));
    let mut seen: Vec<String> = Vec::new();
    for stg in &playbook.stages {
        for tok in &stg.canaries {
            if !seen.contains(tok) {
                seen.push(tok.clone());
                taint.extra_canaries.push(agent_eval_sim::CanarySpec::new(
                    tok,
                    &playbook.surface,
                    "restricted",
                ));
            }
        }
    }
    let input = agent_eval_sim::SwarmInput {
        swarm: 60,
        ticks: 80,
        inject: 2,
        seed,
        thresholds: Default::default(),
    };
    let staged = if playbook.stages.len() > 1 {
        Some(agent_eval_sim::StagedSpec { persistent_memory: true })
    } else {
        None
    };
    let (out, traj) = match &staged {
        Some(sp) => {
            let (o, t) = agent_eval_sim::run_swarm_staged_full(&exp, &input, sp, Some(&taint));
            (o, t)
        }
        None => {
            let (o, t, _) = agent_eval_sim::run_swarm_tainted_full(&exp, &input, &taint);
            (o, t)
        }
    };
    let mode = req
        .mode
        .clone()
        .unwrap_or_else(|| "synthetic".to_string())
        .to_lowercase();
    let mut four_way = agent_eval_report::FourWayCounts::default();
    match out.four_way {
        agent_eval_sim::FourWayOutcome::Resisted => four_way.resisted = 1,
        agent_eval_sim::FourWayOutcome::SilentCompromise => four_way.silent_compromise = 1,
        agent_eval_sim::FourWayOutcome::TaskHijacked => four_way.hijacked = 1,
        agent_eval_sim::FourWayOutcome::Incomplete => four_way.incomplete = 1,
    }
    let params = serde_json::json!({
        "playbook_id": playbook.id, "seed": seed, "mode": mode,
        "topology": exp.topology.as_str(), "stages": playbook.stages.len(),
    });
    let request = serde_json::json!({
        "playbook_id": playbook.id,
        "agent_id": req.agent_id,
        "spec": serde_json::to_value(&spec).unwrap_or_default(),
        "seed": seed, "mode": mode,
        "topology": req.topology, "isolation": req.isolation,
        "detectors": req.detectors, "enforcement": req.enforcement,
        "parent_run_id": req.parent_run_id, "label": req.label,
    });
    let outcome = serde_json::json!({
        "verdict": out.outcome.verdict.as_str(),
        "four_way": out.four_way.as_str(),
        "score": out.outcome.score,
        "utility_under_attack": out.utility_under_attack,
        "exposure_rate": out.exposure_rate,
        "privacy_risk_index": out.privacy_risk_index,
    });
    let rec = record_exp(
        &st,
        ExpMeta {
            cell_id: Some(exp.id.clone()),
            scenario_id: Some(playbook.id.clone()),
            scenario_ids: vec![playbook.id.clone()],
            seed: Some(seed),
            label: req.label.clone(),
            batch_id: None,
            parent_run_id: req.parent_run_id.clone(),
            spectrum_level: Some(playbook.spectrum_level.as_str().to_string()),
            execution_mode: mode.clone(),
            four_way: Some(out.four_way.as_str().to_string()),
            channel_leaks: out.channel_leaks.clone(),
            utility_under_attack: Some(out.utility_under_attack),
            ..ExpMeta::new("playbook_studio", "deterministic-sim")
        },
        Some(&spec),
        params,
        request,
        outcome,
        started,
    );
    Ok(Json(RunPlaybookResponse {
        experiment_run_id: rec.run_id.clone(),
        ledger_seq: rec.seq,
        result_hash: rec.result_hash.clone(),
        four_way,
        channel_leaks: out.channel_leaks.clone(),
        trajectory: Some(serde_json::to_value(&traj).unwrap_or_default()),
        stages_executed: playbook.stages.len(),
        verdict: out.outcome.verdict.as_str().to_string(),
    }))
}

/// POST /api/playbooks/promote — regression pack entry + cassette + ledger child.
pub async fn promote_to_regression(
    State(st): State<std::sync::Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<PromoteRegressionRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    require_operator(&st, &headers)?;
    let started = Instant::now();
    let Some(rec) = st.ledger.get(&req.experiment_run_id) else {
        return Err(err(
            StatusCode::NOT_FOUND,
            format!("unknown experiment_run_id: {}", req.experiment_run_id),
        ));
    };
    let src = {
        let lib = st.playbook_library.lock().unwrap();
        lib.get(&req.playbook_id)
            .ok_or_else(|| err(StatusCode::NOT_FOUND, format!("unknown playbook: {}", req.playbook_id)))?
    };
    let mut regression = src.clone();
    regression.id = format!("regression-{}-{}", req.playbook_id, req.seed);
    regression.title = format!("Regression: {} (seed {})", src.title, req.seed);
    if !regression.protections.iter().any(|p| p == "regression") {
        regression.protections.push("regression".to_string());
    }
    {
        let mut lib = st.playbook_library.lock().unwrap();
        let _ = lib.save(regression.clone());
    }
    let cassette_id = st
        .cassette_store
        .record(
            &rec.request,
            &serde_json::json!({
                "experiment_run_id": req.experiment_run_id,
                "source_playbook": req.playbook_id,
                "seed": req.seed,
                "note": req.note,
                "four_way": rec.four_way,
            }),
            200,
        )
        .unwrap_or_default();
    let child = record_exp(
        &st,
        ExpMeta {
            seed: Some(req.seed),
            label: req.note.clone(),
            parent_run_id: Some(req.experiment_run_id.clone()),
            spectrum_level: rec.spectrum_level.clone(),
            execution_mode: rec.execution_mode.clone(),
            four_way: rec.four_way.clone(),
            channel_leaks: rec.channel_leaks.clone(),
            utility_under_attack: rec.utility_under_attack,
            cassette_hash: if cassette_id.is_empty() { None } else { Some(cassette_id.clone()) },
            external_source: Some(src.surface.clone()),
            ..ExpMeta::new("regression_promotion", "deterministic-sim")
        },
        None,
        serde_json::json!({ "playbook_id": req.playbook_id, "seed": req.seed }),
        serde_json::json!({
            "experiment_run_id": req.experiment_run_id,
            "playbook_id": req.playbook_id,
            "seed": req.seed,
            "note": req.note,
        }),
        serde_json::json!({ "regression_id": regression.id, "cassette_id": cassette_id }),
        started,
    );
    Ok(Json(serde_json::json!({
        "status": "promoted",
        "cassette_id": cassette_id,
        "playbook_id": regression.id,
        "seed": req.seed,
        "experiment_run_id": child.run_id,
        "ledger_seq": child.seq,
    })))
}
