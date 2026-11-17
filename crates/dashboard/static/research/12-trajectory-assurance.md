# Securing agentic AI: trajectory assurance (Lotfi et al., 2026)

By the same first author as A2ABreak, this vision paper states the principle A2ABreak's entire method operationalizes: safety is determined by whether the *overall behavior trajectory* satisfies system invariants, not by any single action. A2ABreak §VII-A cites it.

> Grounding note: content is drawn from the paper's abstract (arXiv:2608.01558, ACM AI Leadership Summit 2026 Visionary Track). Diagrams visualize its layered model.

## Per-action checks are not enough

A sequence of individually permissible actions can collectively violate a system-level constraint — the paper calls this **behavioral containment**.

```mermaid
flowchart LR
  A1["Action 1 ✓"] --> A2["Action 2 ✓"] --> A3["Action 3 ✓"]
  A2 -.->|"composition"| BAD["Together they violate<br/>a system-level invariant"]
  BAD --> NEED["Need: trajectory assurance<br/>over whole behavior"]
```

## The layers of the agentic stack

The paper maps attack surfaces from the single agent out to the ecosystem, and argues security must become a verifiable property at each layer.

```mermaid
flowchart TD
  L1["Single agent<br/>prompts · memory · retrieved knowledge · tools"] --> L2["Multi-agent<br/>delegation, identity, trust,<br/>capability control, transparency"]
  L2 --> L3["Model routing +<br/>execution control plane<br/>manipulation / unverified provenance"]
  L3 --> L4["Behavioral containment<br/>(trajectory-level invariants)"]
  L4 --> L5["Supply chain, provenance,<br/>accountability, observability"]
  L5 --> PRIN["Security = verifiable property of<br/>architectures, protocols, runtimes"]
```

## Where A2ABreak fits

A2ABreak is a concrete instance of the middle layers: it verifies a *protocol's* state machine (not just individual messages) against security properties, and formally proves representative findings. This suite's design mirrors that: worst-case merges evaluate whole composed trajectories, and controls are checked for presence rather than assumed.

```mermaid
flowchart LR
  SPEC["A2A protocol FSM<br/>(37 states / 76 transitions)"] --> PROP["Check security properties<br/>over attack traces"]
  PROP --> FORMAL["Alloy / TLA+<br/>representative findings"]
  PROP --> VERIFY["Suite: worst-case composed<br/>trajectories fail closed"]
```

---

**Primary source:** A. Lotfi, S. K. Shanto, I. Karim, E. Bertino, *Securing Agentic AI: From Per-Action Checks to Trajectory Assurance*, arXiv:2608.01558 (Aug 2026), accepted to ACM AI Leadership Summit 2026 (Visionary Track). https://arxiv.org/abs/2608.01558 — cited by A2ABreak §VII-A.
