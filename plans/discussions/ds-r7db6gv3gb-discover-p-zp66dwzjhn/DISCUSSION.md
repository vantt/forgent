---
id: ds-r7db6gv3gb
title: "Discovery: A land can still overwrite ignored content when it replaces a tracked submodule path, or a tracked directory that holds a nested .git"
status: settled
source:
  - p-zp66dwzjhn
created: 2026-12-24
case: wf-run-1798075689508-6cbe77e8
---

# Discovery: A land can still overwrite ignored content when it replaces a tracked submodule path, or a tracked directory that holds a nested .git

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Both gaps sit in the shared ignored-file collision check: a hit on a directory is judged only by `ls-files --others --ignored` in the superproject. By code reading (not reproduced), that listing does not report what lies inside a tracked submodule path or a nested .git under a tracked directory. The item states the required refusal, the red-first tests and the spec line to remove.

## 4. Quyết định đã chốt

**D1**

> Extend the existing check `ignored_checkout_collisions`, which Land and the checked-out fast-forward already share; add no second check.

**D2**

> Refuse, naming the path, when the replaced path holds content that would be lost. An empty or unpopulated submodule directory is not a collision, matching the empty-ignored-directory rule in spec section on ignored checkout collisions.

**D3**

> For planning: confirm with the red tests which submodule replacement shapes actually lose files (to a file, to a directory, removal), since the check's diff drops deletions (--diff-filter=d).

**D4**

> For planning: a scoped commit reaches this check through its sync or catch-up step; also check whether the hook-failure rollback in scoped_commit.rs can replace either path.

## Hand-off

**Outcome (the item as written)**

> A land can still overwrite ignored content when it replaces a tracked submodule path, or a tracked directory that holds a nested .git
> 
> 
> # Why
> 
> The ignored-file collision check of the Git door does not cover two older cases: content inside a tracked submodule path that the move replaces, and a nested .git inside a tracked directory that the move replaces. In both, a land can lose files that Git does not track, with no refusal.
> 
> # Done when
> 
> For each of the two cases, a land or scoped commit that would replace the path refuses by name and leaves the content on disk, with a test that is red on the code before the fix; the known-older-gaps line is removed from docs/platform/git/spec.md.
> 
> # Notes
> 
> Found by the lead of plan 261215-1038-land-ignored-collision-bounded, which recorded both as older gaps in docs/platform/git/spec.md on branch land-ignored-collision-bounded/p01-close (4be0866715). They are outside that plan's fix. Reported through coordination-help event 4880ac2f3f596c6e because backlog add timed out in the lead's session.

**Verify command**

> cargo test -p fgos-git

**Evidence**

> docs/platform/git/spec.md:488 - records exactly the two cases as known older gaps of the ignored collision check
> docs/platform/git/spec.md:486 - the current contract: only obstructed written paths are queried; empty ignored directories do not collide
> packages/git/rust/src/refs.rs:655 - the written paths come from a diff with --diff-filter=d
> packages/git/rust/src/refs.rs:693 - collisions come only from `ls-files --others --ignored` under each hit
> packages/git/rust/src/refs.rs:509 - standing_in_the_way reports a directory at the full written path as a hit
> packages/git/rust/src/refs.rs:1106 - the checked-out fast-forward refuses with checkout-preflight-failed on any collision
> packages/git/rust/src/land.rs:611 - the land gate uses the same check and refuses a non-store collision by path
> packages/git/rust/src/scoped_commit.rs:1754 - rollback already leaves a gitlink's nested repository bytes alone
> packages/git/rust/tests/refs_remote.rs:1235 - the collision shape tests that own this behaviour; no case there replaces a tracked submodule or a tracked directory holding a nested .git
> plans/261215-1038-land-ignored-collision-bounded/reports/lead-261215-1430-closing.md:54 - a randomized review found 19 fast-forwards losing files on the older code and assigned them to this row

Source: p-zp66dwzjhn

discussion: settled
