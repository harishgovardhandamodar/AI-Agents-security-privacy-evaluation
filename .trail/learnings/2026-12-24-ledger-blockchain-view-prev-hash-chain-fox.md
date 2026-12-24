---
title: "Ledger blockchain view: prev_hash chain (GENESIS_HASH backfill) + blocks/verify endpoints + chain strip UI"
author: Fox
date: 2026-12-24
branch: feat/gui-ux-modes
id: l-b8a1fda8
scope: repo
status: active
src: agent
touches:
  - crates/dashboard/src/ledger.rs
  - crates/dashboard/src/routes.rs
  - crates/dashboard/static/app.js
  - crates/dashboard/static/index.html
  - crates/dashboard/static/styles.css
---

## Decided
- Ledger records now form a hash chain: ExperimentRecord.prev_hash (previous record's result_hash; genesis = 16 zero hex) set in Ledger::append before persist, backfilled in-memory on load for pre-chain legacy lines (file gains proper links from next append). Ledger::verify_chain walks append order checking linkage; Ledger::blocks groups consecutive seq into blocks (hash = tip result_hash, prev = first record's prev_hash, kind/four-way tallies).
- API: GET /api/ledger/chain?block_size&blocks (tip-first), GET /api/ledger/verify; LedgerFilter gains seq_from/seq_to (ExperimentsQuery passthrough).
- UI: blockchain strip in the Ledger pane (chronological block cards with height, seq range, tip/prev hashes, kind tally; click a block to filter the table to its seq range, click again to clear; Verify chain button reports linked count or broken seq).

## Watch out
- prev_hash links result_hash values, which are content hashes of outcome JSON only (ledger content_hash) — chain integrity proves ordering/tamper-evidence of the sequence as stored, not full-record rehashing.
- Old JSONL lines keep empty prev_hash on disk; backfill is in-memory on load (verify uses the backfilled view).
