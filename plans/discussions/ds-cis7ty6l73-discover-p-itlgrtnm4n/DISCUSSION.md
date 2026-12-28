---
id: ds-cis7ty6l73
title: "Discovery: A land's ~230 fsyncs and the branch land's reset --hard candidate build cost time on every land"
status: settled
source:
  - p-itlgrtnm4n
created: 2026-12-24
case: wf-run-1798080677527-bffac246
planner: head:planner-ds-cis7ty6l73
host: fg-server2-jdp2bv
---

# Discovery: A land's ~230 fsyncs and the branch land's reset --hard candidate build cost time on every land

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Measure the fsync-family calls of a land and the cost of the branch land's candidate build, then for each either reduce it with before/after numbers or record why it is necessary. The baseline is plan 261218-1529's trace: 230 fsync-family calls, 7.9 s, in a paths land; 11.6 s cold for reset --hard over 15,261 files in a branch land. In current code the candidate is made by `git worktree add` (a full checkout) in create_detached_worktree; the only reset --hard written in land.rs is the failed-candidate rewind, so the traced reset is most likely the one `git worktree add` runs itself (an inference to confirm when re-measuring).

## 4. Quyết định đã chốt

**D1**

> Re-measure on current code before changing anything: the trace fixture was scratch and is removed, so rebuild it from the method section (strace of execve and fsync,fdatasync,syncfs on a paths land and a branch land, with the load average recorded).

**D2**

> Measure both a paths land and a branch land, since the 230 count comes from a paths run only.

**D3**

> A reduction keeps the current durability guarantee (loose objects, directories, WAL records and ref pins survive a power cut); an fsync that carries that guarantee is recorded as necessary, not removed.

**D4**

> sync_directories already issues one step's fsyncs concurrently, so the count and the elapsed time are reported separately.

**D5**

> Whether the candidate stays a full checkout is decided in the plan from who reads LandCandidate.worktree; recording it as necessary is an accepted outcome.

## Hand-off

**Outcome (the item as written)**

> A land's ~230 fsyncs and the branch land's reset --hard candidate build cost time on every land
> 
> 
> # Why
> 
> Plan 261218-1529 phase 2 traced a land: after phase 3 removed per-worktree Git spawns, about 230 fsyncs per land and the branch land building its candidate with reset --hard remain the next largest costs.
> 
> # Done when
> 
> The fsync count per land and the candidate build are measured, and either reduced with a before/after count or recorded as necessary with the reason.
> 
> # Notes
> 
> Follow-up of plan:261218-1529-land-git-timeout-traced-and-named (p-6zzm6c3fxc).

**Verify command**

> cargo test -p fgos-git -p fgos-land -p fgos-durable-file

**Evidence**

> plans/261218-1529-land-git-timeout-traced-and-named/reports/trace-land-git-timeout.md:38 - run f28: paths land with 230 fsync-family calls, 7.9 s, max 217 ms
> plans/261218-1529-land-git-timeout-traced-and-named/reports/trace-land-git-timeout.md:52 - reset -q --hard in the branch land candidate build took 11,576 ms cold at load 22
> plans/261218-1529-land-git-timeout-traced-and-named/reports/trace-land-git-timeout.md:116 - follow-up candidates: batch directory syncs of one step; a sparse or index-only candidate is a separate design question
> packages/git/rust/src/land.rs:785 - the branch land creates its candidate with create_detached_worktree, then build_candidate
> packages/git/rust/src/worktree.rs:980 - worktree creation runs `git worktree add` without --no-checkout
> packages/git/rust/src/land.rs:1128 - the reset --hard written here is in remove_failed_candidate (rewind), not the successful build
> packages/git/rust/src/objects.rs:51 - loose object files and directories are fsynced in one concurrent batch, with a memo of objects already durable
> packages/durable-file/rust/src/lib.rs:157 - sync_directories issues one fsync per path, concurrently

Source: p-itlgrtnm4n

discussion: settled
