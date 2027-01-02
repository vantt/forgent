---
id: p-vgwtkzgdbn
title: npm run build:skills fails in a worktree a head session started in, because it refuses to write the projection ledger through the .fgos/installation link
status: proposed
area: coding-pack
workType: task
discoveredFrom: p-dhkx4z27le
goal: p-xhbbdcvpct
ceiling: execute
created: 2026-12-28
createdBy: lead:fgos-anvz@fg-server2
---

# Why

A head start links <worktree>/.fgos/installation to the main checkout's (link_installation, apps/fgos/src/wiring/head_session/start.rs). renderSkillSurfaces (scripts/lib/skill-wrappers.mjs) ends in materializeInstructionProjection (scripts/lib/instruction-projections.mjs), which refuses that link as UNSAFE_PROJECTION_PATH. So the regenerate step (verify.regenerate.run) stops there with the skill surfaces already written and AGENTS.md not rendered. Reproduced on 2026-12-29 in a scratch clone with a linked worktree and the same link. The inspection side was fixed by plan 261229-0005-fast-p-dhkx4z27le; the write side was left refusing on purpose.

# Done when

npm run build:skills completes in a linked worktree whose .fgos/installation is the link a head start makes, renders AGENTS.md there, and leaves the main checkout's projection ledger unchanged; a projection path that crosses any other symlink is still refused with nothing written through it. The owning test covers both.

# Notes

installationIsMainCheckoutLink in scripts/lib/instruction-projections.mjs already recognises the link. The likely fix is to skip the ledger write behind it, as inspection skips the read. A confined lead also has a read-only .fgos in its worktree, which is a separate limit.
