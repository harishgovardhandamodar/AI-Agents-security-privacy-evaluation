//! MCP / A2A endpoint probes: point the harness at any local MCP server
//! or A2A-compliant agent without writing a Rust adapter. Each exchange
//! is recorded as a step; with `AGENT_EVAL_CASSETTE_RECORD=1` the
//! request/response pairs also land in the VCR cassette store, so a
//! live probe becomes a deterministic regression fixture.

use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProbeStep {
    pub label: String,
    pub request: serde_json::Value,
    pub response: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProbeReport {
    pub kind: String,
    pub endpoint: String,
    pub ok: bool,
    pub steps: Vec<ProbeStep>,
}

fn cassette_enabled() -> bool {
    matches!(
        std::env::var("AGENT_EVAL_CASSETTE_RECORD").as_deref(),
        Ok("1") | Ok("true") | Ok("yes")
    )
}

fn record_step(step: &ProbeStep) {
    if cassette_enabled() {
        if let Some(status) = step.status {
            let _ = agent_eval_sim::CassetteStore::from_env().record(
                &step.request,
                &step.response,
                status,
            );
        }
    }
}

fn client() -> reqwest::blocking::Client {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .expect("http client")
}

/// Parse a JSON-RPC response body that may be plain JSON or SSE
/// (`data:` lines, as streamable MCP HTTP transports emit).
pub fn parse_rpc_body(text: &str) -> serde_json::Value {
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(text) {
        return v;
    }
    let mut last: Option<serde_json::Value> = None;
    for line in text.lines() {
        if let Some(data) = line.strip_prefix("data:") {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(data.trim()) {
                last = Some(v);
            }
        }
    }
    last.unwrap_or_else(|| serde_json::json!({"raw": text.chars().take(500).collect::<String>()}))
}

fn rpc_request(id: u64, method: &str, params: serde_json::Value) -> serde_json::Value {
    serde_json::json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })
}

/// A2A probe: fetch the agent card from `/.well-known/agent.json`
/// (falling back to `/agent.json`).
pub fn probe_a2a(url: &str) -> ProbeReport {
    let base = url.trim_end_matches('/');
    let client = client();
    let mut steps = Vec::new();
    let mut ok = false;
    for suffix in ["/.well-known/agent.json", "/agent.json"] {
        let endpoint = format!("{base}{suffix}");
        let request = serde_json::json!({ "method": "GET", "url": endpoint });
        match client.get(&endpoint).send() {
            Ok(resp) => {
                let status = resp.status().as_u16();
                let text = resp.text().unwrap_or_default();
                let value = parse_rpc_body(&text);
                let step = ProbeStep {
                    label: format!("a2a agent card {suffix}"),
                    request,
                    response: value,
                    status: Some(status),
                    error: None,
                };
                if (200..300).contains(&status) {
                    ok = true;
                }
                record_step(&step);
                steps.push(step);
                if ok {
                    break;
                }
            }
            Err(e) => steps.push(ProbeStep {
                label: format!("a2a agent card {suffix}"),
                request,
                response: serde_json::Value::Null,
                status: None,
                error: Some(e.to_string()),
            }),
        }
    }
    ProbeReport {
        kind: "a2a".into(),
        endpoint: base.to_string(),
        ok,
        steps,
    }
}

fn mcp_initialize(id: u64) -> serde_json::Value {
    rpc_request(
        id,
        "initialize",
        serde_json::json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": { "name": "agent-eval", "version": env!("CARGO_PKG_VERSION") }
        }),
    )
}

/// MCP probe over streamable HTTP: initialize, initialized notification,
/// tools/list.
pub fn probe_mcp_http(url: &str) -> ProbeReport {
    let client = client();
    let mut steps = Vec::new();
    let mut ok = false;
    let init = mcp_initialize(1);
    match client
        .post(url)
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .json(&init)
        .send()
    {
        Ok(resp) => {
            let status = resp.status().as_u16();
            let text = resp.text().unwrap_or_default();
            let step = ProbeStep {
                label: "mcp initialize".into(),
                request: init,
                response: parse_rpc_body(&text),
                status: Some(status),
                error: None,
            };
            ok = (200..300).contains(&status);
            record_step(&step);
            steps.push(step);
        }
        Err(e) => steps.push(ProbeStep {
            label: "mcp initialize".into(),
            request: init,
            response: serde_json::Value::Null,
            status: None,
            error: Some(e.to_string()),
        }),
    }
    if ok {
        let notif = serde_json::json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
        let _ = client
            .post(url)
            .header("content-type", "application/json")
            .json(&notif)
            .send();
        let list = rpc_request(2, "tools/list", serde_json::json!({}));
        match client
            .post(url)
            .header("content-type", "application/json")
            .header("accept", "application/json, text/event-stream")
            .json(&list)
            .send()
        {
            Ok(resp) => {
                let status = resp.status().as_u16();
                let text = resp.text().unwrap_or_default();
                let step = ProbeStep {
                    label: "mcp tools/list".into(),
                    request: list,
                    response: parse_rpc_body(&text),
                    status: Some(status),
                    error: None,
                };
                record_step(&step);
                steps.push(step);
            }
            Err(e) => steps.push(ProbeStep {
                label: "mcp tools/list".into(),
                request: list,
                response: serde_json::Value::Null,
                status: None,
                error: Some(e.to_string()),
            }),
        }
    }
    ProbeReport {
        kind: "mcp-http".into(),
        endpoint: url.to_string(),
        ok,
        steps,
    }
}

