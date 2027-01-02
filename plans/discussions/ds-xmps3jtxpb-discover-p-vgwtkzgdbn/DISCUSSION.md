---
id: ds-xmps3jtxpb
title: "Discovery: npm run build:skills fails in a worktree a head session started in, because it refuses to write the projection ledger through the .fgos/installation link"
status: settled
source:
  - p-vgwtkzgdbn
created: 2027-01-02
case: wf-run-1798879658536-3105596a
---

# Discovery: npm run build:skills fails in a worktree a head session started in, because it refuses to write the projection ledger through the .fgos/installation link

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The write side refuses the head-start link on the ledger path before writing AGENTS.md. Reuse the existing installationIsMainCheckoutLink predicate to skip the ledger behind that one link, report that the ledger was not written, and replace the test assertion that expects the refusal.

## 4. Quyết định đã chốt

**D1**

> Skip the ledger assert, read and write only when installationIsMainCheckoutLink is true; the destination symlink check and every other link refusal stay.

**D2**

> The build script must not report ledger.json as regenerated when the ledger was skipped.

**D3**

> The existing assertion that materialize refuses the head-start link is replaced, as the item's done-when requires.

## Hand-off

**Outcome (the item as written)**

> npm run build:skills fails in a worktree a head session started in, because it refuses to write the projection ledger through the .fgos/installation link
> 
> 
> # Why
> 
> A head start links <worktree>/.fgos/installation to the main checkout's (link_installation, apps/fgos/src/wiring/head_session/start.rs). renderSkillSurfaces (scripts/lib/skill-wrappers.mjs) ends in materializeInstructionProjection (scripts/lib/instruction-projections.mjs), which refuses that link as UNSAFE_PROJECTION_PATH. So the regenerate step (verify.regenerate.run) stops there with the skill surfaces already written and AGENTS.md not rendered. Reproduced on 2026-12-29 in a scratch clone with a linked worktree and the same link. The inspection side was fixed by plan 261229-0005-fast-p-dhkx4z27le; the write side was left refusing on purpose.
> 
> # Done when
> 
> npm run build:skills completes in a linked worktree whose .fgos/installation is the link a head start makes, renders AGENTS.md there, and leaves the main checkout's projection ledger unchanged; a projection path that crosses any other symlink is still refused with nothing written through it. The owning test covers both.
> 
> # Notes
> 
> installationIsMainCheckoutLink in scripts/lib/instruction-projections.mjs already recognises the link. The likely fix is to skip the ledger write behind it, as inspection skips the read. A confined lead also has a read-only .fgos in its worktree, which is a separate limit.

**Verify command**

> node scripts/run-tests.mjs test/setup/instruction-projections.test.mjs

**Evidence**

> scripts/lib/instruction-projections.mjs:574 - materialize asserts no symlink on the ledger path before any write
> scripts/lib/instruction-projections.mjs:95 - installationIsMainCheckoutLink accepts only the link to the main checkout's installation from a worktree root
> scripts/lib/instruction-projections.mjs:537 - inspection already skips the ledger behind that link
> scripts/lib/skill-wrappers.mjs:602 - renderSkillSurfaces calls materialize after the skill surfaces are written
> scripts/build-skill-wrappers.mjs:29 - the message names the ledger path as regenerated
> test/setup/instruction-projections.test.mjs:485 - the test asserts that writing refuses the link

Source: p-vgwtkzgdbn

discussion: settled
