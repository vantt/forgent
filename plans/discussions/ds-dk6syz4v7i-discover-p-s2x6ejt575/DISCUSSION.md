---
id: ds-dk6syz4v7i
title: "Discovery: Land the two unlanded mailbox commits of `mail/live-confined-zombie` (mailbox, priority medium; source: owner via Miu, 2026-11-21, branch verdict table group C)"
status: open
source:
  - p-s2x6ejt575
created: 2026-12-24
case: wf-run-1798128760099-4510c0d5
---

# Discovery: Land the two unlanded mailbox commits of `mail/live-confined-zombie` (mailbox, priority medium; source: owner via Miu, 2026-11-21, branch verdict table group C)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The two commits cannot be landed as written. Commit 657a0d8d2a (2026-12-15) deleted scripts/lib/mailbox-live-confined.mjs and test/scripts/mailbox-live-confined.test.mjs as frozen mailbox harnesses whose measurements are recorded. Both patches change only that harness, its test, the mutation census and a phase report. The Rust process facts already treat a zombie as not live. Recommended: close the row as obsolete. The alternative, restoring the harness to patch it, would undo that deletion.

**Open: the missing point**

> A scope decision that drops or rewrites the item: (a, recommended) close p-s2x6ejt575 as obsolete because the files it patches were deleted; (b) restore the deleted harness and test and apply the zombie skip, which reverses 657a0d8d2a. The item (2026-11-21) predates the deletion, and I found no record of what the owner wants for this row since.

**Evidence**

> git show --stat 657a0d8d2a - deletes scripts/lib/mailbox-live-confined.mjs (637 lines) and test/scripts/mailbox-live-confined.test.mjs (757 lines); the message says the frozen mailbox modules go because the behaviour measurements are recorded
> git ls-files 'scripts/lib/mailbox*' 'test/scripts/mailbox*' - returns nothing, so neither patched file is tracked now
> git show --stat 27b40f563 063ec3059 - the only files changed are the harness, its test, packages/git/contracts/mutation-census.v1.json and plans/reports/phase-261114-1515-mail-live-confined-zombie.md
> docs/platform/agent-mailbox/spec.md:542 - the spec records the confined launch harness test as a retired Node file, last at b7c0fa4f77
> packages/process/rust/src/facts.rs:1111 - a test asserts identity_of returns None for a zombie ('a zombie is not live')
> plans/backlog/p-s2x6ejt575-land-the-two-unlanded-mailbox-commits-of-mail.md:18 - Done-when requires landing the harness test with the patches
> plans/261117-0831-mail-frame-reword-remeasure/plan.md:4 - a plan still in draft counts on landing this zombie fix in the same harness
> plans/261017-1313-fgos-platform-program-board/log.md:209 - on 2026-11-21, before the deletion, the owner approved landing the branch after the release hold
> git for-each-ref filtered on 'zombie' - no ref matched; both commits are still readable by hash

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Land the two unlanded mailbox commits of `mail/live-confined-zombie` (mailbox, priority medium; source: owner via Miu, 2026-11-21, branch verdict table group C)
> 
> 
> # Why
> 
> Commits 27b40f563 and 063ec3059 were reviewed MERGE on 2026-11-14 (board log, now corrected) but never reached main: `processesOfRun` in scripts/lib/mailbox-live-confined.mjs still has no zombie skip, and `git cherry` shows both as unique. They make the live-confined harness skip Z/X processes through the existing stateOf, matching identity_of's rule that a zombie is not live.
> 
> # Done when
> 
> The two patches are rebased onto main, adapted where main moved, and landed through `fgos land` with their own owning proof (the harness test that a zombie child is not counted as a leftover). The board log carries the real land commit. After the release hold, one lane, one thing at a time.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> A scope decision that drops or rewrites the item: (a, recommended) close p-s2x6ejt575 as obsolete because the files it patches were deleted; (b) restore the deleted harness and test and apply the zombie skip, which reverses 657a0d8d2a. The item (2026-11-21) predates the deletion, and I found no record of what the owner wants for this row since.

Source: p-s2x6ejt575
