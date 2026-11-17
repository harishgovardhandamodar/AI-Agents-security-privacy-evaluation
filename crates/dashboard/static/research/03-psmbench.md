# What PSMBench contributes

**PSMBench** pairs cleaned RFC text with manually validated protocol state machines for **14 protocols**, providing ground truth for evaluating automated FSM extraction from natural-language specifications. A2ABreak uses it to answer RQ2 ("how is correctness evaluated?") for its Stages A–B (§V).

> Grounding note: this entry reports PSMBench as characterized by A2ABreak §V (RQ2) and §VII-B. It is a *methodology* entry — the reason the Research tab distinguishes "a model produced a diagram" from "a model produced a correct diagram."

## The evaluation loop

The benchmark's own string matcher scores extracted states and transitions against ground truth. A2ABreak adds a **judge that only renames matched labels** to ground-truth wording — it never edits the FSM and never feeds decisions back into extraction, so unmatched edges still reduce precision.

```mermaid
flowchart LR
  SPEC["Cleaned RFC / spec text"] --> PIPE["A2ABreak Stages A–B"]
  PIPE --> EXT["Extracted FSM<br/>states + transitions"]
  EXT --> STR["Benchmark string matcher<br/>ESTAB ≠ ESTABLISHED"]
  EXT --> JUDGE["LLM semantic-label judge<br/>rename matched labels only"]
  STR --> S1["Macro F1: states 0.746<br/>transitions P/R/F1 0.318 / 0.701 / 0.408"]
  JUDGE --> S2["Recovers 104/108 states<br/>210/297 transitions"]
  GT["PSMBench ground truth<br/>14 protocols"] --> STR
  GT --> JUDGE
```

## Why both scores are reported

String matching penalizes semantically identical labels with different names; the judge fixes *that* artifact but not missing edges. Reporting both is what makes the comparison honest:

| Measurement | State F1 | Transition recall | Note |
|---|---|---|---|
| Benchmark string matcher (macro) | 0.746 | 0.701 | A2ABreak's own output |
| String matcher, ten-system comparison | 0.714 (2nd) | 0.481 (highest) | Baselines scored with the original matcher |
| Semantic-label judge | 104/108 states | 210/297 transitions | Rename-only; no FSM modification |

On TCP specifically, the pipeline recovers **all 11 states and 20 transitions** (§V RQ2).

## Pipeline refinement: each stage removes a different kind of noise

The benchmark makes the *contribution of each stage* measurable. A2ABreak's funnel (§V RQ3) is the concrete demonstration that the three-stage design is not redundant:

```mermaid
flowchart TD
  S929["929 verified statements (Stage A)"]
  S283["283 transition-bearing (30%)"]
  RAW["Raw graph: 38 states / 245 transitions"]
  B2["B2 per-stage synthesis<br/>−168 intra-stage duplicate edges"]
  D1["D1 deterministic cleanup<br/>−24 cross-stage duplicate states"]
  D2["D2 semantic dedupe<br/>−4 naming equivalences, +8 recovered edges"]
  FIN["Unified FSM: 37 states / 76 transitions"]
  S929 -->|"B1 deterministic filter"| S283
  S283 --> RAW
  RAW --> B2 --> D1 --> D2 --> FIN
```

Two reduction figures are quoted in the paper: **69% transition reduction from raw synthesis** and **92% end-to-end reduction from the 929 extracted statements**. The paper's point is that textual volume is a poor proxy for behavioral complexity — Authentication has only 21 statements but 16 transitions (0.76/statement, three times Discovery's 0.24), a mismatch invisible to a linear reading and unrecoverable by monolithic FSM construction (§V RQ4).

## Why this matters to this evaluation suite

The suite's own worst-case merge is built on the same principle the benchmark enforces: **a plausible artifact is not a correct artifact**. Every simulation cell must be traceable to a real input (agent spec + scenario + controls), engine failures fail closed, and sensitivity sweeps report which present control is load-bearing — they cannot invent a fix. The Research tab records the source of that discipline; the campaign and playbook tabs apply it.

```mermaid
flowchart LR
  A["Generated artifact<br/>(plan, FSM, result)"] --> B{"Grounded in a real input?"}
  B -->|"no"| C["Discard with falsifying evidence"]
  B -->|"yes"| D{"Does a normative rule<br/>already prevent it?"}
  D -->|"yes"| C
  D -->|"no"| E["Confirmed finding / valid cell"]
```

---

**Primary source:** A2ABreak, arXiv:2609.10871v3, §V (RQ2, RQ3, RQ4) and §VII-B. PSMBench: Shen et al., as cited in A2ABreak reference [15].
