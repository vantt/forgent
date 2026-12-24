---
id: ds-ijsog53bhr
title: "Discovery: fgos git status answers in under 10 s on this repository after compaction"
status: settled
source:
  - p-5tprbf4be4
created: 2026-12-24
case: wf-run-1798072156598-c62d3a34
---

# Discovery: fgos git status answers in under 10 s on this repository after compaction

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Profile `fgos git status` on this repository, fix the slow part inside the existing `fgos git status` door of fgos-git, and show `time fgos git status` under 10 s on an installed release with its digest. No product or scope decision is open. Current timing was not measured in this run.

## 4. Quyết định đã chốt

**D1**

> Profile first and fix what the profile names. The doctor measurement of Wal::scan is a suspect, not a finding, and it predates the ledger archive (about 159,000 entries then, 3,609 reported on 2026-12-24).

**D2**

> A second suspect from reading the code: status inspects every registered worktree, which includes a clean check per healthy worktree. It was not timed.

**D3**

> Keep the answer of `fgos git status` and the ledger verification that admission and recovery rely on; the fix stays inside the existing door with no new verb or flag.

**D4**

> The under-10-s timing is provable only on an installed release, so the plan should treat it as a live-proof criterion (D-ADR0086) and the code change as merge-provable.

**D5**

> The planner should re-measure on the active release before designing: if status already answers under 10 s, the remaining work is the profile and the recorded measurement.

**D6**

> Check plan 261224-0020-fast-p-fkbm6ao62y before editing: its branch is reported unlanded and touches the git spec and retained-chain draining.

## Hand-off

**Outcome (the item as written)**

> fgos git status answers in under 10 s on this repository after compaction
> 
> 
> # Why
> 
> Plan 261207-1719 criterion 10 set a 10 s target. After fgos git compact drained 6027 finished transfer chains, fgos git status on the active release (sha256:d281481f) went from 34 s to 13.8 s. The remaining 3.8 s comes from a part of git status that plan did not measure. The owner accepted it as named debt (q-mnivqg6lfd, option A, 2026-12-11).
> 
> # Done when
> 
> A profile of fgos git status on this repository names where the time goes, the slow part is fixed inside its existing door, and `time fgos git status` answers in under 10 s on an installed release, recorded with the release digest.
> 
> # Notes
> 
> Measurements: plans/261207-1719-speed-stability-umbrella/reports/m1-close.md. Earlier doctor measurement named Wal::scan over about 159 000 compacted ledger files as a large cost of the git group (reports/m2-doctor-time.md); a likely first suspect for git status too, unverified.

**Verify command**

> cargo test -p fgos-git && timeout 10 fgos git status --json

**Evidence**

> plans/reports of plan 261207-1719, file plans/261207-1719-speed-stability-umbrella/reports/m1-close.md:11-20 - 24.3 s before compaction, 13.8 s after; the owner accepted the gap as a named P2 debt row
> packages/git/rust/src/incidents.rs:605-633 - status runs journal_facts, pending, list_retained_land and worktree_recovery_facts in sequence
> packages/git/rust/src/recovery.rs:90 - list_pending runs its own full wal.scan
> packages/git/rust/src/recovery.rs:146 - list_retained_land runs another full wal.scan and already records scan_ms
> packages/git/rust/src/wal.rs:4006-4009 - a verifying scan opens every ledger entry
> packages/git/rust/src/incidents.rs:314-320 - worktree facts call inspect_worktree_orphans and then read the active chains of the journal
> packages/git/rust/src/worktree.rs:1812-1849 - each registered worktree that is present and unlocked gets worktree_clean
> plans/261207-1719-speed-stability-umbrella/reports/m2-doctor-time.md:33 - Wal::scan validates every compacted-ledger file on every call

Source: p-5tprbf4be4

discussion: settled
