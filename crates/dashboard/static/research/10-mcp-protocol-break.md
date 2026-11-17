# Breaking the MCP protocol (Maloyan & Namiot, 2026)

This is the MCP analogue of A2ABreak: a *formal, specification-level* security analysis of MCP rather than an audit of one deployment. A2ABreak §VII-A cites it. It is included here because its structure mirrors A2ABreak's own contribution — protocol-level flaws, a benchmark to measure them, and a backward-compatible remediation.

> Grounding note: every number below is from the paper's abstract (arXiv:2601.17549). Diagrams visualize the described vulnerabilities and experiments.

## Three architectural vulnerabilities

The authors report the first rigorous security analysis of MCP's architectural design, identifying three protocol-level flaws:

```mermaid
flowchart TD
  ROOT["MCP specification<br/>(architectural design)"] --> V1["1 · No capability attestation<br/>servers claim arbitrary permissions"]
  ROOT --> V2["2 · Bidirectional sampling without<br/>origin authentication → server-side prompt injection"]
  ROOT --> V3["3 · Implicit trust propagation<br/>in multi-server configurations"]
  V1 --> RISK["Security weaknesses are<br/>architectural, not implementation-specific"]
  V2 --> RISK
  V3 --> RISK
```

## MCPBench: measuring the attack surface

**MCPBench** bridges existing agent-security benchmarks to MCP-compliant infrastructure, enabling direct measurement of protocol-specific attack surfaces.

```mermaid
flowchart LR
  BENCH["Existing agent security benchmarks"] -->|"bridge"| MCPB["MCPBench"]
  MCPS["Five MCP server implementations"] --> MCPB
  MCPB --> EXP["847 attack scenarios<br/>across 5 implementations"]
  EXP --> AMP["MCP architectural choices amplify<br/>attack success by 23–41%<br/>vs equivalent non-MCP integrations"]
```

## MCPSec: a backward-compatible fix

**MCPSec** adds capability attestation and message authentication, reducing the measured attack success rate from **52.8% to 12.4%** with a median **8.3 ms** per-message latency overhead.

```mermaid
flowchart LR
  BEFORE["Baseline MCP<br/>52.8% attack success"] --> ADD["MCPSec extension<br/>capability attestation +<br/>message authentication"]
  ADD --> AFTER["12.4% attack success"]
  ADD --> COST["+8.3 ms median latency/message"]
  ADD --> COMP["Backward-compatible"]
```

**Connection to this suite:** the "no capability attestation" finding is the MCP-side twin of A2ABreak's *unattested skills* finding on A2A. Both support this suite's design choice to make attestation an explicit control whose absence fails a cell rather than being silently tolerated.

---

**Primary source:** N. Maloyan, D. Namiot, *Breaking the Protocol: Security Analysis of the Model Context Protocol Specification and Prompt Injection Vulnerabilities in Tool-Integrated LLM Agents*, arXiv:2601.17549 (Jan 2026). https://arxiv.org/abs/2601.17549 — cited by A2ABreak §VII-A.
