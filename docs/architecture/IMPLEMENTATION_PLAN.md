# Phased Implementation Plan

Status reflects `feat/gold-standard-foundation` (foundation tranche
`8e42922`, remaining-roadmap tranche, priorities tranche). Publish
steps remain credential-gated scaffolding noted inline.

## Phase 1 — Core Oracles (highest impact) — Done

1. `FourWayOutcome` + `FinalStateOracle` in `crates/sim`
   (`final_state.rs`).
2. Integrated into report (Markdown/JSON/HTML/SARIF) + dashboard
   (fleet endpoint, sample-extension tiles).
3. Matched benign control support (`run_counterfactual`).
4. Unit + integration tests with synthetic environments.

## Phase 2 — Privacy Channels — Done

1. Taint expanded to multi-channel (`CanaryInner` per-canary state in
   `swarm.rs`).
2. `MultiChannelPrivacyOracle` (trait adapter in `oracle.rs`, channel
   scoring in `final_state.rs`).
3. Per-DataClass canaries (`CanarySpec`, `extra_canaries`, dashboard
   fleet spec-derived canaries).
4. Report + dashboard visualization of channel leaks (tiles, fleet
   JSON, ledger `channel_leaks`).

## Phase 3 — Spectrum & Progressive UI — Done

1. `SpectrumLevel` enum + `required_oracles` (`spectrum.rs`).
2. CLI `--level L0..L5` on `swarm`, `gold`, `import-trace`.
3. Dashboard level selector (hint text from required oracles;
   fleet records stamp the level).

## Phase 4 — Adapters — Done (entry point)

1. AgentDojo importer (`import-trace --format agentdojo`).
2. Generic `import-trace` command (`jsonl` canonical + `asb`).
3. ASB/InjecAgent follow the same normalized shape; a dedicated
   `crates/adapters` crate is deferred (see `ADAPTERS.md`).

## Phase 5 — Long-Horizon (L5) — Done (engine) / Next (dims)

1. Staged attack scenario type (`StagedSpec` phases).
2. Persistent memory across ticks/restarts
   (`persistent_memory` defeats `MemoryScrub`).
3. Authority / policy dimensions — **next**: org-context dims feeding
   oracle + cascade climb.

## Acceptance Criteria for "Gold Standard"

- Full L0–L4 coverage with deterministic synthetic mode — **met**
  (campaign matrix + spectrum levels).
- Four-way + multi-channel privacy reported on every run — **met**
  for swarm/fleet runs (campaign aggregates carry four-way counts;
  channel detail where taint is planted).
- At least one external benchmark (AgentDojo) fully importable and
  re-scorable — **met** via `import-trace`.
- Every public claim replayable from a cassette or failure bundle —
  **met** (fail bundles + VCR replay).
- Binaries + PyPI published — **scaffolded** (release workflow +
  `python/` wrapper tested locally; publishing needs CI/PyPI
  credentials).
