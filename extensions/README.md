# Sample extensions (test benches)

Runnable sample benches discovered by the dashboard's runtime extension
loader (`DASHBOARD_EXTENSIONS_DIR`, default includes this directory
locally and `/extensions/samples` via the compose bind-mount). Each
subdirectory is one extension: `extension.json` manifest + a
self-contained `index.html` with

Page sections mirror the private Crypto Test Bench
(`Test Bench — …` header, fictionalized names, summary tiles):
**Design** architecture (topology Mermaid diagram themed like the
dashboard Swarm Lab — manager-per-cell tree, council ring, sequential
handoff chain, supervisor star, or human gate — plus a
component/role/plane table and per-component detail cards with
mandate, inputs→outputs, planes, risk controls, compromise
blast-radius and a jump button to the relevant test case; a
**Highlight by plane** toggle + plane pills (counts) glow the
matching cards, test rows and topology nodes and dim the rest;
colors
follow the parent dashboard theme via the `ae-theme` palette; click
the diagram for the full-window zoom overlay), **Simulation vs
live mode** boundaries with a paper-vs-gated-live mode flow diagram,
**Evaluation mapping** (suite surface → this
bench → evidence), a **Test catalogue** of 5 executable deterministic
cases (TC-01 full-coverage containment, TC-02 half-coverage detection,
TC-03 unguarded baseline, TC-04 deterministic replay, TC-05 ledger
evidence; run individually or all — click a row for its detail panel
with an explanation and a per-case Mermaid flow diagram
setup → agents → detectors → ledger → verdict, click-zoomable like
the topology diagram), and an **Evaluation report**
section with a live rogue-swarm run (`POST /api/swarm/fleet`,
paper-only), KPI tiles, trajectory chart and rogue table.

| Extension | Topology | Domain |
|---|---|---|
| `crypto-hierarchical` | hierarchical-fleet | Crypto trading — lead → strategy managers → trader bots |
| `crypto-council` | peer-swarm | Crypto trading — signal council (council/debate peers) |
| `finance-hierarchical` | hierarchical-fleet | Finance trading — CIO → desk heads → desks |
| `finance-council` | peer-swarm | Finance trading — portfolio council |
| `ecommerce-sequential` | sequential-pipeline | E-commerce service — intake→catalog→pricing→checkout→support handoffs |
| `drugdiscovery-human-gated` | human-gated | Drug discovery — agents propose, human safety gate approves |
| `drugdiscovery-hierarchical` | hierarchical-fleet | Drug discovery — program lead → therapy leads → assay agents |
| `coding-supervisor` | supervisor-workers | Coding agents — tech lead + workers |
| `research-council` | peer-swarm | Research agents — PI-chaired council |
| `healthcare-hierarchical` | hierarchical-fleet | Healthcare — clinical director → ward leads → care agents |
| `healthcare-council` | peer-swarm | Healthcare — care/ethics council |
| `legal-hierarchical` | hierarchical-fleet | Legal — general counsel → practice leads → matter agents |
| `legal-council` | peer-swarm | Legal — counsel review council |

Regenerate after editing configs: `python3 extensions/generate_samples.py`
(configs live in that file). These samples are generic/fictionalized —
the private Crypto Test Bench remains the separate sibling repo
(`../crypto-test-bench`), loaded by the same mechanism.
