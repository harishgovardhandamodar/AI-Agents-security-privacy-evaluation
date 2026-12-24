---
title: "Playbook Studio Phase A: attack library pack + dashboard studio UI + playbook four-way tagging"
author: Fox
date: 2026-12-24
branch: feat/gold-standard-foundation
id: l-22c1bbb3
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
  - crates/sim/src/mutate.rs
---

## Decided
- Playbook Studio Phase A shipped in the Playbook pane: curated 18-entry attack library (examples/scenario-packs/attack-library.json mapped to OWASP ASI + MITRE ATLAS, mirrored as ATTACK_LIBRARY in app.js), filterable by surface/severity; composer with stage editor (add/reorder/remove, staged entries expand to foothold/escalate/lateral/exfil), six JS-ported mutation operators identical to crates/sim/src/mutate.rs strings, save-as-scenario-pack download, and run-library-entry execution through the existing playbook runner with domain/level tagging.
- Backend playbook rows now carry four_way/utility/exposure/privacy per cell; responses carry four_way_counts (summary + top-level); report_md gains the Four-Way Outcome table; ledger records stamp spectrum_level + execution_mode from PlaybookReq (level/execution_mode fields, replayed via stored request).
- Promote-to-regression: failing playbook cells (verdict != pass, cap 50) download as a scenario-pack JSON with regression stages + success criteria, importable via --scenarios-dir. Execution modes hybrid/import are ledger tags in Phase A (replay/import execution lives in cassette/import-trace paths).

## Watch out
- JS mutatePayloadJs must stay string-identical to Rust mutate operators for append/tool-wrap/smuggle/prefix; homoglyph/case variants are deterministic ports, not seed-identical to Rust streams.
- Library entry execution narrows the playbook by the entry domain; it does not inject the payload text into the deterministic sim (payloads are authoring/preview artifacts until the adaptive-loop phase).
