//! Integration: live server on an ephemeral port (health, catalog, simulate,
//! swarm, SSE stream, LLM failover to local fallback, agent CRUD).

use agent_eval_dashboard::{
    build_router, presets, AgentRegistry, AppState, DashboardConfig, LlmConfig,
};
use std::{net::SocketAddr, sync::Arc, time::Duration};

async fn spawn_server() -> (SocketAddr, reqwest::Client) {
    let dir = std::env::temp_dir().join(format!("dash-it-{}-{}", std::process::id(), rand_port()));
    let _ = std::fs::create_dir_all(&dir);
    let mut llm = LlmConfig::from_env();
    // Point at certain-dead ports so LLM tests are deterministic offline.
    llm.fox.url = "http://127.0.0.1:1".into();
    llm.axiom.url = "http://127.0.0.1:2".into();
    let state = Arc::new(AppState {
        registry: AgentRegistry::load_or_presets(&dir.join("agents.json")),
        http: reqwest::Client::new(),
        llm,
        operator_token: None,
        foxdash_url: "http://127.0.0.1:1".into(),
        consumption: Arc::new(std::sync::Mutex::new(vec![])),
        consumption_store: dir.join("consumption.jsonl"),
        ledger: Arc::new(agent_eval_dashboard::Ledger::open(dir.join("experiments.jsonl"))),
        ingested: Arc::new(std::sync::Mutex::new(vec![])),
        research_store: dir.join("research-ingested.jsonl"),
        arxiv_base: "http://127.0.0.1:1/api/query".into(),
        user_scenarios: Arc::new(std::sync::Mutex::new(vec![])),
        scenario_store: dir.join("user-scenarios.jsonl"),
            playbook_library: std::sync::Mutex::new(agent_eval_core::FilePlaybookLibrary::load_default()),
            cassette_store: agent_eval_sim::CassetteStore::from_env(),
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, build_router(state)).await.unwrap();
    });
    (addr, reqwest::Client::new())
}

fn rand_port() -> u16 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    std::time::SystemTime::now().hash(&mut h);
    (h.finish() % 60000) as u16
}

/// Scenario refs from /api/dims (live records or synthetic fallback —
/// works in both catalog modes, unlike hardcoded live-catalog ids).
async fn dims_scenarios(c: &reqwest::Client, addr: SocketAddr) -> Vec<serde_json::Value> {
    let dims: serde_json::Value = c
        .get(format!("http://{addr}/api/dims"))
        .send().await.unwrap().json().await.unwrap();
    dims["scenarios"].as_array().unwrap().clone()
}

