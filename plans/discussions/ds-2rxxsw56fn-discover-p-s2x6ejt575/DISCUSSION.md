---
id: ds-2rxxsw56fn
title: "Discovery: Land the two unlanded mailbox commits of `mail/live-confined-zombie` (mailbox, priority medium; source: owner via Miu, 2026-11-21, branch verdict table group C)"
status: open
source:
  - p-s2x6ejt575
created: 2026-12-24
case: wf-run-1798129051817-e1248ece
---

# Discovery: Land the two unlanded mailbox commits of `mail/live-confined-zombie` (mailbox, priority medium; source: owner via Miu, 2026-11-21, branch verdict table group C)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The two patches have nothing to apply to: scripts/lib/mailbox-live-confined.mjs, its test (which the 'Done when' needs as owning proof) and processesOfRun were retired on main by 657a0d8d2a. A code search found no remaining caller of that harness. Recommend closing the row as superseded (wontfix) and adding a board-log line that 27b40f563 and 063ec3059 will not land. The alternative, restoring the harness to land them, would reverse the later deletion.

**Open: the missing point**

> Disposition of the row: retire it as superseded by 657a0d8d2a (recommended), or restate it as new work with a different target and proof. The owner's approval to land (2026-11-21) predates the deletion, and nothing read here says the deletion replaces that approval.

**Evidence**

> plans/261017-1313-fgos-platform-program-board/log.md:209 - 2026-11-21: reviewed MERGE but never landed; owner approved landing it on a lane after the release hold
> plans/backlog/p-s2x6ejt575-land-the-two-unlanded-mailbox-commits-of-mail.md - created 2026-11-21, status proposed; 'Done when' requires the harness test that a zombie child is not counted
> commit 657a0d8d2a (2026-12-15, on main) - deletes scripts/lib/mailbox-live-confined.mjs and test/scripts/mailbox-live-confined.test.mjs with the other frozen mailbox harnesses; its message names Rust owners for retired proofs, none stated for this zombie rule
> commits 27b40f563 and 063ec3059 - change only that harness, its test, a phase report and mutation-census.v1.json; both are still in main..mail/live-confined-zombie
> packages/process/rust/src/facts.rs:303 - identity_of; facts.rs:1111 asserts 'a zombie is not live', so the rule the patches matched still holds in the Rust process layer
> packages/execution/engine/src/transport/worker_home.rs:311 - a current leftover check goes through sweeper.stop_inside(home), not the deleted processesOfRun; its zombie handling was not examined, as the item does not cover it
> docs/history/backlog-execution-reconciliation/RECONCILIATION.md:1134 - still lists the row as verdict open without mentioning the deletion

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

> Disposition of the row: retire it as superseded by 657a0d8d2a (recommended), or restate it as new work with a different target and proof. The owner's approval to land (2026-11-21) predates the deletion, and nothing read here says the deletion replaces that approval.

Source: p-s2x6ejt575
