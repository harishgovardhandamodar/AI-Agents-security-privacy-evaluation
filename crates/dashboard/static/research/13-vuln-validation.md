# Automated vulnerability validation & verification (Lotfi et al., 2025)

The third Lotfi/Bertino paper in this library lands in A2ABreak's *conclusion and future work* (§VIII). It supplies the verification philosophy A2ABreak applies to candidate findings: generated attack artifacts must be validated by test cases and iteratively refined, rather than trusted at face value.

> Grounding note: facts are from the paper's abstract (arXiv:2509.24037v2). Diagrams visualize the described pipeline.

## The end-to-end pipeline

The system extracts from CVE disclosures in the National Vulnerability Database, augments with public knowledge via RAG, then automates containerized environments and exploit code for each vulnerability.

```mermaid
flowchart TD
  CVE["CVE disclosure<br/>(NVD)"] --> EXT["Extract vulnerability info"]
  EXT --> RAG["Augment via RAG<br/>advisories · code snippets"]
  RAG --> GEN["Generate containerized environment<br/>+ exploit code"]
  GEN --> REFINE["Iteratively refine artifacts"]
  REFINE --> VAL["Validate attack success<br/>with test cases"]
  VAL --> MULTI["Complex multi-container setups"]
```

## What it handles — and what it finds

The pipeline works across memory overflows, denial of service and remote code execution, spanning diverse languages, libraries and years; and it uncovers significant inconsistencies in CVE descriptions.

```mermaid
flowchart LR
  PIPE["Validation pipeline"] --> V1["Memory overflows"]
  PIPE --> V2["Denial of service"]
  PIPE --> V3["Remote code execution"]
  PIPE --> INC["Finding: significant<br/>inconsistencies in CVE descriptions"]
  INC --> CALL["Need rigorous verification<br/>in disclosure process"]
```

## Connection to A2ABreak and this suite

```mermaid
flowchart TD
  CAND["A2ABreak candidate finding"] --> ADV["Adversarial verification<br/>(Stage B2)"]
  ADV --> TP["11 true positives / 15 candidates<br/>→ 73.3% precision"]
  CAND2["Suite synthetic scenario result"] --> JUDGE["Judge with axiom<br/>(independent model verdict)"]
  JUDGE --> HONEST["Controls-wired evidence,<br/>not safety proof"]
  ADV -.->|"same principle"| JUDGE
```

Both works treat *verification* as a first-class step: A2ABreak filters candidates through adversarial verification, and this suite's adjudication endpoint asks an independent model to confirm executed results — never silently upgrading a synthetic pass into a safety claim.

---

**Primary source:** A. Lotfi, C. Katsis, E. Bertino, *Automated Vulnerability Validation and Verification: A Large Language Model Approach*, arXiv:2509.24037v2 (Nov 2025). https://arxiv.org/abs/2509.24037 — cited by A2ABreak §VIII.
