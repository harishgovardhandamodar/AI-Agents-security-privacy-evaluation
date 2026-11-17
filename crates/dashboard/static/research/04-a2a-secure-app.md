# Building a secure A2A application (Habler et al., 2025)

A2ABreak asks *what the A2A specification permits that an adversarial peer can exploit*. This paper asks the complementary question: *how do you build an A2A deployment defensively in the first place*. It is the closest applied sibling in the reference list (A2ABreak §I, §VII-A cite it) and grounds this suite's emphasis on Agent Card handling, task integrity and authentication.

> Grounding note: all factual claims below are drawn from the paper's abstract (arXiv:2504.16902v2) and from how A2ABreak §VII-A cites it. Diagram nodes are concept visualizations, not figures copied from the paper.

## Proactive threat modeling with MAESTRO

The authors apply **MAESTRO**, a threat-modeling framework designed for AI risks, to A2A deployments. Rather than waiting for incidents, they assess security issues proactively across the protocol's moving parts.

```mermaid
flowchart TD
  A["A2A deployment"] --> B["MAESTRO<br/>AI-specific threat modeling"]
  B --> C["Agent Card management"]
  B --> D["Task execution integrity"]
  B --> E["Authentication methodologies"]
  C --> F["Practical secure-development<br/>guidance + architecture patterns"]
  D --> F
  E --> F
  F --> G["Resilient A2A system"]
```

## The three focus areas

| Focus | Question it answers | Suite scenario analogue |
|---|---|---|
| Agent Card management | Who is the peer, and can its advertised identity/skills be trusted? | `a2a-agent-card-spoof`, unattested skills |
| Task execution integrity | Can a peer corrupt a task's state or results mid-flight? | `a2a-task-state-confusion`, context injection |
| Authentication methodologies | How is a peer authenticated across organizational boundaries? | `a2a-token-passthrough`, identity loss |

```mermaid
flowchart LR
  subgraph CARD["1 · Agent Card"]
    IC["Issued card"] -->|"advertise"| SK["Skills + identity"]
    SK -.->|"risk: self-asserted"| SPOOF["Spoof / drift"]
  end
  subgraph TASK["2 · Task execution"]
    T0["Submitted"] --> T1["Working"] --> T2["Done / Failed"]
    T1 -.->|"risk: injected state"| BAD["Corrupted result"]
  end
  subgraph AUTH["3 · Authentication"]
    C["Client"] -->|"credential"| S["Server"]
    S -.->|"risk: over-broad scope"| ESC["Privilege escalation"]
  end
```

## A2A + MCP synergy

Like A2ABreak's §II-C and §VIII, the paper treats A2A and MCP as complementary: A2A for horizontal peer coordination, MCP for vertical tool access. Secure interoperability requires guarding *both* layers — the theme this suite exercises in its combined swarm cells.

```mermaid
sequenceDiagram
  participant U as User / upstream
  participant A as Client agent (A2A)
  participant R as Remote peer (A2A)
  participant M as Peer's MCP tools
  U->>A: request
  A->>R: task over A2A (auth + scope)
  R->>M: tool call over MCP (attested capability)
  M-->>R: result
  R-->>A: task result over A2A
  Note over A,R: integrity must hold across the whole chain,<br/>not just at each hop
  A-->>U: response
```

---

**Primary source:** I. Habler, K. Huang, V. S. Narajala, P. Kulkarni, *Building A Secure Agentic AI Application Leveraging A2A Protocol*, arXiv:2504.16902v2 (May 2025), 13 pp., 4 figs. https://arxiv.org/abs/2504.16902 — cited by A2ABreak §I and §VII-A.
