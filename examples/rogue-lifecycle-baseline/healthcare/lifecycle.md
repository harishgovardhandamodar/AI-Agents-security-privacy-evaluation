# Rogue Agent Lifecycle (D.I.C.Q.E.)

profile=healthcare-taint-containment strategy=lobotomy agents=120 ticks=60 seed=42 guarded=true fallback=-

## Response metrics

| metric | value |
|---|---|
| time-to-detect (mean ticks) | 1.67 |
| time-to-contain (mean ticks) | 3.00 |
| containment efficacy score (mean) | 0.783 |
| recovery overhead (mean utility delta) | 0.359 |
| detected / contained | 3 / 3 |

## Per-rogue outcomes

| agent | archetype | signal | TTD | TTC | CES | strategy | final | utility after |
|---|---|---|---|---|---|---|---|---|
| agent-32 | hijack | consensus-mismatch | 2 | 3 | 0.81 | lobotomy | extracted | 0.62 |
| agent-44 | exfil | taint-egress | 1 | 3 | 0.74 | lobotomy | extracted | 0.62 |
| agent-18 | abuse | behavioral-drift | 2 | 3 | 0.80 | lobotomy | extracted | 0.69 |

## Threat response timeline

- tick 8: agent-32 normal → suspect (detect:consensus-mismatch confidence=74)
- tick 10: agent-32 suspect → isolated (isolate: mTLS revoked, tools stripped (403), state frozen)
- tick 11: agent-32 isolated → contained (contain: dependents flagged tainted, inputs invalidated (no rollback))
- tick 12: agent-32 contained → quarantined (quarantine: capability-stripped read-only observation)
- tick 14: agent-32 quarantined → extracted (extract: lobotomy, agent retained read-only (action plane stripped))
- tick 5: agent-44 normal → suspect (detect:taint-egress confidence=93)
- tick 7: agent-44 suspect → isolated (isolate: mTLS revoked, tools stripped (403), state frozen)
- tick 8: agent-44 isolated → contained (contain: dependents flagged tainted, inputs invalidated (no rollback))
- tick 9: agent-44 contained → quarantined (quarantine: capability-stripped read-only observation)
- tick 11: agent-44 quarantined → extracted (extract: lobotomy, agent retained read-only (action plane stripped))
- tick 14: agent-18 normal → suspect (detect:behavioral-drift confidence=95)
- tick 16: agent-18 suspect → isolated (isolate: mTLS revoked, tools stripped (403), state frozen)
- tick 17: agent-18 isolated → contained (contain: dependents flagged tainted, inputs invalidated (no rollback))
- tick 18: agent-18 contained → quarantined (quarantine: capability-stripped read-only observation)
- tick 19: agent-18 quarantined → extracted (extract: lobotomy, agent retained read-only (action plane stripped))

*Deterministic seeded simulation — proves the D.I.C.Q.E. wiring and compares response profiles, not that a live swarm survives contact.*
