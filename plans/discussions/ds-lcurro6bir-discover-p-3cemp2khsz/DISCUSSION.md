---
id: ds-lcurro6bir
title: "Discovery: fgos git and land verbs repeat worktree-cwd-unreadable warnings for processes fgOS does not own"
status: settled
source:
  - p-3cemp2khsz
created: 2026-12-23
case: wf-run-1798064527078-72e51c13
---

# Discovery: fgos git and land verbs repeat worktree-cwd-unreadable warnings for processes fgOS does not own

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The only print site is worktree_not_live. It already skips processes of another effective uid, so the reported login processes are same-user or of unknown owner and the uid skip in Done-when cannot silence them. Done-when also accepts printing at most once per run, which is a small local change.

## 4. Quyết định đã chốt

**D1**

> Take the 'at most once per run' option: at most one warning line per process invocation, across all worktree_not_live calls, not one set per operation.

**D2**

> That one line still names the pid and comm of the unreadable processes found, which keeps the 2026-10-19 host-gate contract in the git spec.

**D3**

> Do not add a new ownership notion for 'processes fgOS does not own', and do not change the effective-uid rule or the worktree-live-cwd-preserved refusal; only the stderr output changes.

## Hand-off

**Outcome (the item as written)**

> fgos git and land verbs repeat worktree-cwd-unreadable warnings for processes fgOS does not own
> 
> 
> # Why
> 
> Every fgos git and land verb prints three lines 'warning: worktree-cwd-unreadable pid=... comm=systemd / (sd-pam) / ssh-agent' for the owner's login processes. They bury real output in a land log.
> 
> # Done when
> 
> The scan skips processes it does not own, or prints the warning at most once per run.
> 
> # Notes
> 
> Found by the secretary while landing on fg-server2, 2026-12-09 (handoff 9b4c5bfda99733ab).

**Verify command**

> cargo test -p fgos-git

**Evidence**

> packages/git/rust/src/worktree.rs:676 - the only eprintln of 'warning: worktree-cwd-unreadable', one line per pid
> packages/git/rust/src/worktree.rs:665 - the warning is gated on cwd_owner_requires_judgment(row.effective_uid, current_euid())
> packages/git/rust/src/worktree.rs:2414 - two known and different uids are already skipped
> packages/git/rust/src/worktree.rs:1256 - removal creates its own 'warned' set, so de-duplication is per operation
> packages/git/rust/src/worktree.rs:1498 - land candidate reclaim creates another 'warned' set, as does relocation at 1738
> docs/platform/git/spec.md:170 - an unreadable cwd does not refuse; live same-user or unknown-owner processes produce a stderr warning naming pid and comm

Source: p-3cemp2khsz

discussion: settled
