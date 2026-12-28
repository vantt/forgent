---
id: p-ox2elvs6kl
title: Rename the `fgos events` verb group to `fgos store`, so the store's commands are named after the store
status: proposed
area: store
workType: task
dependsOn:
  - p-visehu5hoy
created: 2026-12-28
createdBy: secretary:fgos-k35i@fg-server
---

# Why

Every verb under `fgos events` (sync, status, seal, export, declare-lost, revert-conversion, rebuild) acts on the Store, not on single events, and `events` is also the name of a message-bus channel. Owner, 2026-12-28: `fgos store sync` is easier to understand than `fgos events sync`.

# Done when

`fgos store <verb>` serves all the verbs; every caller, permission row, scheduled job, skill and doc names the new form; `fgos events` is removed in the same change (L10).

# Notes

Supersedes the choice in discussion ds-oeexio66vo section 6.12 to keep the name `fgos events`. Do it after plan 261226-1756-store-fast-front lands, to avoid touching the same files. Event refs, event types and the JSONL format keep their names.
