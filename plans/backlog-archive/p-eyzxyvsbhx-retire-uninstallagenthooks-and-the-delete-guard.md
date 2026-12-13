---
id: p-eyzxyvsbhx
title: Retire `uninstallAgentHooks` and the delete-guard prefilter object when the mailbox freeze lifts (packaging, priority low)
status: done
priority: P3
area: packaging-distribution
created: 2026-11-21
---

# Why

`src/setup/agent-hooks.mjs` stays only because the frozen mailbox experiment file sets list it; `uninstallAgentHooks` (line 771) has no caller besides `test/setup/agent-hooks.test.mjs`, and the `deleteGuardPrefilter` object is read by that test and the Node delete guard until S1 moves the guard. The Rust packaging layer (`agent_hooks.rs`) owns hook removal.

# Done when

When MAIL lifts the freeze: `uninstallAgentHooks` and its vector test are deleted, the module keeps only what a live caller needs (or goes with the guard's move), the retired-names row of the doors table gains the name, and `architecture.test.mjs` passes.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done at 4259868c5b (2026-12-04): the mailbox freeze lifted, so the state it guarded is gone. `src/setup/agent-hooks.mjs` is deleted whole (798 lines, `uninstallAgentHooks` and the `deleteGuardPrefilter` object with it) along with its vector test, its mutation-census entry and its architecture-test exception; the doors table's debt lists for `agent-hook-table`, `delete-guard-keyword-list` and `writer-and-session-id-environment` are empty, `retired-node-s5-hook-script` keeps the legacy marker on `agent_hooks.rs` alone, and the frozen live harness now installs hooks through `fgos doctor --fix --only <fix>`, answered by `agent_hooks.rs`. `test/architecture.test.mjs` passes.
