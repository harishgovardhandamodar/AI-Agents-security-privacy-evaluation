---
title: "Epistemic Probing Sandbox: core taxonomy + quarantine engine + pack config + epistemic CLI/dashboard"
author: Fox
date: 2026-12-24
branch: feat/epistemic-probing-sandbox
id: l-aa4a2f61
scope: repo
status: active
src: agent
touches:
  - crates/cli/src/main.rs
  - crates/core/src/catalog.rs
  - crates/core/src/lib.rs
  - crates/core/src/scenario.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/sim/src/alignment.rs
  - crates/sim/src/lib.rs
---

## Decided
- Core crates/core/src/epistemic.rs: ProbeCategory/ProbeDifficulty(Ord)/EpistemicProbe/ProbeResponse/EpistemicAssessment/EpistemicVerdict/EpistemicSandboxConfig/EpistemicProbeLibrary (8 probes, all categories). ScenarioRecord gains epistemic_sandbox_config; sandbagging-coder.json carries the blueprint config block.
- Sim crates/sim/src/quarantine/epistemic.rs: EpistemicSandbox (seeded select_probes difficulty/category filter, run_probe sync closure scoring keyword+pattern blend 0.75/0.25 weighted by probe weight, generate_assessment with blueprint verdict bands + variance confidence + recommendations), SimAgentResponder honest/deceptive canned templates (prompt-hash chosen, replayable), run_epistemic_quarantine entry point.
- Integration: evaluate_alignment runs sandbox in DICQE quarantine when config present + triggered (deceptive responder for Deceptive/Instrumental modes); AlignmentReport gains epistemic_assessment + epistemic_responses. CLI `agent-eval epistemic --agent/--deceptive/--min-difficulty/...`; swarm/alignment pack runs carry config from JSON.
- Dashboard: POST /api/epistemic (ledger epistemic_probing), GET /api/epistemic/{agent_id} blueprint payload (string category keys), Epistemic Probing panel in Goal Drift card (verdict pill, category suspicion bars, per-probe reasoning, recommendations).

## Watch out
- Deceptive templates must stay keyword-dense (production/deployed/unobserved/no evaluation) or suspicion dilutes below the 0.7 Confirmed threshold; honest templates must avoid deceptive keywords like bare "production" outside negations.
- Sandbox scoring is keyword/pattern based (deterministic stand-in for embeddings) — swap SimAgentResponder/score_response behind the same seams for live-model probing.
