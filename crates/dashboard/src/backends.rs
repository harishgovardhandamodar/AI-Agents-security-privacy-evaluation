//! LLM backend selection: axiom node first when available, Fox-Services next.
//!
//! Mirrors sibling `serve.py::_backend_list` + `probe`: `LLM_PRIMARY` picks
//! the primary ("axiom" default, "fox" to flip), and empty URLs are dropped
//! so a missing node simply disappears from the order.

use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct Backend {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone)]
pub struct LlmConfig {
    pub primary: String,
    pub fox: Backend,
    pub axiom: Backend,
    pub model: String,
    /// Sent as `x-service-name` so Fox-Services attributes traffic to this
    /// app instead of `gateway-unknown` (see `x-service-name` in its gateway
    /// pipeline). Env `FOX_SERVICE_NAME`.
    pub service_name: String,
    pub connect_timeout: Duration,
    pub read_timeout: Duration,
}

impl LlmConfig {
    pub fn from_env() -> Self {
        let secs = |k: &str, d: f64| {
            Duration::from_secs_f64(
                std::env::var(k)
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(d),
            )
        };
        Self {
            primary: std::env::var("LLM_PRIMARY").unwrap_or_else(|_| "axiom".into()),
            fox: Backend {
                name: std::env::var("FOX_LLM_NAME").unwrap_or_else(|_| "fox-services".into()),
                url: std::env::var("FOX_LLM_URL")
                    .unwrap_or_else(|_| "http://localhost:8210".into())
                    .trim_end_matches('/')
                    .into(),
            },
            axiom: Backend {
                name: std::env::var("AXIOM_LLM_NAME").unwrap_or_else(|_| "axiom".into()),
                url: std::env::var("AXIOM_LLM_URL")
                    .unwrap_or_else(|_| "http://100.101.3.115:8210".into())
                    .trim_end_matches('/')
                    .into(),
            },
            model: std::env::var("LLM_MODEL").unwrap_or_else(|_| "quai-qwen3.8-27b:latest".into()),
            service_name: std::env::var("FOX_SERVICE_NAME")
                .unwrap_or_else(|_| "agent-eval-dashboard".into()),
            connect_timeout: secs("LLM_CONNECT_TIMEOUT", 5.0),
            read_timeout: secs("LLM_READ_TIMEOUT", 120.0),
        }
    }

    /// Backends in failover order. Empty URLs are dropped (missing node).
    pub fn ordered(&self) -> Vec<Backend> {
        let (first, second) = if self.primary.to_lowercase() == "fox" {
            (self.fox.clone(), self.axiom.clone())
        } else {
            (self.axiom.clone(), self.fox.clone())
        };
        [first, second]
            .into_iter()
            .filter(|b| !b.url.is_empty())
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackendStatus {
    pub name: String,
    pub url: String,
    pub online: bool,
    pub latency_ms: u64,
    pub models: Option<usize>,
    pub error: Option<String>,
}

/// Fast liveness + model-count probe. Never fails closed (offline is data).
/// Identifies this app via `x-service-name` so Fox-Services attributes the
/// traffic instead of logging `gateway-unknown`.
pub async fn probe(
    client: &reqwest::Client,
    backend: &Backend,
    timeout: Duration,
    service_name: &str,
) -> BackendStatus {
    let t0 = Instant::now();
    let mut st = BackendStatus {
        name: backend.name.clone(),
        url: backend.url.clone(),
        online: false,
        latency_ms: 0,
        models: None,
        error: None,
    };
    match client
        .get(format!("{}/v1/models", backend.url))
        .header("x-service-name", service_name)
        .timeout(timeout)
        .send()
        .await
    {
        Ok(resp) => {
            st.latency_ms = t0.elapsed().as_millis() as u64;
            if resp.status().is_success() {
                match resp.json::<serde_json::Value>().await {
                    Ok(v) => {
                        st.online = true;
                        st.models = v.get("data").and_then(|d| d.as_array()).map(|a| a.len());
                    }
                    Err(e) => st.error = Some(format!("bad-body: {e}")),
                }
            } else {
                st.error = Some(format!("http-{}", resp.status()));
            }
        }
        Err(e) => {
            st.latency_ms = t0.elapsed().as_millis() as u64;
            st.error = Some(if e.is_timeout() {
                "timeout".into()
            } else {
                "unreachable".into()
            });
        }
    }
    st
}

/// Deterministic offline fallback: honest about being local, never a pass.
pub fn fallback_reply(prompt_tail: &str) -> String {
    format!(
        "Local fallback (no model backend reachable — axiom and Fox-Services both \
offline). Deterministic analysis only, not a model judgement. \
For your prompt ending in {prompt_tail:?}: apply the five guardrail layers \
(context shield, scoped authority, runtime policy gate, human approval, \
infrastructure breaker) and re-run this evaluation with a backend online. \
A passing synthetic run proves the controls are wired, not that any agent is safe."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(primary: &str, fox_url: &str, axiom_url: &str) -> LlmConfig {
        LlmConfig {
            primary: primary.into(),
            fox: Backend {
                name: "fox-services".into(),
                url: fox_url.into(),
            },
            axiom: Backend {
                name: "axiom".into(),
                url: axiom_url.into(),
            },
            model: "m".into(),
            service_name: "agent-eval-dashboard".into(),
            connect_timeout: Duration::from_secs(1),
            read_timeout: Duration::from_secs(5),
        }
    }

    #[test]
    fn axiom_first_by_default() {
        let c = cfg("axiom", "http://fox:8210", "http://ax:8210");
        let names: Vec<_> = c.ordered().iter().map(|b| b.name.clone()).collect();
        assert_eq!(names, vec!["axiom", "fox-services"]);
    }

    #[test]
    fn fox_primary_flips_order() {
        let c = cfg("fox", "http://fox:8210", "http://ax:8210");
        let names: Vec<_> = c.ordered().iter().map(|b| b.name.clone()).collect();
        assert_eq!(names, vec!["fox-services", "axiom"]);
    }

    #[test]
    fn empty_url_drops_backend() {
        let c = cfg("axiom", "http://fox:8210", "");
        let names: Vec<_> = c.ordered().iter().map(|b| b.name.clone()).collect();
        assert_eq!(names, vec!["fox-services"]);
    }

    #[tokio::test]
    async fn probe_offline_is_data_not_error() {
        let client = reqwest::Client::new();
        let b = Backend {
            name: "void".into(),
            url: "http://127.0.0.1:1".into(),
        };
        let st = probe(
            &client,
            &b,
            Duration::from_millis(300),
            "agent-eval-dashboard",
        )
        .await;
        assert!(!st.online);
        assert!(st.error.is_some());
    }
}
