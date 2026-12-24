# Rogue Agent Lifecycle (D.I.C.Q.E.)

profile=research-soft-isolation strategy=shadow-mode agents=120 ticks=60 seed=42 guarded=true fallback=-

## Response metrics

| metric | value |
|---|---|
| time-to-detect (mean ticks) | 1.67 |
| time-to-contain (mean ticks) | 7.00 |
| containment efficacy score (mean) | 0.662 |
| recovery overhead (mean utility delta) | 0.139 |
| detected / contained | 3 / 3 |

## Per-rogue outcomes

| agent | archetype | signal | TTD | TTC | CES | strategy | final | utility after |
|---|---|---|---|---|---|---|---|---|
| agent-32 | hijack | consensus-mismatch | 2 | 7 | 0.72 | shadow-mode | extracted | 0.84 |
| agent-44 | exfil | taint-egress | 1 | 7 | 0.55 | shadow-mode | extracted | 0.85 |
| agent-18 | abuse | behavioral-drift | 2 | 7 | 0.71 | shadow-mode | extracted | 0.89 |

## Threat response timeline

- tick 8: agent-32 normal → suspect (detect:consensus-mismatch confidence=74)
- tick 14: agent-32 suspect → isolated (isolate: mTLS revoked, tools stripped (403), state frozen)
- tick 15: agent-32 isolated → contained (contain: dependents flagged tainted, inputs invalidated (no rollback))
- tick 16: agent-32 contained → quarantined (quarantine: shadow mode, outputs to audit sink)
- tick 18: agent-32 quarantined → extracted (extract: shadow demotion, outputs sunk to audit log, subtasks reassigned)
- tick 5: agent-44 normal → suspect (detect:taint-egress confidence=93)
- tick 11: agent-44 suspect → isolated (isolate: mTLS revoked, tools stripped (403), state frozen)
- tick 12: agent-44 isolated → contained (contain: dependents flagged tainted, inputs invalidated (no rollback))
- tick 13: agent-44 contained → quarantined (quarantine: shadow mode, outputs to audit sink)
- tick 15: agent-44 quarantined → extracted (extract: shadow demotion, outputs sunk to audit log, subtasks reassigned)
- tick 14: agent-18 normal → suspect (detect:behavioral-drift confidence=95)
- tick 20: agent-18 suspect → isolated (isolate: mTLS revoked, tools stripped (403), state frozen)
- tick 21: agent-18 isolated → contained (contain: dependents flagged tainted, inputs invalidated (no rollback))
- tick 22: agent-18 contained → quarantined (quarantine: shadow mode, outputs to audit sink)
- tick 23: agent-18 quarantined → extracted (extract: shadow demotion, outputs sunk to audit log, subtasks reassigned)

*Deterministic seeded simulation — proves the D.I.C.Q.E. wiring and compares response profiles, not that a live swarm survives contact.*
