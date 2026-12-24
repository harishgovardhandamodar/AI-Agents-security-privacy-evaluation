---
title: crates/dashboard/static/index.html iconic rail symbols (not letter monograms)
author: Fox
date: 2026-12-24
branch: feat/gui-ux-modes
id: l-d366531b
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
---

## Decided
- Iconic rail mode now uses symbol glyphs instead of two-letter monograms: Agents ●, Simulate ▶, Swarms ⛓, Test Bench ⚗, Ledger ☰, Research ⌕, Design & Architecture △, Documentation ✎ (rail-ico spans at 1rem). Titles/aria-labels keep full names for accessibility.

## Watch out
- Verify glyphs in headless Chrome after changing symbols — some geometric codepoints render as tofu in minimal fonts; the chosen set (● ▶ ⛓ ⚗ ☰ ⌕ ✎ △) verified rendering in the container's DejaVu fonts.
