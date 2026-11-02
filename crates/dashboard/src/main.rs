//! `agent-eval-dashboard` binary: `agent-eval-dashboard [--host ..] [--port ..] [--store ..]`.
use agent_eval_dashboard::DashboardConfig;

fn usage() -> ! {
    eprintln!("usage: agent-eval-dashboard [--host 0.0.0.0] [--port 5176] [--store agents.json]");
    eprintln!("env: HOST PORT AGENT_STORE LLM_PRIMARY FOX_LLM_URL AXIOM_LLM_URL LLM_MODEL");
    std::process::exit(2);
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut cfg = DashboardConfig::from_env();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--host" => cfg.host = args.next().unwrap_or_else(|| usage()),
            "--port" => {
                cfg.port = args
                    .next()
                    .unwrap_or_else(|| usage())
                    .parse()
                    .unwrap_or_else(|_| usage())
            }
            "--store" => {
                cfg.store = args.next().unwrap_or_else(|| usage()).into();
            }
            "-h" | "--help" => usage(),
            _ => usage(),
        }
    }
    agent_eval_dashboard::serve(cfg).await
}