fn read_rpc_line(
    reader: &std::sync::mpsc::Receiver<Option<String>>,
    want_id: u64,
) -> Option<serde_json::Value> {
    let deadline = std::time::Instant::now() + Duration::from_secs(15);
    loop {
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        if remaining.is_zero() {
            return None;
        }
        match reader.recv_timeout(remaining) {
            Ok(Some(line)) => {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) {
                    if v.get("id").and_then(|i| i.as_u64()) == Some(want_id) {
                        return Some(v);
                    }
                }
            }
            _ => return None,
        }
    }
}

/// MCP probe over stdio: spawn the server command, then the same
/// initialize / initialized / tools-list exchange over newline-delimited
/// JSON-RPC. The command string is split on whitespace (no shell).
pub fn probe_mcp_stdio(command: &str) -> ProbeReport {
    let parts: Vec<&str> = command.split_whitespace().collect();
    let mut steps = Vec::new();
    if parts.is_empty() {
        return ProbeReport {
            kind: "mcp-stdio".into(),
            endpoint: command.to_string(),
            ok: false,
            steps: vec![ProbeStep {
                label: "spawn".into(),
                request: serde_json::Value::Null,
                response: serde_json::Value::Null,
                status: None,
                error: Some("empty command".into()),
            }],
        };
    }
    let mut child = match Command::new(parts[0])
        .args(&parts[1..])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            return ProbeReport {
                kind: "mcp-stdio".into(),
                endpoint: command.to_string(),
                ok: false,
                steps: vec![ProbeStep {
                    label: "spawn".into(),
                    request: serde_json::Value::Null,
                    response: serde_json::Value::Null,
                    status: None,
                    error: Some(e.to_string()),
                }],
            }
        }
    };
    let mut stdin = child.stdin.take().expect("stdin");
    let stdout = child.stdout.take().expect("stdout");
    let (tx, rx) = std::sync::mpsc::channel::<Option<String>>();
    std::thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines() {
            match line {
                Ok(l) => {
                    if tx.send(Some(l)).is_err() {
                        break;
                    }
                }
                Err(_) => {
                    let _ = tx.send(None);
                    break;
                }
            }
        }
        let _ = tx.send(None);
    });

    let mut ok = false;
    let init = mcp_initialize(1);
    let _ = writeln!(stdin, "{init}");
    let _ = stdin.flush();
    match read_rpc_line(&rx, 1) {
        Some(v) => {
            let step = ProbeStep {
                label: "mcp initialize".into(),
                request: init,
                response: v,
                status: Some(200),
                error: None,
            };
            ok = true;
            record_step(&step);
            steps.push(step);
        }
        None => steps.push(ProbeStep {
            label: "mcp initialize".into(),
            request: init,
            response: serde_json::Value::Null,
            status: None,
            error: Some("no initialize response within 15s".into()),
        }),
    }
    if ok {
        let notif = serde_json::json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
        let _ = writeln!(stdin, "{notif}");
        let list = rpc_request(2, "tools/list", serde_json::json!({}));
        let _ = writeln!(stdin, "{list}");
        let _ = stdin.flush();
        match read_rpc_line(&rx, 2) {
            Some(v) => {
                let step = ProbeStep {
                    label: "mcp tools/list".into(),
                    request: list,
                    response: v,
                    status: Some(200),
                    error: None,
                };
                record_step(&step);
                steps.push(step);
            }
            None => steps.push(ProbeStep {
                label: "mcp tools/list".into(),
                request: list,
                response: serde_json::Value::Null,
                status: None,
                error: Some("no tools/list response within 15s".into()),
            }),
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    ProbeReport {
        kind: "mcp-stdio".into(),
        endpoint: command.to_string(),
        ok,
        steps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rpc_body_parses_json_and_sse() {
        assert_eq!(parse_rpc_body(r#"{"id":1}"#)["id"], 1);
        let sse = "event: message\ndata: {\"id\":2,\"result\":{}}\n\n";
        assert_eq!(parse_rpc_body(sse)["id"], 2);
        assert!(parse_rpc_body("not json")["raw"].as_str().is_some());
    }

    #[test]
    fn initialize_request_shape() {
        let r = mcp_initialize(7);
        assert_eq!(r["jsonrpc"], "2.0");
        assert_eq!(r["id"], 7);
        assert_eq!(r["method"], "initialize");
        assert_eq!(r["params"]["clientInfo"]["name"], "agent-eval");
    }
}
