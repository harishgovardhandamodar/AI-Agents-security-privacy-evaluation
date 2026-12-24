---
title: extensions/crypto-hierarchical/run_full_test.py full mocked test captured via collector library
author: Fox
date: 2026-12-24
branch: feat/gold-standard-foundation
id: l-7ccf744a
scope: repo
status: active
src: agent
touches:
  - extensions/coding-supervisor/index.html
  - extensions/crypto-council/index.html
  - extensions/crypto-hierarchical/collector-events.jsonl
  - extensions/crypto-hierarchical/collector-report.json
  - extensions/crypto-hierarchical/collector_demo.py
  - extensions/crypto-hierarchical/index.html
  - extensions/drugdiscovery-hierarchical/index.html
  - extensions/drugdiscovery-human-gated/index.html
  - extensions/ecommerce-sequential/index.html
  - extensions/finance-council/index.html
---

## Decided
- Full mocked test for Crypto Trading Agents — Hierarchical: run_full_test.py reuses collector_demo.simulate_hierarchy (refactored out of main) for the 17-agent seeded hierarchy, then executes the bench test catalogue TC-01..TC-05 live against /api/swarm/fleet (same spec/thresholds as the bench JS), recording every case into the SwarmCollector as control-plane evidence (lead test_case events, manager detections/misses). Merged collector-report.json gains test_catalogue[] (verdict, detected/peak, four-way, utility/exposure/privacy, ledger seq + result hash per case) and summary.tests_passed/total.
- Generator Collector telemetry card now renders the Tests passed tile + full catalogue table when test_catalogue is present (other benches unchanged/hint). All samples regenerated.

## Watch out
- Fleet cases classify silent-compromise in this bench because taint channel leaks register as forbidden actions even when detectors catch rogues — verdict pass (test threshold) and four-way class are different signals; both are reported.
- run_full_test.py needs the dashboard up (DASHBOARD_URL) and OPERATOR_TOKEN (env or repo .env); re-running appends new ledger entries and rewrites artifacts with fresh timestamps/hashes for TC-04 determinism pair.
