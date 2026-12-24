---
id: ds-3kdhsjis37
title: "Discovery: fgos git status answers in under 10 s on this repository after compaction"
status: settled
source:
  - p-5tprbf4be4
created: 2026-12-24
case: wf-run-1798072167332-4a5642fa
---

# Discovery: fgos git status answers in under 10 s on this repository after compaction

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item states the outcome (fgos git status under 10 s on an installed release, recorded with the release digest), the method (profile, then fix inside the existing door) and the proof. The unmeasured slow part is work the item itself asks for, not an open question. Code reading shows that one status call runs Wal::scan three times (journal facts, pending list, retained Land list), each verifying every ledger entry, then a further pass over uncompacted chains for worktree facts. This is a suspect from code reading, not a profile.

## 4. Quyết định đã chốt

**D1**

> Profile first: the 3.8 s remainder is not attributed to any part yet (item Why and Done when).

**D2**

> Fix inside the existing fgos git status door; no new verb or mechanism (item Done when).

**D3**

> Proof is time fgos git status under 10 s on an installed release, with the release digest recorded.

**D4**

> Keep the current contract that status verifies every ledger entry (docs/platform/git/spec.md:500); sharing one verified scan keeps it.

**D5**

> Take the baseline with the draft plan 261224-0717 in mind: it drains finished claim and presence transfer chains, which changes the journal size that status reads.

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

> cargo test -p fgos-git && timeout 10 fgos git status --json >/dev/null

**Evidence**

> packages/git/rust/src/incidents.rs:605 - read_git_status reads journal_facts, which calls journal.scan (incidents.rs:205)
> packages/git/rust/src/recovery.rs:90 - list_pending, used by status for pending operations, scans the journal again
> packages/git/rust/src/recovery.rs:146 - list_retained_land scans the journal a third time and already reports scanMs
> packages/git/rust/src/incidents.rs:320 - worktree_recovery_facts also reads the journal through journal.active
> packages/git/rust/src/wal.rs:4007 - a verifying scan opens and checks each ledger entry
> docs/platform/git/spec.md:500 - verification stays with compact, status and admission
> plans/261207-1719-speed-stability-umbrella/reports/m1-close.md:13 - 13.8 s after compaction on release sha256:d281481f
> plans/261224-0717-git-journal-drains-finished-transfers/plan.md:24 - finished claim and presence transfers pile up at about 2 a minute and every Git verb reads them

Source: p-5tprbf4be4

discussion: settled
