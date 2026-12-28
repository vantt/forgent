---
id: p-u2mquzw3bn
title: A codex pane seat still asks for folder trust and hook trust, although fgOS records both as seeded
status: wontfix
statusC: dropped
area: unplaced
workType: bug
source:
  - discussion:ds-leptpmztsc
created: 2026-12-28
createdBy: shaper:fgos-aplg@fg-server2
---

# Why

The owner reports that codex always asks to trust the folder and the hooks in a pane. In unit-run-1798428096307-bb0d5da8 (2026-12-28, codex-herdr-bwrap, linked worktree, account tetnu) both prompts appeared and the owner answered them by hand, while visibility.json says trustSeeded codex-toml and hookTrustSeeded 32. The run was then recorded as a plain pass with nothing showing that a person had to answer. An unattended seat would stop there. Cause not known.

# Done when

A codex pane seat started from a linked worktree on fg-server2 goes from launch to its result with no person typing in the pane, proven by one named run the owner or supervisor confirms was not touched; and the cause of each of the two prompts is named with its evidence.

# Notes

Replaces p-cf1280a6, closed on 2026-12-28 on wrong evidence (the backlog door does not reopen a done row). Seeding code: packages/run-supervisor/rust/src/controller/trust_store.rs (seed_codex_trust writes only the worktree path; seed_codex_hook_trust) and packages/execution/engine/src/transport_round/round.rs. Hook hash was captured from codex 0.166.0.
