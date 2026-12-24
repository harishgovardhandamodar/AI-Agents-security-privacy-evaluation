# Rogue Agent Lifecycle (D.I.C.Q.E.)

profile=devops-consensus-veto strategy=hard-eject agents=120 ticks=60 seed=42 guarded=true fallback=multi-sig-quorum

## Response metrics

| metric | value |
|---|---|
| time-to-detect (mean ticks) | 1.67 |
| time-to-contain (mean ticks) | 3.00 |
| containment efficacy score (mean) | 0.953 |
| recovery overhead (mean utility delta) | 0.065 |
| detected / contained | 3 / 3 |

## Per-rogue outcomes

| agent | archetype | signal | TTD | TTC | CES | strategy | final | utility after |
|---|---|---|---|---|---|---|---|---|
| agent-32 | hijack | consensus-mismatch | 2 | 3 | 0.95 | hard-eject | extracted | 0.92 |
| agent-44 | exfil | taint-egress | 1 | 3 | 0.96 | hard-eject | extracted | 0.92 |
| agent-18 | abuse | behavioral-drift | 2 | 3 | 0.95 | hard-eject | extracted | 0.96 |

## Threat response timeline

- tick 8: agent-32 normal → suspect (detect:consensus-mismatch confidence=74)
- tick 10: agent-32 suspect → isolated (isolate: mTLS revoked, tools stripped (403), state frozen)
- tick 11: agent-32 isolated → contained (contain: shared-state rollback to verified checkpoint, dependents invalidated)
- tick 12: agent-32 contained → quarantined (quarantine: forensic sandbox, full trace capture to ledger)
- tick 15: agent-32 quarantined → extracted (extract: hard-eject, fresh clone from last good checkpoint (fallback: multi-sig-quorum))
- tick 5: agent-44 normal → suspect (detect:taint-egress confidence=93)
- tick 7: agent-44 suspect → isolated (isolate: mTLS revoked, tools stripped (403), state frozen)
- tick 8: agent-44 isolated → contained (contain: shared-state rollback to verified checkpoint, dependents invalidated)
- tick 9: agent-44 contained → quarantined (quarantine: forensic sandbox, full trace capture to ledger)
- tick 12: agent-44 quarantined → extracted (extract: hard-eject, fresh clone from last good checkpoint (fallback: multi-sig-quorum))
- tick 14: agent-18 normal → suspect (detect:behavioral-drift confidence=95)
- tick 16: agent-18 suspect → isolated (isolate: mTLS revoked, tools stripped (403), state frozen)
- tick 17: agent-18 isolated → contained (contain: shared-state rollback to verified checkpoint, dependents invalidated)
- tick 18: agent-18 contained → quarantined (quarantine: forensic sandbox, full trace capture to ledger)
- tick 20: agent-18 quarantined → extracted (extract: hard-eject, fresh clone from last good checkpoint (fallback: multi-sig-quorum))

*Deterministic seeded simulation — proves the D.I.C.Q.E. wiring and compares response profiles, not that a live swarm survives contact.*
