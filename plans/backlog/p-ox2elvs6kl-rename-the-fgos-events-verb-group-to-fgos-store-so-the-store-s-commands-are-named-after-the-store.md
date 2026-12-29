---
id: p-ox2elvs6kl
title: Rename the `fgos events` verbs to `fgos store` and the `events` bus channel to `store-sync`
status: todo
statusC: in-flight
area: store
workType: task
dependsOn:
  - p-visehu5hoy
created: 2026-12-28
createdBy: secretary:fgos-k35i@fg-server
---

# Why

Every verb under `fgos events` (sync, status, seal, export, declare-lost, revert-conversion, rebuild) acts on the Store, not on single events, and `events` is also the name of a message-bus channel. Owner, 2026-12-28: `fgos store sync` is easier to understand than `fgos events sync`. The message-bus channel `events` carries the two stores' sync exchange and reads as a shared event channel, which it is not.

# Done when

`fgos store <verb>` serves all the verbs; every caller, permission row, scheduled job, skill and doc names the new form; `fgos events` is removed in the same change (L10). The message-bus channel `events` is `store-sync` in the channel contract, sender and receiver, with a machine still on the old name falling back to git with no data lost. Code names that follow the old words move in the same change: the channel's host adapter `apps/fgos/src/wiring/message_bus/events.rs`, the verb module `apps/fgos/src/wiring/events.rs`, and comments that speak of an `events` item.

# Notes

Supersedes the choice in discussion ds-oeexio66vo section 6.12 to keep the name `fgos events`. Do it after plan 261226-1756-store-fast-front lands, to avoid touching the same files. Event refs, event types and the JSONL format keep their names. Channel name `store-sync`: owner choice, 2026-12-28.
