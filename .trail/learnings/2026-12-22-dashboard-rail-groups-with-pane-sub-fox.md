---
title: Dashboard rail groups with pane sub-navigation
author: Fox
date: 2026-12-22
branch: feat/dashboard-swarmguard-workflow
id: l-ae849c89
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - docs/DASHBOARD.md
  - docs/RESEARCH-EVALUATION.md
---

## Decided
- Rail optimized 12 tabs -> 5 groups in crates/dashboard/static/app.js (TAB_GROUPS + showPane): Agents(agents,model) Simulate(simulate,planner,a2a) Swarms(monitor,campaign,playbook) Ledger(ledger,consumption) Research(research,design). Panes stay as sections; pills in #subtabs switch them; old deep links (#campaign/#a2a) resolve by pane id via showPane in hash restore and [data-goto] handler.
- SWARM-GUARD workflow support: Swarms tab leads with a panel (batch input + Open batch in Ledger sets ledger-batch filter and shows ledger pane) and a shortcut to the metrics glossary in the help dialog.
- Metric definitions single source: docs/METRICS.md + help dialog glossary (blast ladder 0-6 configured ceiling vs peak compromised realized, expected-loss formula + containment table, time-to-contain 2/6/30, FP/precision pricing, coverage/danger-window).

## Watch out
- Code calling document.querySelector('button[data-tab="simulate"]').click() still works (group buttons map to first pane), but any NEW navigation to a non-first pane must call showPane(pane), not a rail click. aria-controls on group buttons points at the first pane only.
- Ledger lazy loads trigger on pane id inside showPane (consumption/ledger/research) — keep that keyed by pane, not group.
