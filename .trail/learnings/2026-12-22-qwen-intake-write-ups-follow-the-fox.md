---
title: Qwen intake write-ups follow the pre-grounded template
author: Fox
date: 2026-12-22
branch: feat/dashboard-swarmguard-workflow
id: l-ec0c3897
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/research.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - docs/RESEARCH-EVALUATION.md
---

## Decided
- The summarize pipeline (POST /api/research/{id}/summarize) now emits the embedded library template: '# What the paper establishes' + pull-quote + key-results framing, 3-5 thematic sections with inline validated Mermaid (subgraphs allowed with quoted labels, matching embedded works), 'How this suite operationalizes the paper' (relevance + keyword links + coverage), abstract-honesty limitations, and 4-8 atomic ground facts. Server assembles via render_llm_template; legacy bullet-summary replies still parse as fallback.
- Ground-fact sources are forced to Abstract because invented section references from an abstract-only pass would counterfeit the embedded works' full-text § citations.
- First template attempt failed JSON parsing at max_tokens=1800; fixed with 3200 tokens plus one retry with a strict-JSON reminder and server logging of unparseable replies.

## Watch out
- Template detection in ingested_markdown is string-based (llm_summary starts with '# What the paper establishes'); changing the H1 breaks template mode silently into legacy rendering.
- Node counting in diagram validation must count occurrences, not lines, because LLM diagrams put multiple nodes per line.
