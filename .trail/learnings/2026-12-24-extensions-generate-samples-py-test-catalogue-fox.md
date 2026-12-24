---
title: extensions/generate_samples.py test catalogue + private-bench section structure
author: Fox
date: 2026-12-24
branch: feat/testbench-extension
id: l-e9d72d1b
scope: repo
status: active
src: agent
touches:
  - docs/DASHBOARD.md
  - extensions/README.md
  - extensions/coding-supervisor/extension.json
  - extensions/coding-supervisor/index.html
  - extensions/crypto-council/extension.json
  - extensions/crypto-council/index.html
  - extensions/crypto-hierarchical/extension.json
  - extensions/crypto-hierarchical/index.html
  - extensions/drugdiscovery-hierarchical/extension.json
  - extensions/drugdiscovery-hierarchical/index.html
---

## Decided
- Each sample bench now mirrors the private Crypto Test Bench sections generically: header "Test Bench — <domain>" with fictionalized-names eyebrow, Design (topology diagram + component/role/plane table), Simulation vs live mode, Evaluation mapping (suite surface -> bench -> evidence), Test catalogue, Evaluation report. Roles/mappings are derived from each sample config in index_html(), never copied from the private repo.
- Test catalogue TC-01..TC-05 are executable deterministic cases (seed 42, swarm 60, inject 6) with thresholds probed from the fleet engine: 100% coverage detects 6/6, 0% detects 0/6, repeats reproduce the result hash. TC-03 asserts detection baseline only (<=1 detected, peak>=6) because peak spread is topology-dependent — sequential-pipeline peaks at exactly the 6 injected.

## Watch out
- Test-case thresholds are engine behavior, not guarantees: if fleet detection hazards change, TC-01/TC-02 may need re-probing (rerun the coverage x archetype probe before relaxing).
- Manual rogue run and test catalogue share runFleet()/fleetSpec() in the generated JS; keep them shared so spec changes apply to both.
