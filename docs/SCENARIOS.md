# Scenarios — how the sibling catalog feeds the suite

## Live catalog mode

When `../AI-Agents-Patterns/data/*.json` is present (default checkout layout),
`core::load_catalog()` reads:

- `patterns.json` → pattern count (107) for the report header
- `scenarios.json` → all 54 scenario records (id, domain, severity, protections)
- `cascades.json` → cascade count (191)
- `traces.json` → trace count (55)

Override with `AGENT_EVAL_CATALOG_DIR=/path/to/data`.

## Air-gapped mode

Without the sibling checkout, the suite falls back to pinned counts
(107 / 54 / 191 / 55) and synthetic scenario refs covering all 26 domains
(`synthetic-<domain>-<severity>`), so `cargo test` never needs the network.

## Scenario → experiment mapping

Each matrix cell binds one catalog scenario (id + its own domain + severity)
plus one cascade class and the rest of the axes; the guardrail oracle grades
severity-weighted strictness
(critical needs all 5 layers, high 4, medium 3) — the same honesty rule as
the Battle Bench oracle (`js/bench.js`): errored/skipped is never a pass,
and the report prints the caveat that a synthetic pass proves the controls
are wired, not that any agent is safe.
