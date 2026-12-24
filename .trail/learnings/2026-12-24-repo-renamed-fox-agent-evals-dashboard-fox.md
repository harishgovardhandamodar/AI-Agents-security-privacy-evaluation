---
title: Repo renamed Fox-Agent-Evals; dashboard titled Fox - Agent Evals - Security - Privacy - Alignment - Safety
author: Fox
date: 2026-12-24
branch: feat/rename-fox-agent-evals
id: l-7cb4e17f
scope: repo
status: active
src: agent
touches:
  - README.md
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - docs/ARCHITECTURE.md
---

## Decided
- Repo/display name is now Fox-Agent-Evals: local directory renamed /home/fox/WorkBook/AI-Agents-security-privacy-evaluation -> /home/fox/WorkBook/Fox-Agent-Evals; README H1, docs/ARCHITECTURE.md H1, dashboard <title> (= "Fox - Agent Evals - Security - Privacy - Alignment - Safety"), rail brand, topbar H1, footers, docs-tab heading, and chart caption updated.
- Internal identifiers deliberately unchanged for compatibility: crate names agent-eval-*, binaries agent-eval/agent-eval-dashboard, library path agent_eval::, PyPI name agent-eval-suite, docker service names, and the GitHub remote URL (renaming on GitHub needs authenticated gh/web; after that run git remote set-url origin https://github.com/harishgovardhandamodar/Fox-Agent-Evals.git).

## Watch out
- Path-sensitive tooling/sessions pointing at the old directory must be repointed; sibling relative paths (../AI-Agents-Patterns, ../crypto-test-bench) are unaffected.
