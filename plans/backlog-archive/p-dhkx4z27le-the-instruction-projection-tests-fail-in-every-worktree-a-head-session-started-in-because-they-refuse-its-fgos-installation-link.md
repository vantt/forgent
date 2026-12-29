---
id: p-dhkx4z27le
title: The instruction projection tests fail in every worktree a head session started in, because they refuse its .fgos/installation link
status: done
statusC: done
area: coding-pack
workType: bug
discoveredFrom: p-6l2wynngvu
created: 2026-12-28
createdBy: lead:fgos-pcyh@fg-server2
---

# Why

A head start makes <worktree>/.fgos/installation a link to the project's own (link_installation, apps/fgos/src/wiring/head_session/start.rs). inspectInstructionProjection in scripts/lib/instruction-projections.mjs refuses a projection ledger path that crosses a symlink (UNSAFE_PROJECTION_PATH). So in such a worktree two tests of test/setup/instruction-projections.test.mjs always fail: 'this repository's tracked instruction projections are current' and 'in a linked worktree the staged projection files equal a fresh render, not the unchanging working-tree copy'. The branch point checkout has no link, so fgos coding verify reports the red as introduced by the branch. On 2026-12-28 this cost the lead of plan 261226-1826-allocator-ledger-and-board one full verify of 79 minutes (ticket c-4592-1798461506088).

# Done when

The two repository tests judge the tracked projections in a worktree whose .fgos/installation is the link a head start makes, and a projection path that crosses any other symlink is still refused. The owning test file covers both.

# Notes

Next layer of p-uz6qr4c36r, which is about the verb refusing the same link as dirt: here the verb ran and the tests failed. The lead cannot remove the link, since .fgos of its worktree is outside what it may write. Way out used: a second worktree at the same commit from fgos worktree create, with no head started in it, verified with --worktree.
