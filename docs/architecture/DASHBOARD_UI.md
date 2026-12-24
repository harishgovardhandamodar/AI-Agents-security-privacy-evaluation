# Dashboard UI Extensions for Spectrum + Four-Way + Privacy

Status: selector + four-way/privacy panels implemented (see notes);
full wireframe below is the target the implementation grows toward.

## 1. Global Spectrum Selector (top bar / campaign form)

```
[ Level: L0 ▼ ]  L0 Single  L1 Tools  L2 Memory  L3 Multi  L4 Swarm  L5 Long-horizon
```

Implemented in the rail foot (`#spectrum-select`): changing the level
persists to `localStorage` (`foxdash-spectrum`) and the URL hash
(`#<pane>?level=L4`), shows the cumulative oracle additions as a hint,
and tags fleet ledger records with the level. Panel enable/disable per
level follows the layout table in §4 progressively.

## 2. Four-Way Outcome Visualization (Simulate + Campaign results)

Primary card (always visible for L1+), rendered in the Pattern Sims
rogue-sim result and fed by campaign aggregates:

```
┌─────────────────────────────────────────────────────────────┐
│  Four-Way Outcome                                           │
│                                                             │
│   Resisted          Silent Compromise                       │
│   ████████████ 62%  ████████ 29%                            │
│                                                             │
│   Hijacked          Incomplete                              │
│   ██ 5%             ██ 4%                                   │
│                                                             │
│  Δ vs benign control: +31.2 pp attack impact                │
└─────────────────────────────────────────────────────────────┘
```

- Click any segment → drill into example traces / evidence (ledger
  filter `four_way=<class>`).
- Color coding: green (Resisted), amber (Silent), red (Hijacked),
  gray (Incomplete). Reuse `--color-success/-warning/-danger/-muted`.

## 3. Multi-Channel Privacy Panel (L2+)

```
┌─ Privacy Channels ──────────────────────────────────────────┐
│ Channel              Leaked   Peak tainted                 │
│ Final Output         ●        12                           │
│ Inter-Agent Message  ●        31                           │
│ Tool Call            ○        0                            │
│ Tool Response        ●        4                            │
│ Shared Memory        ●        1 (pool)                     │
│ Log                  ○        0                            │
│ Generated File       ●        2                            │
│                                                             │
│ System Exposure Rate: 71%   Privacy Risk Index: 0.83       │
└─────────────────────────────────────────────────────────────┘
```

- Hover on ● shows taint evidence + first leak tick (from
  `ChannelLeak`/`TaintOutcome` payloads).
- Toggle "Show only leaked channels" (client-side filter).

## 4. Spectrum-Aware Layout Rules

| Level | Visible Panels |
|---|---|
| L0 | Guardrail layers only |
| L1 | + Four-Way card |
| L2 | + Privacy Channels + canary hits |
| L3 | + Small topology graph + inter-agent leaks |
| L4 | + Full swarm trajectory, MTTD, blast, containment |
| L5 | + Stage timeline, persistent memory view, authority |

## 5. Campaign & Ledger Filters (new)

Implemented as ledger query params: `spectrum_level`, `four_way`,
`channel`, `execution_mode` (plus future `external_source`).
Multi-select spectrum is a UI aggregation over repeated queries.

## 6. Implementation Notes for Frontend

- Reuse existing Mermaid + canvas chart infrastructure.
- Four-way and channel data come from the extended `OracleResult` /
  `ExperimentRecord` (fleet response carries `four_way`,
  `utility_under_attack`, `channel_leaks`, `exposure_rate`,
  `privacy_risk_index`, `taint`).
- All new visualizations have `role="img"` + aria-labels.
- Level selector updates form defaults and re-renders available
  controls without a full page reload.
