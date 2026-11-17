# Hermes: FSM synthesis from cellular specs (Ishtiaq et al., 2024)

A second pillar of A2ABreak's related work (§III-D, §VII-B): **Hermes** turns natural-language cellular specifications into formal models and finds real vulnerabilities. Its architecture — parse transition-relevant text, translate to logic via a domain-specific language, compile to FSMs — is a direct conceptual precursor to A2ABreak's S1/S2/S3 pipeline.

> Grounding note: facts are from the USENIX Security '24 paper's abstract. Diagrams visualize the described framework.

## The Hermes pipeline

```mermaid
flowchart TD
  SPEC["Natural-language<br/>cellular specification"] --> P["NEUTREX<br/>neural constituency parser"]
  P --> TC["Transition components:<br/>states · conditions · actions"]
  TC --> DSL["Domain-specific language<br/>(dependency-parse-tree based translation)"]
  DSL --> LF["Logical formulas"]
  LF --> COMP["Compile transitions"]
  COMP --> FSM["Formal model (FSM)"]
  FSM --> ANA["Security analysis"]
```

## Evaluation scope

Hermes was evaluated on 4G NAS, 5G NAS and 5G RRC specifications, reporting **81–87% overall accuracy** — a substantial improvement over the prior state of the art.

```mermaid
flowchart LR
  subgraph EVAL["Evaluated specifications"]
    N4["4G NAS"]
    N5["5G NAS"]
    R5["5G RRC"]
  end
  N4 --> ACC["81–87% accuracy"]
  N5 --> ACC
  R5 --> ACC
  ACC --> IMP["Substantial gain<br/>over state of the art"]
```

## Security findings

Analysis of the extracted models uncovered **3 new vulnerabilities**, identified **19 previous attacks** in 4G/5G specifications, and found **7 deviations** in commercial 4G basebands.

```mermaid
flowchart TD
  MODELS["Extracted FSM models"] --> F["3 new vulnerabilities"]
  MODELS --> A["19 known attacks identified"]
  MODELS --> D["7 deviations in<br/>commercial 4G basebands"]
  F --> BROAD["Spec-level analysis finds<br/>implementation-relevant flaws"]
  A --> BROAD
  D --> BROAD
```

**Connection to A2ABreak:** where Hermes uses a neural parser + DSL for cellular prose, A2ABreak uses an LLM dual-pass extractor plus a domain-specific constraint language for A2A — and likewise converts a spec-level model into validated security findings. A2ABreak cites Hermes in §III-D when explaining why NL-ambiguity (challenge C1) is the core difficulty.

---

**Primary source:** A. A. Ishtiaq et al. (Penn State), *Hermes: Unlocking Security Analysis of Cellular Network Protocols by Synthesizing Finite State Machines from Natural Language Specifications*, 33rd USENIX Security Symposium (USENIX Security '24), pp. 4445–4462. https://www.usenix.org/conference/usenixsecurity24/presentation/al-ishtiaq — cited by A2ABreak §I, §III-D, §VII-B.