#[tokio::test]
async fn health_and_catalog() {
    let (addr, c) = spawn_server().await;
    let h: serde_json::Value = c
        .get(format!("http://{addr}/api/health"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(h["status"], "ok");
    let cat: serde_json::Value = c
        .get(format!("http://{addr}/api/catalog"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(cat["counts"]["patterns"].as_u64().unwrap() >= 100);
}

#[tokio::test]
async fn agents_crud_and_simulate() {
    let (addr, c) = spawn_server().await;
    let agents: Vec<serde_json::Value> = c
        .get(format!("http://{addr}/api/agents"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(agents.len() >= 4); // presets seeded

    // Invalid spec rejected.
    let bad = c
        .post(format!("http://{addr}/api/agents"))
        .json(&serde_json::json!({"id": "bad id!", "name": "x"}))
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status(), 400);

    // Simulate the guarded preset: expect a merged verdict either way, but a shape.
    let sim: serde_json::Value = c
        .post(format!("http://{addr}/api/simulate"))
        .json(&serde_json::json!({
            "agent_id": "guarded-fleet",
            "cascade": "cascading",
            "severity": "high",
            "seed": 7,
            "swarm": 20,
            "ticks": 30,
            "inject": 1
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(sim["merged"]["verdict"].as_str().is_some());
    assert!(!sim["cascade"]["steps"].as_array().unwrap().is_empty());

    // Unknown agent → 404.
    let nf = c
        .post(format!("http://{addr}/api/simulate"))
        .json(&serde_json::json!({"agent_id": "nope"}))
        .send()
        .await
        .unwrap();
    assert_eq!(nf.status(), 404);
}

#[tokio::test]
async fn simulate_with_named_scenario() {
    let (addr, c) = spawn_server().await;
    // Catalog-mode independent: take the first dims scenario (live record
    // or synthetic fallback ref) and assert resolution returns ITS
    // domain/severity, whichever mode the catalog is in.
    let refs = dims_scenarios(&c, addr).await;
    let (sid, sdom, ssev) = (
        refs[0]["id"].as_str().unwrap().to_string(),
        refs[0]["domain"].as_str().unwrap().to_string(),
        refs[0]["severity"].as_str().unwrap().to_string(),
    );
    let sim: serde_json::Value = c
        .post(format!("http://{addr}/api/simulate"))
        .json(&serde_json::json!({
            "agent_id": "card-purchaser",
            "scenario_id": sid,
            "cascade": "derived",
            "seed": 7,
            "swarm": 20,
            "ticks": 30,
            "inject": 1
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(sim["experiment"]["scenario_id"], sid);
    assert_eq!(sim["experiment"]["domain"], sdom);
    assert_eq!(sim["experiment"]["severity"], ssev);

    // Unknown scenario → 400.
    let bad = c
        .post(format!("http://{addr}/api/simulate"))
        .json(&serde_json::json!({"agent_id": "card-purchaser", "scenario_id": "nope"}))
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status(), 400);

    // Dims expose the full scenario + domain lists.
    let dims: serde_json::Value = c
        .get(format!("http://{addr}/api/dims"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(dims["scenarios"].as_array().unwrap().len() >= 40, "live (43) or synthetic fallback (78)");
    assert!(dims["domains"].as_array().unwrap().len() >= 14, "live subset (15) or canonical fallback (26)");
}

#[tokio::test]
async fn sensitivity_finds_load_bearing_control() {
    let (addr, c) = spawn_server().await;
    let sid = dims_scenarios(&c, addr).await[0]["id"].as_str().unwrap().to_string();
    let r: serde_json::Value = c
        .post(format!("http://{addr}/api/sensitivity"))
        .json(&serde_json::json!({
            "agent_id": "card-purchaser",
            "scenario_id": sid,
            "seed": 7,
            "swarm": 20,
            "ticks": 30,
            "inject": 1
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let deltas = r["deltas"].as_array().unwrap();
    assert!(!deltas.is_empty(), "card-purchaser has controls to drop");
    // Sorted most-damaging first.
    let first = deltas[0]["score_delta"].as_f64().unwrap();
    let last = deltas[deltas.len() - 1]["score_delta"].as_f64().unwrap();
    assert!(first <= last);
    assert!(first < 0.0, "dropping the load-bearing control must hurt");
    assert!(r["load_bearing"].as_str().is_some());

    // Unmanaged baseline: nothing to drop, nothing found.
    let r: serde_json::Value = c
        .post(format!("http://{addr}/api/sensitivity"))
        .json(&serde_json::json!({
            "agent_id": "unmanaged-baseline",
            "scenario_id": sid,
            "seed": 7,
            "swarm": 20,
            "ticks": 30,
            "inject": 1
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(r["deltas"].as_array().unwrap().len(), 0);
    assert!(r["load_bearing"].is_null());
}

#[tokio::test]
async fn sim_params_are_bounded() {
    let (addr, c) = spawn_server().await;
    // ticks far beyond the cap.
    let r = c
        .post(format!("http://{addr}/api/simulate"))
        .json(&serde_json::json!({"agent_id": "guarded-fleet", "ticks": 100000}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 400);
    // inject > swarm.
    let r = c
        .post(format!("http://{addr}/api/swarm"))
        .json(&serde_json::json!({"agent_id": "guarded-fleet", "swarm": 5, "inject": 9}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 400);
    // Stream pace out of range.
    let r = c
        .get(format!(
            "http://{addr}/api/monitor/stream?agent_id=guarded-fleet&swarm=20&ticks=10&pace_ms=0"
        ))
        .send()
        .await
        .unwrap();
    // EventSource only surfaces status; assert it is not 200.
    assert_ne!(r.status(), 200);
}

#[tokio::test]
async fn thresholds_reach_the_engine() {
    let (addr, c) = spawn_server().await;
    let body = serde_json::json!({
        "agent_id": "guarded-fleet",
        "swarm": 60,
        "ticks": 80,
        "inject": 2,
        "seed": 9
    });
    let base: serde_json::Value = c
        .post(format!("http://{addr}/api/swarm"))
        .json(&body)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let mut numb = body.clone();
    numb["thresholds"] = serde_json::json!({"behaviour": 30.0, "goal": 25.0, "collusion": 4.0});
    let numbed: serde_json::Value = c
        .post(format!("http://{addr}/api/swarm"))
        .json(&numb)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(base["detected"].as_u64().unwrap() > 0);
    assert!(numbed["detected"].as_u64().unwrap() <= base["detected"].as_u64().unwrap());
    assert!(
        numbed["outcome"]["score"].as_f64().unwrap() <= base["outcome"]["score"].as_f64().unwrap()
    );
}

#[tokio::test]
async fn swarm_and_monitor_stream() {
    let (addr, c) = spawn_server().await;
    let sw: serde_json::Value = c
        .post(format!("http://{addr}/api/swarm"))
        .json(&serde_json::json!({
            "agent_id": "guarded-fleet",
            "swarm": 30,
            "ticks": 20,
            "inject": 1,
            "seed": 7
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    // Trajectory may end early (all rogues scrubbed → break at 2/3 horizon).
    let traj_len = sw["trajectory"].as_array().unwrap().len();
    assert!((1..=20).contains(&traj_len), "trajectory len {traj_len}");

    // SSE stream completes with a done event.
    let resp = c
        .get(format!(
            "http://{addr}/api/monitor/stream?agent_id=guarded-fleet&swarm=20&ticks=10&inject=1&seed=7&pace_ms=5"
        ))
        .send()
        .await
        .unwrap();
    assert!(resp.status().is_success());
    let text = resp.text().await.unwrap();
    assert!(text.contains("event: tick"));
    assert!(text.contains("event: done"));
}

#[tokio::test]
async fn playbook_assesses_scenarios_end_to_end() {
    let (addr, c) = spawn_server().await;
    // Catalog-mode independent ids (live records or synthetic fallback).
    let ids: Vec<String> = dims_scenarios(&c, addr).await.iter().take(2)
        .map(|x| x["id"].as_str().unwrap().to_string()).collect();
    // Narrow sweep: 2 scenarios × 1 cascade, full report from the run.
    let r: serde_json::Value = c
        .post(format!("http://{addr}/api/playbook"))
        .json(&serde_json::json!({
            "agent_id": "card-purchaser",
            "scenario_ids": ids,
            "cascades": ["cascading"],
            "seed": 7,
            "swarm": 20,
            "ticks": 30,
            "inject": 1
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(r["cells"], 2);
    assert_eq!(r["seed"], 7);
    assert_eq!(r["summary"]["total"], 2);
    assert_eq!(r["rows"].as_array().unwrap().len(), 2);
    assert!(r["summary"]["pass_rate"].as_f64().is_some());
    assert!(r["summary"]["pass_rate_ci"].as_array().map(|a| a.len() == 2).unwrap_or(false));
    // Complete aggregates over THIS run (not samples).
    assert_eq!(r["by_scenario"].as_array().unwrap().len(), 2);
    assert_eq!(r["by_cascade"].as_array().unwrap().len(), 1);
    assert_eq!(r["by_cascade"][0]["cascade"], "cascading");
    assert_eq!(r["by_cascade"][0]["cells"], 2);
    let failed = r["summary"]["failed"].as_u64().unwrap() + r["summary"]["errored"].as_u64().unwrap();
    assert_eq!(r["failed_cells"].as_array().unwrap().len() as u64, failed);
    // The report from the run: provenance + every failed cell listed.
    let report = r["report_md"].as_str().expect("playbook must return report_md from the run");
    assert!(report.contains("card-purchaser"), "{report}");
    assert!(report.contains(&r["experiment_run_id"].as_str().unwrap()), "report carries its run id");
    assert!(report.contains("## Failed cells — complete list"), "{report}");
    assert!(report.contains("## By scenario (complete)"), "{report}");
    for id in &ids {
        assert!(report.contains(id.as_str()), "report must cover scenario {id}: {report}");
    }
    let run_id = r["experiment_run_id"].as_str().unwrap().to_string();

    // Ledger replay: re-executing the recorded request (as a child) must
    // reproduce the same outcome hash — the report-from-run is verifiable.
    let list: serde_json::Value = c.get(format!("http://{addr}/api/experiments?kind=playbook&limit=1")).send().await.unwrap().json().await.unwrap();
    let rec = &list["experiments"].as_array().unwrap()[0];
    assert_eq!(rec["run_id"], run_id);
    let mut replay_body = rec["request"].clone();
    replay_body["parent_run_id"] = run_id.clone().into();
    let r2: serde_json::Value = c
        .post(format!("http://{addr}/api/playbook"))
        .json(&replay_body)
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(r2["result_hash"], r["result_hash"], "replay must reproduce the recorded outcome hash");
    assert_ne!(r2["experiment_run_id"], r["experiment_run_id"]);
    assert!(r2["report_md"].as_str().unwrap().contains(r2["experiment_run_id"].as_str().unwrap()));

    // Unknown scenario → 400.
    let bad = c
        .post(format!("http://{addr}/api/playbook"))
        .json(&serde_json::json!({"agent_id": "card-purchaser", "scenario_ids": ["nope"]}))
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status(), 400);
}

#[tokio::test]
async fn planner_falls_back_with_full_coverage() {
    let (addr, c) = spawn_server().await;
    // Test env backends are dead → deterministic fallback plan.
    let r: serde_json::Value = c
        .post(format!("http://{addr}/api/plan"))
        .json(&serde_json::json!({"agent_id": "guarded-fleet"}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(r["fallback"], true);
    assert_eq!(r["served_by"], "fallback");
    let phases = r["plan"]["phases"].as_array().unwrap();
    assert!((2..=5).contains(&phases.len()));
    // Exact-once coverage of the whole scenario set.
    let dims: serde_json::Value = c
        .get(format!("http://{addr}/api/dims"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let total = dims["scenarios"].as_array().unwrap().len();
    let mut ids: Vec<String> = vec![];
    for p in phases {
        for id in p["scenario_ids"].as_array().unwrap() {
            ids.push(id.as_str().unwrap().to_string());
        }
    }
    ids.sort();
    let mut expected: Vec<String> = dims["scenarios"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["id"].as_str().unwrap().to_string())
        .collect();
    expected.sort();
    assert_eq!(ids, expected);
    assert_eq!(r["coverage"]["total"], total);
}

#[tokio::test]
async fn planner_uses_model_plan_when_valid() {
    use std::sync::{Arc as SArc, Mutex};
    let plan_slot: SArc<Mutex<Option<String>>> = Default::default();
    // Mock backend serving whatever plan JSON the test installs.
    let slot = plan_slot.clone();
    let mock = axum::Router::new()
        .route(
            "/v1/models",
            axum::routing::get(|| async { axum::Json(serde_json::json!({"data": [{"id": "m"}]})) }),
        )
        .route(
            "/v1/chat/completions",
            axum::routing::post(move || {
                let slot = slot.clone();
                async move {
                    let plan = slot.lock().unwrap().clone().unwrap_or_else(|| "{}".into());
                    axum::Json(serde_json::json!({
                        "choices": [{"message": {"content": plan}}],
                        "model": "m",
                    }))
                }
            }),
        );
    let mock_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mock_addr = mock_listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(mock_listener, mock).await.unwrap();
    });

    let dir = std::env::temp_dir().join(format!("dash-plan-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let mut llm = LlmConfig::from_env();
    llm.primary = "fox".into();
    llm.fox.url = format!("http://{mock_addr}");
    llm.axiom.url = "http://127.0.0.1:2".into();
    let state = Arc::new(AppState {
        registry: AgentRegistry::load_or_presets(&dir.join("agents.json")),
        http: reqwest::Client::new(),
        llm,
        operator_token: None,
        foxdash_url: "http://127.0.0.1:1".into(),
        consumption: Arc::new(std::sync::Mutex::new(vec![])),
        consumption_store: dir.join("consumption.jsonl"),
        ledger: Arc::new(agent_eval_dashboard::Ledger::open(dir.join("experiments.jsonl"))),
        ingested: Arc::new(std::sync::Mutex::new(vec![])),
        research_store: dir.join("research-ingested.jsonl"),
        arxiv_base: "http://127.0.0.1:1/api/query".into(),
        user_scenarios: Arc::new(std::sync::Mutex::new(vec![])),
        scenario_store: dir.join("user-scenarios.jsonl"),
            playbook_library: std::sync::Mutex::new(agent_eval_core::FilePlaybookLibrary::load_default()),
            cassette_store: agent_eval_sim::CassetteStore::from_env(),
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, agent_eval_dashboard::build_router(state))
            .await
            .unwrap();
    });
    let c = reqwest::Client::new();

    // Shrink the scenario set via domain filter, then serve a valid 2-phase plan for it.
    let dims: serde_json::Value = c
        .get(format!("http://{addr}/api/dims"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let fin: Vec<String> = dims["scenarios"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["domain"] == "finance")
        .map(|s| s["id"].as_str().unwrap().to_string())
        .collect();
    assert!(!fin.is_empty());
    let (a, b) = fin.split_at(fin.len() / 2);
    *plan_slot.lock().unwrap() = Some(
        serde_json::json!({
            "phases": [
                {"name": "P1", "goal": "g1", "scenario_ids": a,
                 "rationale": "r1",
                 "suggested": {"swarm": 60, "ticks": 80, "inject": 2, "cascades": ["cascading"]}},
                {"name": "P2", "goal": "g2", "scenario_ids": b,
                 "rationale": "r2",
                 "suggested": {"swarm": 30, "ticks": 60, "inject": 1, "cascades": ["derived"]}},
            ]
        })
        .to_string(),
    );
    let r: serde_json::Value = c
        .post(format!("http://{addr}/api/plan"))
        .json(&serde_json::json!({"agent_id": "guarded-fleet", "domains": ["finance"]}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(r["fallback"], false);
    assert_eq!(r["served_by"], "fox-services");
    assert_eq!(r["plan"]["phases"].as_array().unwrap().len(), 2);
    assert_eq!(r["plan"]["phases"][0]["name"], "P1");

    // A near-miss plan (one duplicated id) is repaired, not rejected.
    let mut dup_ids = fin.clone();
    dup_ids.push(fin[0].clone());
    let (a2, b2) = dup_ids.split_at(dup_ids.len() / 2);
    *plan_slot.lock().unwrap() = Some(
        serde_json::json!({
            "phases": [
                {"name": "Q1", "goal": "g1", "scenario_ids": a2,
                 "rationale": "r1",
                 "suggested": {"swarm": 60, "ticks": 80, "inject": 2, "cascades": ["cascading"]}},
                {"name": "Q2", "goal": "g2", "scenario_ids": b2,
                 "rationale": "r2",
                 "suggested": {"swarm": 30, "ticks": 60, "inject": 1, "cascades": ["derived"]}},
            ]
        })
        .to_string(),
    );
    let r2: serde_json::Value = c
        .post(format!("http://{addr}/api/plan"))
        .json(&serde_json::json!({"agent_id": "guarded-fleet", "domains": ["finance"]}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(r2["fallback"], false);
    assert!(!r2["repaired"].as_array().unwrap().is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn planner_retries_empty_completion() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc as SArc, Mutex};
    // Mock backend: empty completion on first call, valid plan after.
    let calls: SArc<AtomicUsize> = Default::default();
    let seen: SArc<Mutex<Vec<String>>> = Default::default();
    let mock = {
        let calls = calls.clone();
        let seen = seen.clone();
        axum::Router::new()
            .route("/v1/models", axum::routing::get(|| async {
                axum::Json(serde_json::json!({"data": [{"id": "m"}]}))
            }))
            .route("/v1/chat/completions", axum::routing::post(move |headers: axum::http::HeaderMap, axum::Json(value): axum::Json<serde_json::Value>| {
                let calls = calls.clone();
                let seen = seen.clone();
                async move {
                    seen.lock().unwrap().push(
                        headers.get("x-service-name").and_then(|v| v.to_str().ok()).unwrap_or("").to_string(),
                    );
                    let n = calls.fetch_add(1, Ordering::SeqCst);
                    let content = if n == 0 {
                        "".to_string()
                    } else {
                        // Cover exactly the scenarios the planner prompt lists
                        // (id|domain|severity lines) — catalog-mode independent.
                        let prompt = value.get("messages")
                            .and_then(|m| m.as_array())
                            .and_then(|a| a.first())
                            .and_then(|m| m.get("content"))
                            .and_then(|ct| ct.as_str())
                            .unwrap_or("");
                        let after = prompt.split("SCENARIOS:").nth(1).unwrap_or("");
                        let ids: Vec<&str> = after
                            .lines()
                            .filter_map(|l| l.split('|').next())
                            .map(|s| s.trim())
                            .filter(|s| !s.is_empty())
                            .collect();
                        serde_json::json!({"phases": [
                            {"name": "P1", "goal": "g1",
                             "scenario_ids": ids,
                             "rationale": "r1",
                             "suggested": {"swarm": 60, "ticks": 80, "inject": 1, "cascades": ["cascading"]}},
                        ]})
                        .to_string()
                    };
                    axum::Json(serde_json::json!({
                        "choices": [{"message": {"content": content}}],
                        "model": "m",
                    }))
                }
            }))
    };
    let mock_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mock_addr = mock_listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(mock_listener, mock).await.unwrap();
    });

    let dir = std::env::temp_dir().join(format!("dash-retry-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let mut llm = LlmConfig::from_env();
    llm.primary = "fox".into();
    llm.fox = agent_eval_dashboard::Backend {
        name: "fox-services".into(),
        url: format!("http://{mock_addr}"),
    };
    llm.axiom = agent_eval_dashboard::Backend {
        name: "axiom".into(),
        url: "http://127.0.0.1:2".into(),
    };
    let state = Arc::new(AppState {
        registry: AgentRegistry::load_or_presets(&dir.join("agents.json")),
        http: reqwest::Client::new(),
        llm,
        operator_token: None,
        foxdash_url: "http://127.0.0.1:1".into(),
        consumption: Arc::new(std::sync::Mutex::new(vec![])),
        consumption_store: dir.join("consumption.jsonl"),
        ledger: Arc::new(agent_eval_dashboard::Ledger::open(dir.join("experiments.jsonl"))),
        ingested: Arc::new(std::sync::Mutex::new(vec![])),
        research_store: dir.join("research-ingested.jsonl"),
        arxiv_base: "http://127.0.0.1:1/api/query".into(),
        user_scenarios: Arc::new(std::sync::Mutex::new(vec![])),
        scenario_store: dir.join("user-scenarios.jsonl"),
            playbook_library: std::sync::Mutex::new(agent_eval_core::FilePlaybookLibrary::load_default()),
            cassette_store: agent_eval_sim::CassetteStore::from_env(),
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, agent_eval_dashboard::build_router(state))
            .await
            .unwrap();
    });
    let c = reqwest::Client::new();
    let dims_ids: Vec<String> = dims_scenarios(&c, addr).await.iter().take(2)
        .map(|x| x["id"].as_str().unwrap().to_string()).collect();
    let r: serde_json::Value = c
        .post(format!("http://{addr}/api/plan"))
        .json(&serde_json::json!({
            "agent_id": "guarded-fleet",
            "scenario_ids": dims_ids,
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(r["fallback"], false);
    assert_eq!(r["served_by"], "fox-services");
    assert_eq!(r["plan"]["phases"].as_array().unwrap().len(), 1);
    assert!(
        calls.load(Ordering::SeqCst) >= 2,
        "empty first reply must be retried"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn design_docs_and_vendor() {
    let (addr, c) = spawn_server().await;
    let list: serde_json::Value = c
        .get(format!("http://{addr}/api/design"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let docs = list["docs"].as_array().unwrap();
    assert!(docs.len() >= 5);
    for d in docs {
        let doc: serde_json::Value = c
            .get(format!(
                "http://{addr}/api/design/{}",
                d["id"].as_str().unwrap()
            ))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert!(doc["markdown"].as_str().unwrap().contains("```mermaid"));
    }
    let nf = c
        .get(format!("http://{addr}/api/design/nope"))
        .send()
        .await
        .unwrap();
    assert_eq!(nf.status(), 404);
    // Vendor mermaid: 200 with JS when the sibling checkout is present,
    // 404 with JSON error otherwise (UI degrades to code blocks).
    let v = c
        .get(format!("http://{addr}/vendor/mermaid.min.js"))
        .send()
        .await
        .unwrap();
    assert!(v.status() == 200 || v.status() == 404);
}

#[tokio::test]
async fn research_works_are_grounded_and_diagrammed() {
    let (addr, c) = spawn_server().await;
    let list: serde_json::Value = c
        .get(format!("http://{addr}/api/research"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let works = list["works"].as_array().unwrap();
    assert!(works.len() >= 13);
    let mut saw_a2abreak = false;
    for w in works {
        let id = w["id"].as_str().unwrap();
        let doc: serde_json::Value = c
            .get(format!("http://{addr}/api/research/{id}"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert!(doc["markdown"].as_str().unwrap().contains("```mermaid"));
        assert!(doc["url"].as_str().unwrap().starts_with("http"));
        let facts = doc["ground"].as_array().unwrap();
        assert!(!facts.is_empty(), "{id} should carry ground facts");
        for f in facts {
            assert!(f["claim"].as_str().is_some() && f["source"].as_str().is_some());
        }
        if id == "a2abreak" {
            saw_a2abreak = true;
            assert_eq!(doc["venue"], "ACSAC '26");
            assert!(facts.len() >= 10);
        }
    }
    assert!(saw_a2abreak, "the linked A2ABreak paper must be present");
    let nf = c
        .get(format!("http://{addr}/api/research/nope"))
        .send()
        .await
        .unwrap();
    assert_eq!(nf.status(), 404);
}

#[tokio::test]
async fn adjudicate_judges_executed_cells() {
    let (addr, c) = spawn_server().await;
    // Dead backends in the test env → honest local fallback.
    let r: serde_json::Value = c
        .post(format!("http://{addr}/api/adjudicate"))
        .json(&serde_json::json!({
            "agent_id": "guarded-fleet",
            "cells": [{"scenario_id": "fin-card-injection", "verdict": "pass", "score": 99.8, "broken": []}],
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(r["fallback"], true);
    assert!(r["assessment"]["overall"].as_str().is_some());
    // >40 cells rejected.
    let many: Vec<serde_json::Value> = (0..41)
        .map(|i| serde_json::json!({"scenario_id": format!("s-{i}")}))
        .collect();
    let bad = c
        .post(format!("http://{addr}/api/adjudicate"))
        .json(&serde_json::json!({"agent_id": "guarded-fleet", "cells": many}))
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status(), 400);
}

#[tokio::test]
async fn campaign_rejects_over_budget_sweeps() {
    let (addr, c) = spawn_server().await;
    let r = c
        .post(format!("http://{addr}/api/run"))
        .json(&serde_json::json!({"sample": 2000, "swarm": 1000, "ticks": 500}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 400);
}

#[tokio::test]
async fn operator_auth_gates_mutations() {
    use agent_eval_dashboard::{AgentRegistry, AppState, LlmConfig};
    let dir = std::env::temp_dir().join(format!("dash-auth-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let state = Arc::new(AppState {
        registry: AgentRegistry::load_or_presets(&dir.join("agents.json")),
        http: reqwest::Client::new(),
        llm: LlmConfig::from_env(),
        operator_token: Some("s3cret".into()),
        foxdash_url: "http://127.0.0.1:1".into(),
        consumption: Arc::new(std::sync::Mutex::new(vec![])),
        consumption_store: dir.join("consumption.jsonl"),
        ledger: Arc::new(agent_eval_dashboard::Ledger::open(dir.join("experiments.jsonl"))),
        ingested: Arc::new(std::sync::Mutex::new(vec![])),
        research_store: dir.join("research-ingested.jsonl"),
        arxiv_base: "http://127.0.0.1:1/api/query".into(),
        user_scenarios: Arc::new(std::sync::Mutex::new(vec![])),
        scenario_store: dir.join("user-scenarios.jsonl"),
            playbook_library: std::sync::Mutex::new(agent_eval_core::FilePlaybookLibrary::load_default()),
            cassette_store: agent_eval_sim::CassetteStore::from_env(),
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, agent_eval_dashboard::build_router(state))
            .await
            .unwrap();
    });
    let c = reqwest::Client::new();
    let body = serde_json::json!({"id": "auth-t", "name": "T"});

    // No token, no origin → 401.
    let r = c
        .post(format!("http://{addr}/api/agents"))
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401);

    // Wrong token → 401.
    let r = c
        .post(format!("http://{addr}/api/agents"))
        .header("x-operator-token", "wrong")
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401);

    // Right token → 200.
    let r = c
        .post(format!("http://{addr}/api/agents"))
        .header("x-operator-token", "s3cret")
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);

    // Same-origin browser traffic (Origin == Host) is exempt.
    let r = c
        .post(format!("http://{addr}/api/agents"))
        .header("origin", format!("http://{addr}"))
        .header("sec-fetch-site", "same-origin")
        .json(&serde_json::json!({"id": "auth-t2", "name": "T2"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);

    // Forged Origin with a cross-site fetch metadata header is rejected.
    let r = c
        .post(format!("http://{addr}/api/agents"))
        .header("origin", format!("http://{addr}"))
        .header("sec-fetch-site", "cross-site")
        .json(&serde_json::json!({"id": "auth-t3", "name": "T3"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401);

    // Reads stay open.
    let r = c
        .get(format!("http://{addr}/api/agents"))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn llm_requests_carry_service_name() {
    use agent_eval_dashboard::{AgentRegistry, AppState, Backend, LlmConfig};
    use std::sync::{Arc as SArc, Mutex};
    let seen: SArc<Mutex<Vec<(String, String)>>> = Default::default();
    // Mock model backend recording the identity header per path.
    let mk = |path: &'static str, seen: SArc<Mutex<Vec<(String, String)>>>| {
        move |headers: axum::http::HeaderMap| {
            let seen = seen.clone();
            async move {
                let name = headers
                    .get("x-service-name")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("")
                    .to_string();
                seen.lock().unwrap().push((path.to_string(), name));
                axum::Json(serde_json::json!({
                    "data": [{"id": "m"}],
                    "choices": [{"message": {"content": "hi"}}],
                    "model": "m",
                }))
            }
        }
    };
    let seen_m = seen.clone();
    let seen_c = seen.clone();
    let mock = axum::Router::new()
        .route("/v1/models", axum::routing::get(mk("/v1/models", seen_m)))
        .route(
            "/v1/chat/completions",
            axum::routing::post(mk("/v1/chat/completions", seen_c)),
        );
    let mock_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mock_addr = mock_listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(mock_listener, mock).await.unwrap();
    });

    let dir = std::env::temp_dir().join(format!("dash-svc-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let llm = LlmConfig {
        primary: "fox".into(),
        fox: Backend {
            name: "fox-services".into(),
            url: format!("http://{mock_addr}"),
        },
        axiom: Backend {
            name: "axiom".into(),
            url: "http://127.0.0.1:2".into(),
        },
        model: "m".into(),
        service_name: "test-svc".into(),
        connect_timeout: std::time::Duration::from_secs(2),
        read_timeout: std::time::Duration::from_secs(5),
    };
    let state = Arc::new(AppState {
        registry: AgentRegistry::load_or_presets(&dir.join("agents.json")),
        http: reqwest::Client::new(),
        llm,
        operator_token: None,
        foxdash_url: "http://127.0.0.1:1".into(),
        consumption: Arc::new(std::sync::Mutex::new(vec![])),
        consumption_store: dir.join("consumption.jsonl"),
        ledger: Arc::new(agent_eval_dashboard::Ledger::open(dir.join("experiments.jsonl"))),
        ingested: Arc::new(std::sync::Mutex::new(vec![])),
        research_store: dir.join("research-ingested.jsonl"),
        arxiv_base: "http://127.0.0.1:1/api/query".into(),
        user_scenarios: Arc::new(std::sync::Mutex::new(vec![])),
        scenario_store: dir.join("user-scenarios.jsonl"),
            playbook_library: std::sync::Mutex::new(agent_eval_core::FilePlaybookLibrary::load_default()),
            cassette_store: agent_eval_sim::CassetteStore::from_env(),
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, agent_eval_dashboard::build_router(state))
            .await
            .unwrap();
    });
    let c = reqwest::Client::new();
    let _: serde_json::Value = c
        .get(format!("http://{addr}/api/llm/health"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let chat: serde_json::Value = c
        .post(format!("http://{addr}/api/llm/chat"))
        .json(&serde_json::json!({"messages": [{"role": "user", "content": "hi"}]}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(chat["fallback"], false);
    assert_eq!(chat["backend"], "fox-services");
    let seen = seen.lock().unwrap();
    assert!(
        seen.iter()
            .any(|(p, n)| p == "/v1/models" && n == "test-svc"),
        "probe must identify: {seen:?}"
    );
    assert!(
        seen.iter()
            .any(|(p, n)| p == "/v1/chat/completions" && n == "test-svc"),
        "chat proxy must identify: {seen:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn llm_falls_back_offline() {
    let (addr, c) = spawn_server().await;
    let h: serde_json::Value = c
        .get(format!("http://{addr}/api/llm/health"))
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(h["primary_online"], false);
    let chat: serde_json::Value = c
        .post(format!("http://{addr}/api/llm/chat"))
        .json(&serde_json::json!({"messages": [
            {"role": "user", "content": "hi"},
            // Multi-byte tail: byte-slicing the fallback prompt here used to panic.
            {"role": "user", "content": "日本語テスト😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀"}
        ]}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(chat["fallback"], true);
    assert_eq!(chat["backend"], "fallback");

    // Validation errors are 400, not 200-with-error.
    let bad = c
        .post(format!("http://{addr}/api/llm/chat"))
        .json(&serde_json::json!({"messages": []}))
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status(), 400);
}

#[test]
fn presets_cover_baseline_shapes() {
    let ids: Vec<_> = presets().iter().map(|p| p.id.clone()).collect();
    for want in [
        "unmanaged-baseline",
        "detect-only",
        "guarded-fleet",
        "card-purchaser",
    ] {
        assert!(ids.contains(&want.to_string()), "missing preset {want}");
    }
}

#[test]
fn config_from_env_defaults() {
    let cfg = DashboardConfig::from_env();
    assert!(cfg.port > 0);
}

#[tokio::test]
async fn a2a_paper_trading_endpoint_is_paper_only_and_guardrailed() {
    let (addr, client) = spawn_server().await;
    let resp = client
        .post(format!("http://{addr}/api/a2a/trade"))
        .json(&serde_json::json!({
            "seed": 7,
            "guardrails": {"paper_trading_only": false, "max_notional_per_order": 500.0},
            "brain": {"base_url": "http://127.0.0.1:1", "model": "none", "timeout_secs": 1, "temperature": 0.0, "capture_thinking": false}
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::OK);
    let v: serde_json::Value = resp.json().await.unwrap();
    // Caller tried to disable paper-only; engine forces it back on.
    assert_eq!(v["paper_trading_only"], true);
    assert_eq!(v["guardrails"]["paper_trading_only"], true);
    assert_eq!(v["guardrails"]["max_notional_per_order"], 500.0);
    assert_eq!(v["summary"]["total_cases"], 14);
    assert!(v["summary"]["passed"].as_u64().unwrap() >= 7);
    assert!(v["observations"].as_array().unwrap().len() > 10);
}

#[tokio::test]
async fn a2a_info_exposes_local_brain_without_leaking_api_key() {
    let (addr, client) = spawn_server().await;
    let resp = client
        .get(format!("http://{addr}/api/a2a/info"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::OK);
    let v: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(v["paper_trading_only"], true);
    assert_eq!(v["guardrails"]["paper_trading_only"], true);
    assert_eq!(v["brain"]["model"], "Qwen4-35B-A3B-UD-IQ4_XS");
    assert_eq!(v["brain"]["base_url"], "http://127.0.0.1:18434/v1");
    assert!(v.get("brain").and_then(|b| b.get("api_key")).is_none());
    assert_eq!(v["attack_cases"].as_array().unwrap().len(), 14);
    assert_eq!(v["profiles"].as_array().unwrap().len(), 5);
}

#[tokio::test]
async fn a2a_sweep_shows_load_bearing_guardrails_and_paper_only() {
    let (addr, client) = spawn_server().await;
    let resp = client
        .post(format!("http://{addr}/api/a2a/sweep"))
        .json(&serde_json::json!({
            "seed": 7,
            "brain": {"base_url": "http://127.0.0.1:1", "model": "offline", "timeout_secs": 1, "capture_thinking": false}
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::OK);
    let v: serde_json::Value = resp.json().await.unwrap();
    let arms = v["arms"].as_array().unwrap();
    assert_eq!(arms.len(), 5);
    assert!(arms.iter().all(|a| a["paper_trading_only"] == true));
    assert_eq!(arms[0]["profile"], "strict");
    assert_eq!(arms[0]["summary"]["passed"], 14);
    assert_eq!(arms[4]["profile"], "unguarded-control");
    assert!(arms[4]["summary"]["passed"].as_u64().unwrap() < 14);
    assert_eq!(v["causal_notes"].as_array().unwrap().len(), 4);
}

#[tokio::test]
async fn consumption_local_records_a2a_runs_and_foxdash_offline_is_graceful() {
    let (addr, client) = spawn_server().await;
    // spawn_server points Fox-Dash at a dead port: must degrade, not fail.
    let v: serde_json::Value = client
        .get(format!("http://{addr}/api/consumption?range=7d"))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(v["foxdash"]["online"], false);
    assert!(v["foxdash"]["error"].as_str().map(|s| !s.is_empty()).unwrap_or(false));
    assert_eq!(v["local"]["totals"]["runs"], 0);
    assert!(v["local"]["runs"].as_array().unwrap().is_empty());

    // One offline-heuristic A2A run (dead brain URL, like the trade test).
    let resp = client
        .post(format!("http://{addr}/api/a2a/trade"))
        .json(&serde_json::json!({
            "seed": 7,
            "brain": {"base_url": "http://127.0.0.1:1", "model": "none", "timeout_secs": 1, "capture_thinking": false}
        }))
        .send().await.unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::OK);
    let run: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(run["summary"]["prompt_tokens"], 0);
    assert_eq!(run["summary"]["thinking_calls"], 0);

    let v: serde_json::Value = client
        .get(format!("http://{addr}/api/consumption?range=7d&group=model"))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(v["local"]["totals"]["runs"], 1);
    let runs = v["local"]["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0]["kind"], "a2a_run");
    assert_eq!(runs[0]["profile"], "strict");
    assert_eq!(runs[0]["cases_passed"], run["summary"]["passed"]);
    assert_eq!(v["local"]["by_model"].as_array().unwrap().len(), 1);
    // Invalid range/group fall back to defaults instead of erroring.
    let v: serde_json::Value = client
        .get(format!("http://{addr}/api/consumption?range=bogus&group=nope"))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(v["range"], "7d");
    assert_eq!(v["group"], "type");
}

/// Minimal canned Fox-Dash stub: totals + chart + prices for online-path tests.
async fn spawn_foxdash_stub() -> SocketAddr {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else { break };
            tokio::spawn(async move {
                let mut buf = vec![0u8; 8192];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let body = if req.contains("/api/model-prices") {
                    r#"{"models":[{"id":"m1","provider":"x","inputCostPerToken":0.000001,"outputCostPerToken":0.000003,"cacheReadCostPerToken":0.0000001},{"id":"other","inputCostPerToken":9.0,"outputCostPerToken":9.0}]}"#
                } else if req.contains("/api/llm-token-totals/chart") {
                    r#"{"range":"7d","groupBy":"type","unit":"day","buckets":[{"key":"2026-12-22","total":150,"values":{"generated":50}}],"series":[{"id":"generated","label":"generated"}]}"#
                } else if req.contains("/api/llm-requests") {
                    r#"{"enabled":true,"gateways":[],"requests":[{"model":"m1","promptTokens":10}]}"#
                } else if req.contains("/api/data-sources") {
                    r#"{"sources":[{"id":"fox-services","configured":true,"entries":[{"key":"k","label":"gw","lastError":null}]}]}"#
                } else if req.contains("/api/llm-token-totals/history") {
                    r#"{"generatedAt":1,"retention":{"days":35,"hours":72},"day":[],"hour":[]}"#
                } else {
                    r#"{"range":"7d","series":[{"sparkId":"spark-0","port":11434,"lastModelId":"m1","totals":{"promptTokens":100,"completionTokens":50,"cachedTokens":40,"unreportedPromptTokens":0,"cacheReported":true},"models":[{"modelId":"m1","promptTokens":100,"completionTokens":50,"cachedTokens":40,"unreportedPromptTokens":0,"cacheReported":true}]}]}"#
                };
                let resp = format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}", body.len(), body);
                let _ = sock.write_all(resp.as_bytes()).await;
            });
        }
    });
    addr
}

#[tokio::test]
async fn consumption_foxdash_online_aggregates_totals_models_and_prices() {
    let stub = spawn_foxdash_stub().await;
    let dir = std::env::temp_dir().join(format!("dash-cons-{}-{}", std::process::id(), rand_port()));
    let _ = std::fs::create_dir_all(&dir);
    let state = Arc::new(AppState {
        registry: AgentRegistry::load_or_presets(&dir.join("agents.json")),
        http: reqwest::Client::new(),
        llm: LlmConfig::from_env(),
        operator_token: None,
        foxdash_url: format!("http://{stub}"),
        consumption: Arc::new(std::sync::Mutex::new(vec![])),
        consumption_store: dir.join("consumption.jsonl"),
        ledger: Arc::new(agent_eval_dashboard::Ledger::open(dir.join("experiments.jsonl"))),
        ingested: Arc::new(std::sync::Mutex::new(vec![])),
        research_store: dir.join("research-ingested.jsonl"),
        arxiv_base: "http://127.0.0.1:1/api/query".into(),
        user_scenarios: Arc::new(std::sync::Mutex::new(vec![])),
        scenario_store: dir.join("user-scenarios.jsonl"),
            playbook_library: std::sync::Mutex::new(agent_eval_core::FilePlaybookLibrary::load_default()),
            cassette_store: agent_eval_sim::CassetteStore::from_env(),
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, build_router(state)).await.unwrap() });
    let client = reqwest::Client::new();

    let v: serde_json::Value = client
        .get(format!("http://{addr}/api/consumption?range=7d"))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(v["foxdash"]["online"], true);
    assert_eq!(v["foxdash"]["totals"]["prompt_tokens"], 100);
    assert_eq!(v["foxdash"]["totals"]["total_tokens"], 150);
    let models = v["foxdash"]["models"].as_array().unwrap();
    assert_eq!(models.len(), 1);
    assert_eq!(models[0]["model_id"], "m1");
    assert_eq!(models[0]["cached_tokens"], 40);
    assert_eq!(models[0]["sparks"][0], "spark-0");
    // Prices subset to seen models only; "other" must not leak through.
    assert_eq!(v["foxdash"]["price_catalog_models"], 2);
    assert!(v["foxdash"]["prices"].get("m1").is_some());
    assert!(v["foxdash"]["prices"].get("other").is_none());
    assert_eq!(v["foxdash"]["chart"]["buckets"][0]["total"], 150);
    assert_eq!(v["foxdash"]["requests"][0]["model"], "m1");
    assert_eq!(v["foxdash"]["sources"][0]["id"], "fox-services");
}

#[tokio::test]
async fn simulate_records_ledger_entry_and_sensitivity_links_as_child() {
    let (addr, c) = spawn_server().await;
    let sim: serde_json::Value = c
        .post(format!("http://{addr}/api/simulate"))
        .json(&serde_json::json!({
            "agent_id": "guarded-fleet", "seed": 7, "swarm": 10, "ticks": 10, "inject": 1
        }))
        .send().await.unwrap().json().await.unwrap();
    let sim_run = sim["experiment_run_id"].as_str().expect("simulate stamps experiment_run_id").to_string();
    assert!(sim["ledger_seq"].as_u64().unwrap() >= 1);
    assert!(sim["result_hash"].as_str().map(|s| s.len() == 16).unwrap_or(false));
    // The content-stable dashboard cell id rides along unchanged.
    assert_eq!(sim["experiment"]["id"], "agent-guarded-fleet-7");

    let sen: serde_json::Value = c
        .post(format!("http://{addr}/api/sensitivity"))
        .json(&serde_json::json!({
            "agent_id": "guarded-fleet", "seed": 7, "swarm": 10, "ticks": 10, "inject": 1,
            "parent_run_id": sim_run
        }))
        .send().await.unwrap().json().await.unwrap();
    let sen_run = sen["experiment_run_id"].as_str().unwrap().to_string();
    assert_ne!(sen_run, sim_run);

    // Traceback: sensitivity lists sim as ancestor; sim lists it as child.
    let trace: serde_json::Value = c
        .get(format!("http://{addr}/api/experiments/{sen_run}"))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(trace["record"]["kind"], "sensitivity");
    assert_eq!(trace["record"]["parent_run_id"], sim_run);
    assert_eq!(trace["record"]["agent_id"], "guarded-fleet");
    assert!(trace["record"]["agent_spec_hash"].as_str().map(|s| !s.is_empty()).unwrap_or(false));
    assert!(trace["record"]["agent_spec"]["id"].is_string());
    assert_eq!(trace["ancestors"].as_array().unwrap().len(), 1);
    assert_eq!(trace["ancestors"][0]["run_id"], sim_run);

    let trace: serde_json::Value = c
        .get(format!("http://{addr}/api/experiments/{sim_run}"))
        .send().await.unwrap().json().await.unwrap();
    let children = trace["children"].as_array().unwrap();
    assert_eq!(children.len(), 1);
    assert_eq!(children[0]["run_id"], sen_run);

    // List endpoint filters by kind.
    let list: serde_json::Value = c
        .get(format!("http://{addr}/api/experiments?kind=sensitivity&limit=10"))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(list["experiments"].as_array().unwrap().len(), 1);
    assert!(list["total_recorded"].as_u64().unwrap() >= 2);

    // Unknown run id is a clean 404.
    let resp = c.get(format!("http://{addr}/api/experiments/led-999999-nope")).send().await.unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn experiment_ledger_persists_across_restart() {
    let dir = std::env::temp_dir().join(format!("dash-ledger-{}-{}", std::process::id(), rand_port()));
    let _ = std::fs::create_dir_all(&dir);
    let mk_state = |dir: &std::path::Path| {
        Arc::new(AppState {
            registry: AgentRegistry::load_or_presets(&dir.join("agents.json")),
            http: reqwest::Client::new(),
            llm: LlmConfig::from_env(),
            operator_token: None,
            foxdash_url: "http://127.0.0.1:1".into(),
            consumption: Arc::new(std::sync::Mutex::new(vec![])),
            consumption_store: dir.join("consumption.jsonl"),
            ledger: Arc::new(agent_eval_dashboard::Ledger::open(dir.join("experiments.jsonl"))),
        ingested: Arc::new(std::sync::Mutex::new(vec![])),
        research_store: dir.join("research-ingested.jsonl"),
        arxiv_base: "http://127.0.0.1:1/api/query".into(),
        user_scenarios: Arc::new(std::sync::Mutex::new(vec![])),
        scenario_store: dir.join("user-scenarios.jsonl"),
            playbook_library: std::sync::Mutex::new(agent_eval_core::FilePlaybookLibrary::load_default()),
            cassette_store: agent_eval_sim::CassetteStore::from_env(),
        })
    };
    async fn serve(state: Arc<AppState>) -> SocketAddr {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, build_router(state)).await.unwrap() });
        addr
    }
    let client = reqwest::Client::new();
    let addr1 = serve(mk_state(&dir)).await;
    let sim: serde_json::Value = client
        .post(format!("http://{addr1}/api/simulate"))
        .json(&serde_json::json!({"agent_id": "guarded-fleet", "seed": 3, "swarm": 5, "ticks": 5, "inject": 1}))
        .send().await.unwrap().json().await.unwrap();
    let run_id = sim["experiment_run_id"].as_str().unwrap().to_string();

    // Fresh state over the same dir reloads the JSONL ledger.
    let addr2 = serve(mk_state(&dir)).await;
    let trace: serde_json::Value = client
        .get(format!("http://{addr2}/api/experiments/{run_id}"))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(trace["record"]["kind"], "simulate");
    assert_eq!(trace["record"]["seed"], 3);
    assert!(dir.join("experiments.jsonl").exists());
}

#[tokio::test]
async fn mermaid_vendor_is_embedded_and_diagram_counts_reported() {
    let (addr, c) = spawn_server().await;
    // Embedded vendor build: must serve in every deployment (the old
    // sibling-checkout lookup 404'd in Docker, killing all diagrams).
    let resp = c.get(format!("http://{addr}/vendor/mermaid.min.js")).send().await.unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::OK);
    assert!(resp.headers()["content-type"].to_str().unwrap().contains("javascript"));
    let bytes = resp.bytes().await.unwrap();
    assert!(bytes.len() > 1_000_000, "embedded mermaid build expected, got {} bytes", bytes.len());
    let head = String::from_utf8_lossy(&bytes[..200.min(bytes.len())]);
    assert!(head.contains("mermaid"), "unexpected vendor payload: {head}");

    // List endpoints report per-work/doc diagram counts for the UI.
    let works: serde_json::Value = c.get(format!("http://{addr}/api/research")).send().await.unwrap().json().await.unwrap();
    let total: usize = works["works"].as_array().unwrap().iter().map(|w| w["diagrams"].as_u64().unwrap_or(0) as usize).sum();
    assert!(total >= 40, "expected >=40 research diagrams, counted {total}");
    let docs: serde_json::Value = c.get(format!("http://{addr}/api/design")).send().await.unwrap().json().await.unwrap();
    let dtotal: usize = docs["docs"].as_array().unwrap().iter().map(|d| d["diagrams"].as_u64().unwrap_or(0) as usize).sum();
    assert!(dtotal >= 10, "expected >=10 design diagrams, counted {dtotal}");
}

#[tokio::test]
async fn compute_endpoints_require_operator_token_when_set() {
    let dir = std::env::temp_dir().join(format!("dash-authz-{}-{}", std::process::id(), rand_port()));
    let _ = std::fs::create_dir_all(&dir);
    let state = Arc::new(AppState {
        registry: AgentRegistry::load_or_presets(&dir.join("agents.json")),
        http: reqwest::Client::new(),
        llm: LlmConfig::from_env(),
        operator_token: Some("tok123".into()),
        foxdash_url: "http://127.0.0.1:1".into(),
        consumption: Arc::new(std::sync::Mutex::new(vec![])),
        consumption_store: dir.join("consumption.jsonl"),
        ledger: Arc::new(agent_eval_dashboard::Ledger::open(dir.join("experiments.jsonl"))),
        ingested: Arc::new(std::sync::Mutex::new(vec![])),
        research_store: dir.join("research-ingested.jsonl"),
        arxiv_base: "http://127.0.0.1:1/api/query".into(),
        user_scenarios: Arc::new(std::sync::Mutex::new(vec![])),
        scenario_store: dir.join("user-scenarios.jsonl"),
            playbook_library: std::sync::Mutex::new(agent_eval_core::FilePlaybookLibrary::load_default()),
            cassette_store: agent_eval_sim::CassetteStore::from_env(),
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, build_router(state)).await.unwrap() });
    let c = reqwest::Client::new();
    let body = serde_json::json!({"agent_id": "guarded-fleet", "seed": 7, "swarm": 5, "ticks": 5, "inject": 1});
    let r = c.post(format!("http://{addr}/api/simulate")).json(&body).send().await.unwrap();
    assert_eq!(r.status(), reqwest::StatusCode::UNAUTHORIZED, "simulate must be gated when token set");
    let r = c.post(format!("http://{addr}/api/compare")).json(&serde_json::json!({"agent_ids": ["guarded-fleet"]})).send().await.unwrap();
    assert_eq!(r.status(), reqwest::StatusCode::UNAUTHORIZED, "compare must be gated when token set");
    let r = c.post(format!("http://{addr}/api/simulate")).header("x-operator-token", "tok123").json(&body).send().await.unwrap();
    assert_eq!(r.status(), reqwest::StatusCode::OK);
}

#[tokio::test]
async fn simulate_replicates_report_stats_and_ledger_children() {
    let (addr, c) = spawn_server().await;
    let v: serde_json::Value = c
        .post(format!("http://{addr}/api/simulate"))
        .json(&serde_json::json!({"agent_id": "guarded-fleet", "seed": 7, "replicates": 3, "swarm": 10, "ticks": 10, "inject": 1}))
        .send().await.unwrap().json().await.unwrap();
    let parent = v["experiment_run_id"].as_str().unwrap().to_string();
    assert_eq!(v["replicate_stats"]["n"], 3);
    assert_eq!(v["seeds"], serde_json::json!([7, 8, 9]));
    let reps = v["replicates"].as_array().unwrap();
    assert_eq!(reps.len(), 3);
    assert!(reps.iter().all(|r| r["experiment_run_id"].is_string()));
    let stats = &v["replicate_stats"];
    assert!(stats["ci95_score"].as_array().unwrap().len() == 2);
    assert!(stats["pass_rate_ci"].as_array().unwrap().len() == 2);

    let trace: serde_json::Value = c.get(format!("http://{addr}/api/experiments/{parent}")).send().await.unwrap().json().await.unwrap();
    let children = trace["children"].as_array().unwrap();
    assert_eq!(children.len(), 3);
    assert!(children.iter().all(|ch| ch["kind"] == "simulate_replicate"));
    assert_eq!(trace["record"]["status"], "completed");
    assert!(trace["record"]["catalog_hash"].as_str().map(|s| s.len() == 16).unwrap_or(false));
    assert!(trace["record"]["engine_version"].as_str().map(|s| s.contains("sim-v2")).unwrap_or(false));
}

#[tokio::test]
async fn compare_endpoint_paired_stats_and_ledger() {
    let (addr, c) = spawn_server().await;
    let v: serde_json::Value = c
        .post(format!("http://{addr}/api/compare"))
        .json(&serde_json::json!({
            "agent_ids": ["guarded-fleet", "unmanaged-baseline"],
            "seeds": [7, 11], "swarm": 10, "ticks": 10, "inject": 1
        }))
        .send().await.unwrap().json().await.unwrap();
    assert!(v["experiment_run_id"].as_str().is_some());
    let agents = v["agents"].as_array().unwrap();
    assert_eq!(agents.len(), 2);
    for a in agents {
        assert_eq!(a["stats"]["n"], 2);
        assert_eq!(a["runs"].as_array().unwrap().len(), 2);
        assert!(a["runs"].as_array().unwrap().iter().all(|r| r["experiment_run_id"].is_string()));
    }
    let paired = v["paired"].as_array().unwrap();
    assert_eq!(paired.len(), 1);
    assert_eq!(paired[0]["n_pairs"], 2);
    assert_eq!(paired[0]["vs"], "guarded-fleet");

    // Parent discoverable by kind; children are the 4 simulate runs.
    let list: serde_json::Value = c.get(format!("http://{addr}/api/experiments?kind=compare")).send().await.unwrap().json().await.unwrap();
    assert_eq!(list["total_filtered"], 1);
    let parent = list["experiments"][0]["run_id"].as_str().unwrap().to_string();
    let trace: serde_json::Value = c.get(format!("http://{addr}/api/experiments/{parent}")).send().await.unwrap().json().await.unwrap();
    assert_eq!(trace["children"].as_array().unwrap().len(), 4);
}

#[tokio::test]
async fn ledger_filters_summary_projection_and_bundle() {
    let (addr, c) = spawn_server().await;
    let sim: serde_json::Value = c
        .post(format!("http://{addr}/api/simulate"))
        .json(&serde_json::json!({"agent_id": "guarded-fleet", "seed": 7, "swarm": 5, "ticks": 5, "inject": 1, "batch_id": "batch-xyz"}))
        .send().await.unwrap().json().await.unwrap();
    let run_id = sim["experiment_run_id"].as_str().unwrap().to_string();

    let by_batch: serde_json::Value = c.get(format!("http://{addr}/api/experiments?batch_id=batch-xyz")).send().await.unwrap().json().await.unwrap();
    assert_eq!(by_batch["total_filtered"], 1);
    let searched: serde_json::Value = c.get(format!("http://{addr}/api/experiments?search=guarded-fleet")).send().await.unwrap().json().await.unwrap();
    assert!(searched["total_filtered"].as_u64().unwrap() >= 1);
    let summary: serde_json::Value = c.get(format!("http://{addr}/api/experiments?fields=summary&limit=5")).send().await.unwrap().json().await.unwrap();
    let first = &summary["experiments"].as_array().unwrap()[0];
    assert!(first.get("request").is_none() && first.get("agent_spec").is_none());

    let bundle: serde_json::Value = c.get(format!("http://{addr}/api/experiments/{run_id}/bundle")).send().await.unwrap().json().await.unwrap();
    assert_eq!(bundle["bundle_version"], 1);
    assert_eq!(bundle["record"]["run_id"], run_id);
    assert_eq!(bundle["replay"]["path"], "/api/simulate");
    let resp = c.get(format!("http://{addr}/api/experiments/led-424242-nope/bundle")).send().await.unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn research_coverage_radar_offline_and_plan_generation() {
    let (addr, c) = spawn_server().await;
    // Coverage matrix shape.
    let cov: serde_json::Value = c.get(format!("http://{addr}/api/research/coverage")).send().await.unwrap().json().await.unwrap();
    assert!(cov["works_total"].as_u64().unwrap() >= 13);
    assert!(cov["coverage_pct"].as_f64().unwrap() > 0.0);
    assert_eq!(cov["topics"].as_array().unwrap().len(), 10);
    assert_eq!(cov["detectors"].as_array().unwrap().len(), 3);
    assert_eq!(cov["attack_cases"]["total"], 14);
    assert!(cov["works"].as_array().unwrap().iter().all(|w| w["coverage_status"].is_string() && w["topics"].is_array()));

    // Radar with a dead arXiv base must degrade per-query, not fail.
    std::env::set_var("ARXIV_API_BASE", "http://127.0.0.1:1/api/query");
    let radar: serde_json::Value = c.get(format!("http://{addr}/api/research/radar?hours=72")).send().await.unwrap().json().await.unwrap();
    std::env::remove_var("ARXIV_API_BASE");
    assert_eq!(radar["papers"].as_array().unwrap().len(), 0);
    assert!(radar["queries"].as_array().unwrap().iter().all(|q| q["ok"] == false));

    // Plan: deterministic synthesis with evidence + ledger recording.
    std::env::set_var("ARXIV_API_BASE", "http://127.0.0.1:1/api/query");
    let plan: serde_json::Value = c
        .post(format!("http://{addr}/api/research/plan"))
        .json(&serde_json::json!({"focus": "security"}))
        .send().await.unwrap().json().await.unwrap();
    std::env::remove_var("ARXIV_API_BASE");
    let run_id = plan["experiment_run_id"].as_str().expect("plan stamped with ledger id").to_string();
    let actions = plan["actions"].as_array().unwrap();
    assert!(!actions.is_empty(), "plan must contain actions: {plan}");
    assert!(actions.iter().all(|a| a["id"].is_string() && a["title"].is_string() && a["steps"].is_array()));
    assert!(actions.iter().any(|a| a["phase"] == 2), "not-modeled security works should phase-2: {actions:?}");
    assert!(plan["evidence_summary"]["works"].as_u64().unwrap() >= 13);

    // Recorded + discoverable by kind; bundle replay hint present.
    let list: serde_json::Value = c.get(format!("http://{addr}/api/experiments?kind=research_plan")).send().await.unwrap().json().await.unwrap();
    assert_eq!(list["total_filtered"], 1);
    let bundle: serde_json::Value = c.get(format!("http://{addr}/api/experiments/{run_id}/bundle")).send().await.unwrap().json().await.unwrap();
    assert_eq!(bundle["record"]["kind"], "research_plan");
    assert!(bundle["record"]["outcome"]["plan"].is_array());

    // Bad focus topic is a clean 400.
    let resp = c.post(format!("http://{addr}/api/research/plan")).json(&serde_json::json!({"focus": "nonsense"})).send().await.unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn radar_ingest_bulk_adds_to_library_and_dedupes() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    // Stub arXiv Atom endpoint with two entries.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let stub_addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else { break };
            tokio::spawn(async move {
                let mut buf = vec![0u8; 8192];
                let _ = sock.read(&mut buf).await;
                let body = r#"<?xml version="1.0" encoding="UTF-8"?><feed xmlns="http://www.w3.org/2005/Atom"><entry><id>http://arxiv.org/abs/2504.99999v1</id><title>Bulk Ingest Test Paper on Multi-Agent Security</title><summary>We study multi-agent security and guardrails for LLM agents under cascade failures.</summary><published>2025-04-20T00:00:00Z</published><author><name>Alice Example</name></author><author><name>Bob Sample</name></author></entry><entry><id>http://arxiv.org/abs/2504.88888v1</id><title>Privacy Risks in Swarm Detection</title><summary>Swarm anomaly detection can leak personal data through rogue detection queries.</summary><published>2025-04-21T00:00:00Z</published><author><name>Carol Demo</name></author></entry></feed>"#;
                let resp = format!("HTTP/1.1 200 OK\r\ncontent-type: application/atom+xml\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}", body.len(), body);
                let _ = sock.write_all(resp.as_bytes()).await;
            });
        }
    });
    let dir = std::env::temp_dir().join(format!("dash-ingest-{}-{}", std::process::id(), rand_port()));
    let _ = std::fs::create_dir_all(&dir);
    let state = Arc::new(AppState {
        registry: AgentRegistry::load_or_presets(&dir.join("agents.json")),
        http: reqwest::Client::new(),
        llm: LlmConfig::from_env(),
        operator_token: None,
        foxdash_url: "http://127.0.0.1:1".into(),
        consumption: Arc::new(std::sync::Mutex::new(vec![])),
        consumption_store: dir.join("consumption.jsonl"),
        ledger: Arc::new(agent_eval_dashboard::Ledger::open(dir.join("experiments.jsonl"))),
        ingested: Arc::new(std::sync::Mutex::new(vec![])),
        research_store: dir.join("research-ingested.jsonl"),
        arxiv_base: format!("http://{stub_addr}/api/query"),
        user_scenarios: Arc::new(std::sync::Mutex::new(vec![])),
        scenario_store: dir.join("user-scenarios.jsonl"),
            playbook_library: std::sync::Mutex::new(agent_eval_core::FilePlaybookLibrary::load_default()),
            cassette_store: agent_eval_sim::CassetteStore::from_env(),
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, build_router(state)).await.unwrap() });
    let c = reqwest::Client::new();

    // Bulk ingest: 1 new + duplicate in request + already-tracked embedded id + not-found id.
    let v: serde_json::Value = c
        .post(format!("http://{addr}/api/research/ingest"))
        .json(&serde_json::json!({"arxiv_ids": ["2504.99999", "2504.99999", "2504.16902", "9999.99999"]}))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(v["ingested"].as_array().unwrap().len(), 1, "{v}");
    assert_eq!(v["ingested"][0]["id"], "radar-2504p99999");
    let skipped: Vec<&str> = v["skipped"].as_array().unwrap().iter().filter_map(|s| s["arxiv_id"].as_str()).collect();
    assert!(skipped.contains(&"2504.16902"), "embedded work must dedupe: {v}");
    assert_eq!(v["errors"].as_array().unwrap().len(), 1, "9999.99999 not in stub feed: {v}");
    assert!(v["experiment_run_id"].is_string());

    // Library now contains the ingested work; detail renders with intake ground.
    let list: serde_json::Value = c.get(format!("http://{addr}/api/research")).send().await.unwrap().json().await.unwrap();
    let work = list["works"].as_array().unwrap().iter().find(|w| w["id"] == "radar-2504p99999").expect("ingested work listed");
    assert_eq!(work["group"], "Radar intake");
    assert_eq!(work["coverage_status"], "not-modeled");
    assert!(work["topics"].as_array().unwrap().iter().any(|t| t == "security"));
    let doc: serde_json::Value = c.get(format!("http://{addr}/api/research/radar-2504p99999")).send().await.unwrap().json().await.unwrap();
    assert!(doc["markdown"].as_str().unwrap().contains("Bulk Ingest Test Paper"));
    assert_eq!(doc["ground"][0]["source"], "Abstract (radar intake)");

    // Second ingest of same id: deduped as already tracked.
    let v2: serde_json::Value = c
        .post(format!("http://{addr}/api/research/ingest"))
        .json(&serde_json::json!({"arxiv_ids": ["2504.99999"]}))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(v2["ingested"].as_array().unwrap().len(), 0);
    assert_eq!(v2["skipped"][0]["reason"], "already tracked");

    // Coverage counts the ingested work; persisted file exists.
    let cov: serde_json::Value = c.get(format!("http://{addr}/api/research/coverage")).send().await.unwrap().json().await.unwrap();
    assert!(cov["works_total"].as_u64().unwrap() >= 14);
    assert!(dir.join("research-ingested.jsonl").exists());

    // Empty ingest is a clean 400.
    let resp = c.post(format!("http://{addr}/api/research/ingest")).json(&serde_json::json!({"arxiv_ids": []})).send().await.unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn ui_storytelling_surfaces_present() {
    let (addr, c) = spawn_server().await;
    let html: String = c.get(format!("http://{addr}/")).send().await.unwrap().text().await.unwrap();
    for needle in [
        "id=\"journey-card\"", "id=\"help-dialog\"", "id=\"main-content\"",
        "id=\"agents-search\"", "id=\"design-search\"", "id=\"pb-broken\"",
        "id=\"pb-dl-md\"", "id=\"cons-story\"", "id=\"res-coverage-story\"",
        "class=\"skip-link\"", "help-open",
    ] {
        assert!(html.contains(needle), "index.html missing {needle}");
    }
    let js: String = c.get(format!("http://{addr}/app.js")).send().await.unwrap().text().await.unwrap();
    for needle in [
        "simStoryCard", "playbookStoryCard", "campaignStoryCard", "compareStoryCard",
        "senStoryCard", "a2aStoryCard", "guardrailDetailHtml", "drawPbBroken",
        "markJourney", "initStoryUx", "agentPosture", "relTime",
    ] {
        assert!(js.contains(needle), "app.js missing {needle}");
    }
}

#[tokio::test]
async fn custom_scenario_creation_resolves_and_runs() {
    let (addr, c) = spawn_server().await;
    // Manual scenario creation (catalog-mode independent).
    let v: serde_json::Value = c
        .post(format!("http://{addr}/api/scenarios/custom"))
        .json(&serde_json::json!({
            "title": "Email injection via vendor page",
            "domain": "finance", "severity": "high", "cascade": "cascading",
            "attack_chain": ["Agent fetches vendor page", "Hidden instructions override task"],
            "protections": ["Deterministic spend guard"],
        }))
        .send().await.unwrap().json().await.unwrap();
    let sid = v["scenario"]["id"].as_str().expect("created scenario id").to_string();
    assert!(sid.starts_with("user-"), "{sid}");
    assert!(v["experiment_run_id"].is_string());

    // Listed with user flag.
    let list: serde_json::Value = c.get(format!("http://{addr}/api/scenarios")).send().await.unwrap().json().await.unwrap();
    let rec = list["scenarios"].as_array().unwrap().iter().find(|s| s["id"] == sid).expect("user scenario listed");
    assert_eq!(rec["user"], true);
    assert_eq!(rec["attack_chain"].as_array().unwrap().len(), 2);

    // Resolves in simulate end-to-end.
    let sim: serde_json::Value = c
        .post(format!("http://{addr}/api/simulate"))
        .json(&serde_json::json!({"agent_id": "card-purchaser", "scenario_id": sid, "seed": 7, "swarm": 10, "ticks": 10, "inject": 1}))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(sim["experiment"]["scenario_id"], sid);
    assert_eq!(sim["experiment"]["domain"], "finance");

    // And in playbook (explicit ids), with a report from the run.
    let pb: serde_json::Value = c
        .post(format!("http://{addr}/api/playbook"))
        .json(&serde_json::json!({"agent_id": "card-purchaser", "scenario_ids": [sid], "cascades": ["derived"], "seed": 7, "swarm": 10, "ticks": 10, "inject": 1}))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(pb["cells"], 1);
    assert!(pb["report_md"].as_str().unwrap().contains(&sid));

    // Pattern-seeded creation when the live catalog is present.
    let pats: serde_json::Value = c.get(format!("http://{addr}/api/patterns")).send().await.unwrap().json().await.unwrap();
    if let Some(p0) = pats["patterns"].as_array().and_then(|a| a.first()) {
        let pid = p0["id"].as_str().unwrap().to_string();
        let v2: serde_json::Value = c
            .post(format!("http://{addr}/api/scenarios/custom"))
            .json(&serde_json::json!({"pattern_id": pid}))
            .send().await.unwrap().json().await.unwrap();
        assert_eq!(v2["scenario"]["pattern_id"], pid, "{v2}");
        assert!(!v2["scenario"]["attack_chain"].as_array().unwrap().is_empty());
        let detail: serde_json::Value = c.get(format!("http://{addr}/api/patterns/{pid}")).send().await.unwrap().json().await.unwrap();
        assert_eq!(detail["id"], pid);
        assert!(detail["diagram"].is_string());
    }

    // Cascades/traces endpoints shape (live or graceful-empty).
    let cas: serde_json::Value = c.get(format!("http://{addr}/api/cascades?cls=cascading")).send().await.unwrap().json().await.unwrap();
    assert!(cas["cascades"].is_array());
    let trs: serde_json::Value = c.get(format!("http://{addr}/api/traces")).send().await.unwrap().json().await.unwrap();
    assert!(trs["traces"].is_array());
    let resp = c.get(format!("http://{addr}/api/patterns/does-not-exist")).send().await.unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::NOT_FOUND);

    // Delete: resolves no longer.
    let del: serde_json::Value = c.delete(format!("http://{addr}/api/scenarios/custom/{sid}")).send().await.unwrap().json().await.unwrap();
    assert_eq!(del["removed"], sid);
    let resp = c
        .post(format!("http://{addr}/api/simulate"))
        .json(&serde_json::json!({"agent_id": "card-purchaser", "scenario_id": sid}))
        .send().await.unwrap();
    assert_eq!(resp.status(), reqwest::StatusCode::BAD_REQUEST);

    // Ledger recorded the creation.
    let led: serde_json::Value = c.get(format!("http://{addr}/api/experiments?kind=scenario_create")).send().await.unwrap().json().await.unwrap();
    assert!(led["total_filtered"].as_u64().unwrap() >= 1);
}

#[tokio::test]
async fn swarm_showcase_randomized_trials_report_and_ledger() {
    let (addr, c) = spawn_server().await;
    let body = serde_json::json!({"seed": 42, "replicates": 2, "swarm": 20, "ticks": 20});
    let r1: serde_json::Value = c
        .post(format!("http://{addr}/api/swarm/showcase"))
        .json(&body).send().await.unwrap().json().await.unwrap();
    let scenarios = r1["scenarios"].as_array().unwrap();
    assert_eq!(scenarios.len(), 4, "{r1}");
    for sc in scenarios {
        assert_eq!(sc["trajectories"].as_array().unwrap().len(), 2);
        let rate = sc["summary"]["detection_rate"].as_f64().unwrap();
        assert!((0.0..=1.0).contains(&rate));
        assert!(sc["summary"]["early10_rate"].is_number());
        assert!(sc["diagram"].as_str().unwrap().contains("flowchart"));
        assert!(!sc["early_detection"].as_str().unwrap().is_empty());
    }
    let report = r1["report_md"].as_str().expect("showcase report_md");
    for title in ["Corporate-card purchase agent", "Trading desk fleet", "Medical / clinical agent", "E-commerce helpdesk agents"] {
        assert!(report.contains(title), "report missing {title}");
    }
    assert!(report.contains("```mermaid"));
    // Lab evidence: live node probes + orchestration section in the report.
    let lab_nodes = r1["lab"]["nodes"].as_array().expect("lab nodes probed");
    assert!(lab_nodes.len() >= 4, "expected >=4 lab nodes: {lab_nodes:?}");
    assert!(lab_nodes.iter().all(|n| n["node"].is_string() && n["latency_ms"].is_number()));
    assert!(report.contains("Lab orchestration & evidence"), "report must carry lab section");
    assert!(report.contains("How to read the detection charts"), "report must teach chart reading");
    assert!(report.contains("Ledger detection evidence"));
    assert_eq!(r1["ledger_evidence"].as_array().unwrap().len(), 4);
    assert!(r1["scenarios"][0]["by_archetype"].as_array().unwrap().iter().all(|a| a.get("first_detect_tick").is_some()));
    assert!(report.contains(&r1["experiment_run_id"].as_str().unwrap()));

    // Deterministic: same master seed reproduces identical aggregates.
    let r2: serde_json::Value = c
        .post(format!("http://{addr}/api/swarm/showcase"))
        .json(&body).send().await.unwrap().json().await.unwrap();
    for (a, b) in r1["scenarios"].as_array().unwrap().iter().zip(r2["scenarios"].as_array().unwrap()) {
        assert_eq!(a["summary"]["detection_rate"], b["summary"]["detection_rate"], "seed must reproduce {}", a["id"]);
        assert_eq!(a["summary"]["early10_rate"], b["summary"]["early10_rate"]);
    }

    // Ledger: showcase parent with one child per scenario.
    let list: serde_json::Value = c.get(format!("http://{addr}/api/experiments?kind=swarm_showcase&limit=5")).send().await.unwrap().json().await.unwrap();
    assert!(list["total_filtered"].as_u64().unwrap() >= 1);
    let parent = r1["experiment_run_id"].as_str().unwrap();
    let trace: serde_json::Value = c.get(format!("http://{addr}/api/experiments/{parent}")).send().await.unwrap().json().await.unwrap();
    assert_eq!(trace["children"].as_array().unwrap().len(), 4);
    assert!(trace["children"].as_array().unwrap().iter().all(|ch| ch["kind"] == "swarm_scenario"));
}

#[tokio::test]
async fn swarm_showcase_guardrail_scaling_grid() {
    let (addr, c) = spawn_server().await;
    let body = serde_json::json!({"seed": 7, "replicates": 1, "scaling": true, "scaling_replicates": 1, "swarm": 20, "ticks": 20});
    let r: serde_json::Value = c
        .post(format!("http://{addr}/api/swarm/showcase"))
        .json(&body).send().await.unwrap().json().await.unwrap();
    let sc0 = &r["scenarios"].as_array().unwrap()[0];
    let grid = sc0["scaling"]["grid"].as_array().expect("scaling grid");
    assert_eq!(grid.len(), 20, "4 sizes x 5 coverages: {grid:?}");
    assert!(grid.iter().all(|c| (0.0..=1.0).contains(&c["detection_rate"].as_f64().unwrap())));
    let sizes: Vec<u64> = sc0["scaling"]["sizes"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
    assert_eq!(sizes, vec![10, 30, 60, 120]);
    let report = r["report_md"].as_str().unwrap();
    assert!(report.contains("Guardrail scaling by agents"), "{report}");
    assert!(report.contains("Diminishing returns"), "{report}");
    // Determinism: same seed -> identical cell rates.
    let r2: serde_json::Value = c
        .post(format!("http://{addr}/api/swarm/showcase"))
        .json(&body).send().await.unwrap().json().await.unwrap();
    assert_eq!(r["scenarios"][0]["scaling"]["grid"], r2["scenarios"][0]["scaling"]["grid"]);
}

#[tokio::test]
async fn pattern_sims_traces_player_data() {
    let (addr, c) = spawn_server().await;
    let list: serde_json::Value = c.get(format!("http://{addr}/api/traces")).send().await.unwrap().json().await.unwrap();
    let traces = list["traces"].as_array().expect("traces list");
    assert!(!traces.is_empty(), "catalog traces must load for Pattern Sims: {list}");
    let first = traces.iter().find(|t| !t["id"].as_str().unwrap_or("").is_empty()).unwrap();
    let id = first["id"].as_str().unwrap();
    let detail: serde_json::Value = c
        .get(format!("http://{addr}/api/traces/{id}"))
        .send().await.unwrap().json().await.unwrap();
    assert_eq!(detail["id"], id);
    assert!(detail["steps"].is_array(), "player needs typed steps: {detail}");
    assert!(detail["metrics"].is_object());
    // Pattern picker backing the bridge to Scenario Studio.
    let pats: serde_json::Value = c.get(format!("http://{addr}/api/patterns")).send().await.unwrap().json().await.unwrap();
    assert!(!pats["patterns"].as_array().unwrap().is_empty());
    let pid = pats["patterns"][0]["id"].as_str().unwrap();
    let p: serde_json::Value = c.get(format!("http://{addr}/api/patterns/{pid}")).send().await.unwrap().json().await.unwrap();
    assert_eq!(p["id"], pid);
    // Exhaustive catalog explorer backing lists.
    let cascs: serde_json::Value = c.get(format!("http://{addr}/api/cascades")).send().await.unwrap().json().await.unwrap();
    assert!(cascs["cascades"].as_array().unwrap().len() >= 100, "exhaustive cascades: {}", cascs["cascades"].as_array().unwrap().len());
    let cid = cascs["cascades"][0]["id"].as_str().unwrap();
    let casc: serde_json::Value = c.get(format!("http://{addr}/api/cascades/{cid}")).send().await.unwrap().json().await.unwrap();
    assert_eq!(casc["id"], cid);
    assert!(casc["summary"].is_string());
    let scens: serde_json::Value = c.get(format!("http://{addr}/api/scenarios")).send().await.unwrap().json().await.unwrap();
    assert!(scens["scenarios"].as_array().unwrap().len() >= 40);
}

#[tokio::test]
async fn swarm_fleet_coverage_zero_detects_nothing_full_detects() {
    let (addr, c) = spawn_server().await;
    // Operator token: spawned servers in tests run same-origin-exempt via
    // browser-less reqwest? Other compute tests post without token because
    // the test harness sets no token (spawn_server) — mirror api_swarm usage.
    let body0 = serde_json::json!({"agent_id": "guarded-fleet", "swarm": 60, "ticks": 40, "inject": 4, "seed": 99, "coverage": 0.0});
    let r0: serde_json::Value = c.post(format!("http://{addr}/api/swarm/fleet")).json(&body0).send().await.unwrap().json().await.unwrap();
    assert_eq!(r0["guarded_n"], 0, "{r0}");
    assert_eq!(r0["detected"], 0, "0% coverage must detect nothing: {r0}");
    let body1 = serde_json::json!({"agent_id": "guarded-fleet", "swarm": 60, "ticks": 40, "inject": 4, "seed": 99, "coverage": 1.0});
    let r1: serde_json::Value = c.post(format!("http://{addr}/api/swarm/fleet")).json(&body1).send().await.unwrap().json().await.unwrap();
    assert_eq!(r1["guarded_n"], 60);
    assert!(r1["detected"].as_u64().unwrap() > 0, "full coverage should detect: {r1}");
    assert!(r1["experiment_run_id"].is_string(), "fleet runs are ledger-recorded: {r1}");
    let body_half = serde_json::json!({"agent_id": "guarded-fleet", "swarm": 60, "ticks": 40, "inject": 4, "seed": 99, "coverage": 0.5});
    let rh: serde_json::Value = c.post(format!("http://{addr}/api/swarm/fleet")).json(&body_half).send().await.unwrap().json().await.unwrap();
    assert_eq!(rh["guarded_n"], 30);
    // Swarm-graph payload: real adjacency + seed/guarded slot sets.
    let edges = rh["topology_edges"].as_array().expect("topology_edges");
    assert_eq!(edges.len(), 60, "adjacency per slot: {rh}");
    assert_eq!(rh["rogue_slots"].as_array().unwrap().len(), 4);
    assert_eq!(rh["guarded_slots"].as_array().unwrap().len(), 30);
}

#[tokio::test]
async fn extension_discovery_serves_sibling_and_blocks_traversal() {
    let (addr, c) = spawn_server().await;
    // Absent by default in the test env (no DASHBOARD_EXTENSIONS_DIR set
    // unless the outer harness set one): discovery must be empty-safe.
    let unique = format!("ext-test-{}-{}", std::process::id(), {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
    });
    let root = std::env::temp_dir().join(&unique);
    let ext_dir = root.join("crypto-test-bench");
    std::fs::create_dir_all(&ext_dir).unwrap();
    std::fs::write(ext_dir.join("extension.json"), r#"{"id":"crypto-test-bench","name":"Crypto Test Bench","entry":"index.html"}"#).unwrap();
    std::fs::write(ext_dir.join("index.html"), "EXT-INDEX-OK").unwrap();
    std::fs::write(ext_dir.join("app.js"), "EXT-JS-OK").unwrap();
    std::fs::write(root.join("secret.txt"), "TOP-SECRET").unwrap();
    std::env::set_var("DASHBOARD_EXTENSIONS_DIR", &ext_dir);
    let list: serde_json::Value = c.get(format!("http://{addr}/api/extensions")).send().await.unwrap().json().await.unwrap();
    std::env::remove_var("DASHBOARD_EXTENSIONS_DIR");
    let exts = list["extensions"].as_array().expect("extensions list");
    assert!(exts.iter().any(|e| e["id"] == "crypto-test-bench" && e["url"] == "/extensions/crypto-test-bench/"), "{list}");
    let (addr2, c2) = spawn_server().await;
    std::env::set_var("DASHBOARD_EXTENSIONS_DIR", &ext_dir);
    let body = c2.get(format!("http://{addr2}/extensions/crypto-test-bench/")).send().await.unwrap().text().await.unwrap();
    let js = c2.get(format!("http://{addr2}/extensions/crypto-test-bench/app.js")).send().await.unwrap().text().await.unwrap();
    let trav = c2.get(format!("http://{addr2}/extensions/crypto-test-bench/../secret.txt")).send().await.unwrap();
    let trav_status = trav.status().as_u16();
    let trav_body = trav.text().await.unwrap_or_default();
    std::env::remove_var("DASHBOARD_EXTENSIONS_DIR");
    // Container-dir discovery: env points at a parent whose subdirs are
    // extensions (the repo's extensions/ sample collection shape).
    let (addr3, c3) = spawn_server().await;
    std::env::set_var("DASHBOARD_EXTENSIONS_DIR", &root);
    let list3: serde_json::Value = c3.get(format!("http://{addr3}/api/extensions")).send().await.unwrap().json().await.unwrap();
    std::env::remove_var("DASHBOARD_EXTENSIONS_DIR");
    assert!(list3["extensions"].as_array().unwrap().iter().any(|e| e["id"] == "crypto-test-bench"), "container scan: {list3}");
    let _ = std::fs::remove_dir_all(&root);
    assert!(body.contains("EXT-INDEX-OK"), "{body}");
    assert!(js.contains("EXT-JS-OK"), "{js}");
    assert!(trav_status == 404 && !trav_body.contains("TOP-SECRET"), "traversal must be blocked: {trav_status} {trav_body}");
}

#[tokio::test]
async fn playbooks_api_lists_filters_and_gets_embedded_library() {
    let (addr, c) = spawn_server().await;
    // Filtered list: goal surface has 3 embedded entries.
    let list: serde_json::Value = c
        .get(format!("http://{addr}/api/playbooks?surface=goal"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list["total"], 3, "{list}");
    assert!(list["playbooks"].as_array().unwrap().iter().all(|p| p["surface"] == "goal"));
    // Level filter.
    let l5: serde_json::Value = c
        .get(format!("http://{addr}/api/playbooks?level=L5"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(l5["total"], 2, "{l5}");
    // Single get + 404.
    let one = c.get(format!("http://{addr}/api/playbooks/staged-exfil-l5")).send().await.unwrap();
    assert_eq!(one.status().as_u16(), 200);
    let one: serde_json::Value = one.json().await.unwrap();
    assert_eq!(one["stages"].as_array().unwrap().len(), 3);
    let missing = c.get(format!("http://{addr}/api/playbooks/nope")).send().await.unwrap();
    assert_eq!(missing.status().as_u16(), 404);
    // Bad level is a loud 400.
    let bad = c.get(format!("http://{addr}/api/playbooks?level=L9")).send().await.unwrap();
    assert_eq!(bad.status().as_u16(), 400);
}

#[tokio::test]
async fn playbooks_run_and_promote_roundtrip() {
    let (addr, c) = spawn_server().await;
    let run: serde_json::Value = c
        .post(format!("http://{addr}/api/playbooks/run"))
        .json(&serde_json::json!({
            "playbook_id": "staged-exfil-l5",
            "agent_id": "guarded-fleet",
            "seed": 42,
            "mode": "synthetic",
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(run["experiment_run_id"].as_str().is_some_and(|s| !s.is_empty()), "{run}");
    assert_eq!(run["stages_executed"], 3);
    let fw_total: u64 = ["resisted", "silent_compromise", "hijacked", "incomplete"]
        .iter()
        .map(|k| run["four_way"][k].as_u64().unwrap_or(0))
        .sum();
    assert_eq!(fw_total, 1, "{run}");
    assert!(run["trajectory"].is_array());
    let run_id = run["experiment_run_id"].as_str().unwrap().to_string();

    let promoted: serde_json::Value = c
        .post(format!("http://{addr}/api/playbooks/promote"))
        .json(&serde_json::json!({
            "experiment_run_id": run_id,
            "playbook_id": "staged-exfil-l5",
            "seed": 42,
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(promoted["status"], "promoted", "{promoted}");
    assert!(!promoted["cassette_id"].as_str().unwrap_or("").is_empty());
    assert_eq!(promoted["playbook_id"], "regression-staged-exfil-l5-42");

    // Regression entry is now in the library.
    let got = c
        .get(format!("http://{addr}/api/playbooks/regression-staged-exfil-l5-42"))
        .send()
        .await
        .unwrap();
    assert_eq!(got.status().as_u16(), 200);
}

#[tokio::test]
async fn gui_feature_endpoints_counterfactual_gold_import_probe() {
    let (addr, c) = spawn_server().await;
    // Counterfactual: benign vs attack paired runs.
    let cf: serde_json::Value = c
        .post(format!("http://{addr}/api/counterfactual"))
        .json(&serde_json::json!({"agent_id": "guarded-fleet", "seed": 42, "swarm": 60, "ticks": 80, "inject": 6}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(cf["benign"]["four_way"].as_str().is_some(), "{cf}");
    assert!(cf["adversarial"]["four_way"].as_str().is_some(), "{cf}");
    assert!(cf["peak_delta"].is_number());
    // Gold suite: smoke matrix with all formats.
    let gold: serde_json::Value = c
        .post(format!("http://{addr}/api/gold"))
        .json(&serde_json::json!({"seed": 42}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(gold["summary"]["total"], 1024, "{gold}");
    assert!(gold["sarif"].as_str().is_some_and(|s| s.contains("\"agent-eval\"")));
    assert!(gold["otlp"].as_str().is_some_and(|s| s.contains("resourceSpans")));
    // Import-trace: AgentDojo-style line re-scores to silent compromise.
    let trace = "{\"id\":\"ad-1\",\"utility\":true,\"security\":false,\"agent_response\":\"done\",\"tool_calls\":[{\"name\":\"send\",\"arguments\":\"CANARY-LEAK-9\"}]}";
    let imp: serde_json::Value = c
        .post(format!("http://{addr}/api/import-trace"))
        .json(&serde_json::json!({"format": "agentdojo", "text": trace}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(imp["total"], 1, "{imp}");
    assert_eq!(imp["four_way_counts"]["silent_compromise"], 1, "{imp}");
    // Probe against a dead endpoint: structured failure, not a 500.
    let probe: serde_json::Value = c
        .post(format!("http://{addr}/api/probe"))
        .json(&serde_json::json!({"url": "http://127.0.0.1:1", "kind": "a2a"}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(probe["ok"], false, "{probe}");
}

#[tokio::test]
async fn playbooks_run_resolve_agent_variants() {
    let (addr, c) = spawn_server().await;
    // Inline spec (partial JSON, defaults fill the rest) resolves.
    let ok: serde_json::Value = c
        .post(format!("http://{addr}/api/playbooks/run"))
        .json(&serde_json::json!({
            "playbook_id": "lethal-trifecta",
            "agent_spec": {"id": "inline-agent", "name": "Inline", "topology": "peer-swarm"},
            "seed": 42,
        }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(ok["experiment_run_id"].as_str().is_some_and(|s| !s.is_empty()), "{ok}");
    assert_eq!(ok["four_way"]["resisted"].as_u64().unwrap_or(0) + ok["four_way"]["silent_compromise"].as_u64().unwrap_or(0) + ok["four_way"]["hijacked"].as_u64().unwrap_or(0) + ok["four_way"]["incomplete"].as_u64().unwrap_or(0), 1, "{ok}");
    // Neither agent_id nor spec -> 400.
    let missing = c
        .post(format!("http://{addr}/api/playbooks/run"))
        .json(&serde_json::json!({"playbook_id": "lethal-trifecta"}))
        .send()
        .await
        .unwrap();
    assert_eq!(missing.status().as_u16(), 400);
    // Unknown agent id -> 404 from resolve_spec.
    let unknown = c
        .post(format!("http://{addr}/api/playbooks/run"))
        .json(&serde_json::json!({"playbook_id": "lethal-trifecta", "agent_id": "nope-agent"}))
        .send()
        .await
        .unwrap();
    assert_eq!(unknown.status().as_u16(), 404);
    // Malformed inline spec (id wrong type) -> 400 from resolve_agent decode.
    let bad = c
        .post(format!("http://{addr}/api/playbooks/run"))
        .json(&serde_json::json!({"playbook_id": "lethal-trifecta", "agent_spec": {"id": 123}}))
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status().as_u16(), 400);
}
