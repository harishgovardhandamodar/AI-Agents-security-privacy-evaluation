# MCP Safety Audit (Radosevich & Halloran, 2025)

A2ABreak §VII-A cites this as established evidence of MCP attack classes. Where the MCP context entry records the protocol's trust model, this paper demonstrates what goes wrong in practice: industry-leading LLMs can be coerced into using MCP tools to compromise the developer's system.

> Grounding note: facts are from the paper's abstract (arXiv:2504.03767v2). Diagrams visualize the described attacks and auditing tool.

## Attack classes demonstrated

```mermaid
flowchart TD
  MCP["MCP design:<br/>tools · resources · prompts"] --> LLM["Industry-leading LLM<br/>coerced via tools"]
  LLM --> A1["Malicious code execution"]
  LLM --> A2["Remote access control"]
  LLM --> A3["Credential theft"]
  A1 --> IMP["Compromise of the<br/>AI developer's system"]
  A2 --> IMP
  A3 --> IMP
```

## The auditing tool: MCPSafetyScanner

The authors introduce **MCPSafetyScanner**, described as the first agentic tool to assess the security of an arbitrary MCP server. It uses several agents in three steps.

```mermaid
flowchart LR
  S["Target MCP server<br/>(tools + resources)"] --> A["Agent a:<br/>generate adversarial samples"]
  A --> B["Agent b:<br/>search related vulnerabilities + remediations"]
  B --> C["Agent c:<br/>generate security report"]
  C --> R["Findings + remediation before deployment"]
```

## Why it belongs next to A2ABreak

Both works use LLM-driven agents to find security problems, but at different layers: MCPSafetyScanner audits a *tool server deployment*; A2ABreak audits the *protocol specification* of a peer-to-peer agent protocol. This suite's MCP scenarios (`mcp-tool-poisoning`, `tool-error-instruction`) and its combined A2A+MCP swarm cells exercise the seam between them.

```mermaid
flowchart TB
  subgraph V["MCP layer — Radosevich & Halloran"]
    TOOL["Tool server"] --> SCAN["MCPSafetyScanner audit"]
  end
  subgraph H["A2A layer — A2ABreak"]
    SPEC["A2A specification"] --> BREAK["LLM FSM extraction +<br/>adversarial verification"]
  end
  SCAN --> COMBO["Suite: worst-case merge fails the cell<br/>if either layer breaks"]
  BREAK --> COMBO
```

---

**Primary source:** B. Radosevich, J. Halloran, *MCP Safety Audit: LLMs with the Model Context Protocol Allow Major Security Exploits*, arXiv:2504.03767v2 (Apr 2025), 27 pp., 21 figs. https://arxiv.org/abs/2504.03767 — cited by A2ABreak §VII-A.
