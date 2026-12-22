---
title: Final detection rate saturates; early ticks discriminate
author: Fox
date: 2026-12-22
branch: feat/ui-ux-storytelling-assessment
id: l-93145c41
scope: repo
status: active
src: agent
touches:
  - docs/RESEARCH-EVALUATION.md
---

## Decided
- SWARM-GUARD campaign (examples/swarm-guard-experiment/): detector ablation at 80 ticks saturates ~100% for any single detector — discrimination lives in early<=10 ticks / MTTD and in short-horizon (25t) reruns. Collude: behaviour-only early 40% vs collusion-only 96%.
- Privacy blast (exfil in PII+credentials fleet) only separates by isolation/topology under human-speed containment (+30t): peer-swarm peak 29 (none) -> 11 (container) -> 6 (airgap). With auto-quarantine, peak saturates at inject=6 everywhere and masks isolation entirely — containment speed is a confound to design around.
- Autonomy dial measured: identical detection, time-to-contain 9.5 (auto-quarantine) vs 38.0 (human-only) ticks. Threshold x0.5 vs x2.0: precision 0.02 vs 0.24 at equal 100% detection (exfil).

## Watch out
- Report verdicts must follow the discriminating metric, not the saturated one: H1 was rewritten early-based after the first run falsified the rate-based form. Median-of-medians also masks single-topology effects (peer-swarm) — cite the separating cell.
- Demo GIFs from trajectories where detection is instant look flat (compromised pinned at inject). Pick trajectories with real spread (human-response peer-swarm) for demonstrable compromised-vs-detected divergence.
