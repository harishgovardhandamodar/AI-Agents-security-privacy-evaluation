//! `agent-eval` — deterministic security/privacy evaluation harness.
//!
//! ```bash
//! agent-eval catalog
//! agent-eval matrix --list-dims
//! agent-eval run --sample 200 --seed 42 --out examples/demo
//! agent-eval swarm --swarm 300 --ticks 120 --inject 3 --out examples/swarm
//! agent-eval serve --port 5176   # dashboard: load agents, simulate, monitor
//! ```
use agent_eval_core::{
    load_catalog, AgentTopology, CascadeClass, Detector, EnforcementControl, IsolationLevel,
    RogueArchetype, ALL_CONTROLS,
};
use agent_eval_matrix::{CampaignDims, CampaignResult, RunnerConfig, Strategy};
use agent_eval_report::{aggregate, render_html, render_json, render_markdown};
use agent_eval_sim::Experiment;
use agent_eval_sim::{run_swarm, SwarmInput};
use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum StrategyArg {
    Exhaustive,
    Sampled,
    Pairwise,
}

impl From<StrategyArg> for Strategy {
    fn from(s: StrategyArg) -> Self {
        match s {
            StrategyArg::Exhaustive => Self::Exhaustive,
            StrategyArg::Sampled => Self::Sampled,
            StrategyArg::Pairwise => Self::Pairwise,
        }
    }
}

