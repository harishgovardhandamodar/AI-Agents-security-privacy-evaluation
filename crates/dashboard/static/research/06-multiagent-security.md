# Open challenges in multi-agent security (de Witt et al., 2025/26)

A2ABreak studies one protocol (A2A) with one adversary model (fully compliant peer). This 24-author position paper defines the *field* that result sits inside: **multi-agent security** — threats that emerge or amplify purely from agents interacting. A2ABreak §I cites it when motivating why interaction-level analysis matters beyond single-agent safety.

> Grounding note: claims are drawn from the paper's abstract (arXiv:2505.02077v2, revised Apr 2026). Diagrams visualize its taxonomy and trade-offs, not copied figures.

## Threats that only exist at the network level

Free-form protocols enable task generalization but also enable secret collusion, coordinated swarm attacks and rapid propagation of privacy breaches, disinformation, jailbreaks and data poisoning.

```mermaid
flowchart TD
  subgraph SINGLE["Single-agent threats"]
    J["Jailbreak"]
    P["Prompt injection"]
    D["Data poisoning"]
  end
  SINGLE -->|"amplified by interaction"| NET["Network-level threats"]
  NET --> C["Secret collusion"]
  NET --> SW["Coordinated swarm attacks"]
  NET --> PR["Rapid privacy-breach spread"]
  NET --> DI["Disinformation cascades"]
  NET --> ST["Stealth optimization<br/>evading oversight"]
```

This is precisely the gap this evaluation suite targets: its swarm and cascade scenarios model how a local failure composes into a system-level breach.

## Two fundamental trade-offs

The paper characterizes the field through security–utility and security–security trade-offs in both distributed and decentralized settings.

```mermaid
flowchart LR
  U["Utility<br/>(open, flexible, general)"] <-->|"tension"| S1["Security"]
  S1 <-->|"tension"| S2["Security<br/>(another objective / agent)"]
  S1 --- D["Distributed setting"]
  S2 --- DEC["Decentralized setting"]
```

## The three contributions / research agenda

```mermaid
flowchart TD
  GOAL["Secure systems of interacting AI agents"] --> C1["1 · Taxonomize the<br/>threat landscape"]
  GOAL --> C2["2 · Connect diffuse<br/>subfields"]
  GOAL --> C3["3 · Unified research agenda<br/>for secure interaction environments"]
  C1 --> OUT["Guide secure agent design<br/>+ mitigate systemic / national-security risk"]
  C2 --> OUT
  C3 --> OUT
```

---

**Primary source:** C. Schroeder de Witt et al. (24 authors), *Open Challenges in Multi-Agent Security: Towards Secure Systems of Interacting AI Agents*, arXiv:2505.02077v2 (rev. Apr 2026). https://arxiv.org/abs/2505.02077 — cited by A2ABreak §I.
