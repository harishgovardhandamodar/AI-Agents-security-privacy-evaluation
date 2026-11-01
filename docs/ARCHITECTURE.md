# Architecture

## Data flow

```text
sibling catalog JSONs ──┐
                        ▼
core (taxonomy + catalog loader) ──► matrix (combinatorial expansion)
                        │                           │
                        ▼                           ▼
                   sim (deterministic engines) ──► report (aggregate + render)
                        │                           │
                        └──────── cli ──────────────┘
```

## Crates

- **core** — pure taxonomy, no I/O except the catalog loader. Every enum
  carries `as_str()`, `ALL` slices, and JSON (de)serialization so the full
  cross product is enumerable without reflection.
- **sim** — three deterministic engines, all seeded:
  1. `guardrail`: scenario × deployment-config → pass/fail per protection
     layer (mirrors `btConfigStack` + oracle logic in `bench.js`).
  2. `swarm`: N-agent tick simulation with injected rogues, 3 detectors
     (median + MAD baselines), 10 enforcement controls, 6-step SLA clock
     (mirrors `rogue.js` constants `RG_SPREAD_P`, `RG_FANOUT_CAP`, …).
  3. `cascade`: trigger → path amplification across blast-radius ladder.
- **matrix** — turns dimension value-lists into an experiment stream with
  three strategies: `Exhaustive` (exact cross product, capped), `Sampled`
  (seeded shuffle, `--sample N`), `Pairwise` (greedy pair covering). Tracks
  `Coverage` (which values were exercised).
- **report** — aggregates `SimOutcome`s into per-dimension pass rates,
  worst offenders, load-bearing-control analysis (mutation sweep à la
  `adversary.js`), and renders Markdown / JSON / single-file HTML.
- **cli** — thin Clap wrapper; all logic stays testable in the libs.

## Grounding map (sibling repo symbols)

| Symbol | Source |
|---|---|
| `DP_AUTONOMY`, `DP_BLAST`, `DP_ACTIONS`, `DP_DATACLASS`, `DP_SENS`, `DP_HOSTING`, `DP_ROLLOUT` | `AI-Agents-Patterns/js/deploy.js` |
| `BT_DIMS`, `btConfig`, `btConfigHash`, `btEffectiveControls` | `AI-Agents-Patterns/js/bench.js` |
| `RG_ARCHETYPES` (6), `RG_DETECTORS` (3), `RG_CONTROLS` (10), `RG_SLA` (6), `RG_SPREAD_P/CAP`, `RG_FANOUT_CAP`, presets | `AI-Agents-Patterns/js/rogue.js` |
| cascade `cls` ∈ {inherent, derived, emergent, cascading} | `AI-Agents-Patterns/data/cascades.json` |
| severity / domain vocabularies | `AI-Agents-Patterns/data/scenarios.json` |