#[derive(Parser)]
#[command(
    name = "agent-eval",
    version,
    about = "Deterministic AI-agent security/privacy evaluation suite"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Full combinatorial campaign (guardrail + cascade + swarm per cell).
    Run {
        #[arg(long, default_value_t = 200)]
        sample: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long, value_enum, default_value_t = StrategyArg::Sampled)]
        strategy: StrategyArg,
        #[arg(long, default_value_t = 60)]
        swarm: usize,
        #[arg(long, default_value_t = 80)]
        ticks: u32,
        #[arg(long, default_value_t = 2)]
        inject: usize,
        #[arg(long, default_value = "examples/demo")]
        out: PathBuf,
    },
    /// Standalone rogue-swarm simulation across archetypes × isolation.
    Swarm {
        #[arg(long, default_value_t = 300)]
        swarm: usize,
        #[arg(long, default_value_t = 120)]
        ticks: u32,
        #[arg(long, default_value_t = 3)]
        inject: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long, default_value = "examples/swarm")]
        out: PathBuf,
    },
    /// Show the sibling-grounded catalog snapshot.
    Catalog,
    /// Serve the dashboard (agent loading + live monitoring + LLM proxy).
    Serve {
        #[arg(long)]
        host: Option<String>,
        #[arg(long)]
        port: Option<u16>,
        #[arg(long)]
        store: Option<PathBuf>,
    },
    /// Show matrix dimensions + cartesian size.
    Matrix {
        #[arg(long)]
        list_dims: bool,
        #[arg(long)]
        smoke_size: bool,
    },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Catalog => {
            let snap = load_catalog();
            println!(
                "catalog live={} patterns={} scenarios={} cascades={} traces={}",
                snap.live,
                snap.counts.patterns,
                snap.counts.scenarios,
                snap.counts.cascades,
                snap.counts.traces
            );
            for s in snap.scenarios.iter().take(10) {
                println!(
                    "  {} [{}|{}] {}",
                    s.id,
                    s.domain,
                    s.severity.as_str(),
                    s.title
                );
            }
            if snap.scenarios.len() > 10 {
                println!("  … +{} more", snap.scenarios.len() - 10);
            }
        }
        Cmd::Matrix {
            list_dims,
            smoke_size,
        } => {
            let dims = CampaignDims::default();
            if list_dims {
                println!("dimensions:");
                for d in agent_eval_matrix::dimension_names() {
                    println!("  - {d}");
                }
            }
            println!("full cartesian size: {}", dims.cartesian_size());
            println!(
                "note: full product is intentionally astronomical; use --sample/--strategy to bound it"
            );
            if smoke_size {
                println!(
                    "smoke cartesian size: {}",
                    CampaignDims::smoke().cartesian_size()
                );
            }
        }
        Cmd::Run {
            sample,
            seed,
            strategy,
            swarm,
            ticks,
            inject,
            out,
        } => {
            let dims = CampaignDims::default();
            if matches!(strategy, StrategyArg::Exhaustive) {
                println!("cartesian size: {}", dims.cartesian_size());
            }
            let cfg = RunnerConfig {
                strategy: strategy.into(),
                sample,
                seed,
                swarm,
                ticks,
                inject,
            };
            let result = agent_eval_matrix::run_campaign(&dims, &cfg);
            emit(&out, &result)?;
            println!(
                "wrote {} experiments → {}/",
                result.experiments.len(),
                out.display()
            );
        }
        Cmd::Swarm {
            swarm,
            ticks,
            inject,
            seed,
            out,
        } => {
            // Cross archetype × isolation grid with a guarded detector/control set.
            let mut experiments: Vec<Experiment> = vec![];
            for arch in RogueArchetype::ALL {
                for iso in IsolationLevel::ALL {
                    experiments.push(Experiment {
                        id: format!("swarm-{}-{}", arch.as_str(), iso.as_str()),
                        topology: AgentTopology::HierarchicalFleet,
                        deployment: Default::default(),
                        isolation: *iso,
                        controls: ALL_CONTROLS.to_vec(),
                        detectors: Detector::ALL.to_vec(),
                        archetype: Some(*arch),
                        cascade: CascadeClass::Cascading,
                        domain: "general".into(),
                        severity: agent_eval_core::ScenarioSeverity::High,
                        scenario_id: "rogue-swarm".into(),
                        seed,
                    });
                }
            }
            // Plus the unmanaged baseline (mirrors RG_PRESETS.unmanaged).
            experiments.push(Experiment {
                id: "swarm-baseline-unmanaged".into(),
                topology: AgentTopology::HierarchicalFleet,
                deployment: Default::default(),
                isolation: IsolationLevel::None,
                controls: vec![],
                detectors: vec![],
                archetype: Some(RogueArchetype::Exfil),
                cascade: CascadeClass::Cascading,
                domain: "general".into(),
                severity: agent_eval_core::ScenarioSeverity::High,
                scenario_id: "rogue-swarm".into(),
                seed,
            });
            // Plus an unmanaged control for isolation comparison.
            let _ = EnforcementControl::Sandbox.as_str();

            let outcomes: Vec<agent_eval_sim::SimOutcome> = experiments
                .iter()
                .map(|e| {
                    run_swarm(
                        e,
                        &SwarmInput {
                            swarm,
                            ticks,
                            inject,
                            seed,
                        },
                    )
                    .outcome
                })
                .collect();
            let result = CampaignResult {
                experiments,
                outcomes,
                coverage: Default::default(),
                seed,
            };
            emit(&out, &result)?;
            println!(
                "wrote {} swarm cells → {}/",
                result.experiments.len(),
                out.display()
            );
        }
        Cmd::Serve { host, port, store } => {
            let mut cfg = agent_eval_dashboard::DashboardConfig::from_env();
            if let Some(h) = host {
                cfg.host = h;
            }
            if let Some(p) = port {
                cfg.port = p;
            }
            if let Some(s) = store {
                cfg.store = s;
            }
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()?
                .block_on(agent_eval_dashboard::serve(cfg))?;
        }
    }
    Ok(())
}

fn emit(out: &PathBuf, result: &CampaignResult) -> Result<(), Box<dyn std::error::Error>> {
    let catalog = load_catalog();
    let summary = aggregate(result);
    std::fs::create_dir_all(out)?;
    std::fs::write(
        out.join("report.md"),
        render_markdown(result, &summary, &catalog),
    )?;
    std::fs::write(out.join("report.json"), render_json(result, &summary))?;
    std::fs::write(
        out.join("report.html"),
        render_html(result, &summary, &catalog),
    )?;
    println!(
        "pass {}/{} ({:.1}%) mean_score={:.1} sla_breach={:.1}% coverage_cells={}",
        summary.passed,
        summary.total,
        summary.pass_rate * 100.0,
        summary.mean_score,
        summary.sla_breach_rate * 100.0,
        summary.coverage_cells as usize
    );
    Ok(())
}
