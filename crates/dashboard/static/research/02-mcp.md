# Why MCP is in this library

A2A does not exist in isolation. The paper's background (§II-B, §II-C) defines A2A by contrast with the **Model Context Protocol (MCP)**, and its future-work section (§VIII) identifies the **A2A↔MCP cross-layer attack surface** as an open problem. This entry records that grounding so the suite's MCP-oriented scenarios (`mcp-tool-poisoning`, `tool-error-instruction`) can be read in context.

> Grounding note: this summary is drawn from A2ABreak §II-B, §II-C and §VII-B, which characterize MCP for the purposes of the A2A analysis. It is a *context* entry, not an independent survey.

## The N×M → N+M integration claim

Without a shared standard, every model/tool pairing needs a bespoke connector and integration complexity grows quadratically. MCP defines a universal capability surface so models and tools integrate through one protocol.

```mermaid
flowchart LR
  subgraph BEFORE["Before — N×M bespoke connectors"]
    M1["Model 1"] --- T1["Tool A"]
    M1 --- T2["Tool B"]
    M2["Model 2"] --- T1
    M2 --- T2
  end
  subgraph AFTER["With MCP — N+M via one surface"]
    MA["Model 1"] --> MCP["MCP server"]
    MB["Model 2"] --> MCP
    MCP --> TA["Tool A"]
    MCP --> TB["Tool B"]
    MCP --> TR["Resource"]
  end
```

## The three primitives

MCP exposes **tools** (executable functions), **resources** (read-only data supplying context) and **prompts** (reusable templates), all discoverable at runtime through a machine-readable handshake over JSON-RPC 2.0.

```mermaid
flowchart TD
  HOST["MCP client / host application"] -->|"initialize + capability handshake"| SRV["MCP server"]
  SRV --> TOOLS["Tools<br/>executable functions the agent may invoke"]
  SRV --> RES["Resources<br/>read-only data that supplies context"]
  SRV --> PROMPTS["Prompts<br/>reusable interaction templates"]
  TOOLS --> TRUST["Host-controlled trust boundary:<br/>servers are subordinate tool providers"]
  RES --> TRUST
  PROMPTS --> TRUST
```

## The trust-model contrast that drives A2A's attack surface

This is the concept the A2A paper actually relies on:

| | MCP | A2A |
|---|---|---|
| Direction | Vertical — agent ↔ its tools | Horizontal — peer ↔ peer |
| Counterparty | Subordinate, host-controlled | Opaque, autonomous, cross-organization |
| Internal state | Visible to the host | Hidden by design (opaque execution) |
| Trust anchor | Host configuration | Self-asserted AgentCard; signing optional |
| Representative attacks | Tool poisoning, cross-server exfiltration (§VII-A) | Cross-client context injection, identity loss, unattested skills (§VI) |

```mermaid
flowchart TB
  subgraph V["MCP — vertical"]
    HOST["Host LLM app"] -->|"full control"| TOOL["Tool server"]
  end
  subgraph H["A2A — horizontal"]
    CLIENT["Client agent"] -->|"opaque delegation"| REMOTE["Remote agent"]
  end
  REMOTE -.->|"may itself use MCP"| OWNTOOL["Its own tool server"]
  CLIENT -.->|"cannot see remote reasoning, tools or state"| REMOTE
```

## The open cross-layer question (§VIII)

The paper explicitly leaves this to future work: how A2A trust affects MCP tool use, how MCP prompt injection influences A2A delegation, and which authorization invariants prevent **cross-layer privilege escalation**. In this suite, that question is exercised by combining an A2A-style delegation scenario with an MCP tool-poisoning scenario in the same swarm cell — the worst-case merge fails the cell if either layer breaks.

```mermaid
sequenceDiagram
  participant U as Upstream client
  participant A as Orchestrator agent (A2A client)
  participant R as Remote agent (A2A peer)
  participant M as Remote agent's MCP server
  U->>A: delegate task over A2A
  A->>R: opaque sub-task delegation
  R->>M: invoke tool via MCP
  M-->>R: poisoned tool description (injection)
  R-->>A: fabricated result over A2A
  Note over A: no protocol-level signal that<br/>the peer's MCP layer was compromised
  A-->>U: result returned — cross-layer escalation
```

---

**Primary source:** A2ABreak, arXiv:2609.10871v3, §II-B, §II-C, §VII-A, §VIII. MCP itself: Anthropic, *Introducing the Model Context Protocol* (Nov 2024); protocol site: https://modelcontextprotocol.io/.
