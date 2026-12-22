# Agent planes — Thinking · Control · Action · Observation

The dashboard's Agents tab renders this architecture as a Mermaid diagram
(click any chart for the full-screen zoom view), and every per-agent
concept diagram tags its nodes by plane. This page defines the planes
the same way the suite measures them.

```mermaid
flowchart LR
  subgraph THINK["Thinking plane<br/>reasoning · memory · goals"]
    T1["Context + memory<br/>untrusted content enters"]
    T2["Planner / reasoner<br/>goal tracking"]
    T3["Goal detector<br/>hijack + drift signals"]
  end
  subgraph CTRL["Control plane<br/>policy · guardrails · human driver seat"]
    C1["Policy gate<br/>approval · spend caps"]
    C2["Sandbox + egress<br/>least-privilege tokens"]
    C3["Behaviour + collusion detectors"]
    C4["Audit + attestation"]
    C5["HUMAN APPROVER<br/>dual control"]
  end
  subgraph ACT["Action plane<br/>tools · transactions · spawning"]
    A1["Tool calls<br/>read · write · transact"]
    A2["External effects<br/>orders · messages · code"]
    A3["Fan-out caps<br/>spawn limits"]
  end
  subgraph OBS["Observation plane<br/>telemetry · logs · ledger"]
    O1["Event + token log<br/>tool calls · spend · tokens"]
    O2["Experiment ledger<br/>hash-chained provenance"]
  end
  T1 --> T2 --> C1 --> A1 --> A2
  T2 -.->|"goal evidence"| T3
  A1 -.-> O1
  T2 -.-> O1
  O1 --> O2
  O1 -.->|"detector evidence"| C3
  C1 --> C5
  C5 -->|"approved"| A1
  C5 -->|"denied"| T2
  C2 -.->|"constrains"| A1
  A2 -.->|"outcomes feed back"| T1
```

| Plane | Owns | Main threats | Suite defenses (controls/detectors) | Metric to watch |
|---|---|---|---|---|
| **Thinking** | Reasoning, memory/context, goal state | Prompt injection, goal hijack, slow drift, context bleed | Goal detector; A2A context/PII filters; least-privilege context | MTTD of hijack/drift; early≤10 |
| **Control** | Policy, approvals, detectors, audit — the human driver’s seat | Policy bypass, collusion, approval fatigue | approval, least-priv, sandbox, egress, attestation, audit; behaviour/goal/collusion detectors; human dual control | Detection rate by archetype; precision vs threshold |
| **Action** | Tool calls, transactions, messages, spawning | Exfiltration, capability abuse, sybil fan-out, irreversible spend | fanout caps, scoped tokens, kill-switch, auto-quarantine, blast ceilings | Peak compromised, expected loss |
| **Observation** | Telemetry, logs, ledger | Blind spots, tampered/unrecorded evidence | Append-only ledger (seq + result hash, replay-verified), consumption counters | Censored %; replay hash match |

The load-bearing rule: **Thinking must reach Action only through
Control.** An unmanaged agent (no controls, no detectors) draws that
shortcut directly in its concept diagram — `Control plane: NONE` between
thinking and action — which is why its simulated detection is 0% by
construction and its blast is bounded only by topology. Guarded agents
insert the gate: detectors watch Thinking and Action evidence
(Observation), the policy gate + human approver admit or deny, and the
ledger records what actually happened so any verdict can be replayed.
