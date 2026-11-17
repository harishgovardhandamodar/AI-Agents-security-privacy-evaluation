# Improving A2A for sensitive data (Louck et al., 2025)

Where A2ABreak finds vulnerabilities under *full protocol compliance*, Louck et al. argue the specification itself is insufficient when agents exchange payment credentials and identity documents. This is the privacy/security counterpart in the reference list (A2ABreak §I, §VII-A), and the direct research basis for this suite's context-integrity and data-egress scenarios.

> Grounding note: claims are taken from the paper's abstract (arXiv:2505.12490v3) and A2ABreak's citation of it. Diagrams visualize the described threat model and enhancements.

## Four weaknesses of baseline A2A

The paper names four concrete gaps in A2A's handling of highly sensitive information:

```mermaid
flowchart TD
  ROOT["Baseline A2A + sensitive data"] --> W1["Insufficient token<br/>lifetime control"]
  ROOT --> W2["Lack of strong<br/>customer authentication"]
  ROOT --> W3["Overbroad<br/>access scopes"]
  ROOT --> W4["Missing<br/>consent flows"]
  W1 --> H1["Unauthorized disclosure over time"]
  W2 --> H2["Privilege escalation"]
  W3 --> H3["Misuse of private data"]
  W4 --> H3
```

These map to the suite's findings that monitoring layers can hold while *context* fails when an egress control is absent — a token/consent-scope problem, not a detector problem.

## Protocol-level enhancements

The refinements are grounded in a structured threat model for **semi-trusted multi-agent systems**, and minimize exposure across three axes: time, context and topology.

```mermaid
flowchart LR
  subgraph E["Protocol-level enhancements"]
    C["Explicit consent<br/>orchestration"]
    T["Ephemeral<br/>scoped tokens"]
    D["Direct user-to-service<br/>data channels"]
  end
  C --> AX["Time: short-lived access"]
  T --> AX
  D --> AY["Context: data does not pass<br/>through intermediary agents"]
  C --> AZ["Topology: least exposure<br/>across the agent graph"]
  AX --> R["Less sensitive-data leakage,<br/>low communication latency"]
  AY --> R
  AZ --> R
```

## Empirical check

The authors report adversarial prompt-injection tests, comparing the enhanced protocol against both the original A2A specification and related academic proposals.

```mermaid
flowchart LR
  PIP["Adversarial prompt injection"] --> BASE["Original A2A"]
  PIP --> ENH["Enhanced A2A"]
  PIP --> REL["Related academic proposals"]
  BASE --> M["Measured: leakage ↑"]
  ENH --> N["Measured: leakage ↓<br/>latency stays low"]
  REL --> O["Comparative analysis"]
```

---

**Primary source:** Y. Louck, A. Stulman, A. Dvir, *Improving Google A2A Protocol: Protecting Sensitive Data and Mitigating Unintended Harms in Multi-Agent Systems*, arXiv:2505.12490v3 (Aug 2025). https://arxiv.org/abs/2505.12490 — cited by A2ABreak §I and §VII-A.
