# From secure agentic AI to secure agentic web (Deng et al., 2026)

A2ABreak is about one peer protocol; this survey explains why protocol-level security does not stop at one hop. A2ABreak §VII-A cites it among agentic-system security surveys. It supplies the "delegation chains / cross-domain / protocol-mediated ecosystems" framing behind this suite's cascade and swarm scenarios.

> Grounding note: all content is from the paper's abstract (arXiv:2603.01564). Diagrams visualize its taxonomy and transition narrative.

## Component-aligned threat taxonomy

The survey organizes threats by the component they abuse, spanning prompt abuse through agent-network attacks.

```mermaid
flowchart LR
  subgraph TAX["Component-aligned threats"]
    P["Prompt abuse"]
    E["Environment injection"]
    M["Memory attacks"]
    T["Toolchain abuse"]
    MO["Model tampering"]
    N["Agent network attacks"]
  end
  TAX --> HARM["Unsafe text → real harm<br/>via tools, memory, untrusted web"]
```

## Defense strategies

Defenses are mapped to the same stack, from prompt hardening up through protocol-level security.

```mermaid
flowchart TD
  D["Defense spectrum"] --> D1["Prompt hardening /<br/>safety-aware decoding"]
  D --> D2["Privilege control<br/>for tools and APIs"]
  D --> D3["Runtime monitoring /<br/>continuous red-teaming"]
  D --> D4["Protocol-level<br/>security mechanisms"]
  D1 --> GOAL["Trustworthy agent ecosystems"]
  D2 --> GOAL
  D3 --> GOAL
  D4 --> GOAL
```

## Escalation into the Agentic Web

The paper's transition-oriented view: as delegation chains, cross-domain interactions and protocol ecosystems compose, risks amplify via **propagation and composition**.

```mermaid
flowchart TD
  A["Secure agentic AI<br/>(single system)"] -->|"delegation chains"| W["Secure agentic web"]
  A -->|"cross-domain interactions"| W
  A -->|"protocol-mediated ecosystems"| W
  W --> AMP["Propagation + composition<br/>amplify risk"]
  AMP --> OPEN["Open: interoperable identity/authorization,<br/>provenance, ecosystem response, scalable eval"]
```

**Connection to this suite:** A2ABreak's "11 vulnerabilities under full compliance" is a protocol-mechanism result in this taxonomy. The suite's worst-case merge — which fails a cell if any composed layer breaks — models the propagation/composition concern this survey flags as an open challenge.

---

**Primary source:** Z. Deng, J. Gui, W. Zhang, *From Secure Agentic AI to Secure Agentic Web: Challenges, Threats, and Future Directions*, arXiv:2603.01564 (Mar 2026). https://arxiv.org/abs/2603.01564 — cited by A2ABreak §VII-A.
