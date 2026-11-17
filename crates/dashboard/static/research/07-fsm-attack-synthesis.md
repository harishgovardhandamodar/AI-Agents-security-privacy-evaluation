# Extracting FSMs from specifications for attack synthesis (Pacheco et al., 2022)

This is A2ABreak's methodological ancestor. A2ABreak §VII-B cites it as prior work on deriving formal protocol models from natural-language specifications and turning them into attacks. Pacheco et al. do for RFCs what A2ABreak does for the A2A specification: extract a finite-state model from prose, then synthesize attacks against it.

> Grounding note: facts below come from the paper's abstract (arXiv:2202.09470 / IEEE S&P 2022). Diagrams are concept visualizations.

## Why FSMs from prose matter

Automated attack discovery (attacker synthesis, model-based fuzzing) needs a formal protocol model — usually a finite state machine. But many protocols exist only as English prose, and hand-building an FSM is slow and error-prone.

```mermaid
flowchart LR
  PROSE["Protocol RFC<br/>(English prose)"] -->|"manual = slow,<br/>error-prone"| FSM["Formal FSM"]
  FSM --> TECH["Attacker synthesis /<br/>model-based fuzzing"]
  TECH --> SEC["Robust, secure<br/>implementations"]
  PROSE -->|"automatic extraction"| FSM
```

## The three-step hybrid pipeline

Unlike purely rule-based or off-the-shelf NLP approaches, the authors use a **data-driven hybrid**: (1) large-scale word-representation learning for technical language, (2) focused zero-shot learning mapping protocol text to a protocol-independent information language, (3) rule-based mapping from that language to a specific protocol FSM.

```mermaid
flowchart TD
  S1["1 · Word-representation learning<br/>(technical language corpus)"] --> S2["2 · Focused zero-shot learning<br/>text → protocol-independent information language"]
  S2 --> S3["3 · Rule-based mapping<br/>information language → protocol FSM"]
  S3 --> FSM["Extracted FSM"]
```

## Evaluation and case studies

Extraction was demonstrated on the RFCs of **six protocols** — BGPv4, DCCP, LTP, PPTP, SCTP and TCP — and applied to attacker synthesis with TCP and DCCP as case studies.

```mermaid
flowchart LR
  RFCs["Six RFCs<br/>BGPv4 · DCCP · LTP<br/>PPTP · SCTP · TCP"] --> EXT["FSM extraction"]
  EXT --> TCP["TCP case study<br/>→ attack synthesis"]
  EXT --> DCCP["DCCP case study<br/>→ attack synthesis"]
  TCP --> CLAIM["Automated attacker synthesis<br/>from textual specs is feasible"]
  DCCP --> CLAIM
```

**Connection to this suite:** A2ABreak replaces the technical-language/RFC assumptions with an LLM dual-pass extractor over the A2A spec (929 statements → 37 states / 76 transitions) and adds *adversarial verification* of candidates — the same "model from prose → attack" arc, adapted to agent protocols.

---

**Primary source:** M. L. Pacheco, M. von Hippel, B. Weintraub, D. Goldwasser, C. Nita-Rotaru, *Automated Attack Synthesis by Extracting Finite State Machines from Protocol Specification Documents*, IEEE Symposium on Security and Privacy (SP) 2022, pp. 51–68, doi:10.1109/SP46214.2022.9833673 (arXiv:2202.09470). https://arxiv.org/abs/2202.09470 — cited by A2ABreak §VII-B.
