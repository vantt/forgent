---
id: ds-2j74zhhuic
title: "Discovery: Retire the last two tracked-path paging loops"
status: settled
source:
  - p-3ao7lyltez
created: 2026-12-24
case: wf-run-1798154134939-5af79cd8
---

# Discovery: Retire the last two tracked-path paging loops

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Already delivered. Commit 0cf26a074a (2026-12-17, names p-3ao7lyltez) moved both named callers, Checkout::tracked and outside_text.rs tracked_set, to GitDriver::all_tracked_paths and removed their page loops. No code change is left; do not plan new implementation, only close the row through the work-item door's plan route.

## 4. Quyết định đã chốt

**D1**

> Treat the item as already implemented; the footprint lists the two files the item names, not files that still need edits.

**D2**

> The paged trackedPaths loop in scripts/lib/git-dir-layout.mjs is outside this item: it is not one of the two named loops, and the commit keeps the paged API for the Node addon.

## Hand-off

**Outcome (the item as written)**

> Retire the last two tracked-path paging loops
> 
> 
> # Why
> 
> Plan 261215-1236 moved tracked-path reads to one door, but two hand-rolled paging loops remain: the coding pack's Checkout::tracked and the host's outside_text.rs. Two copies of the same paging logic can drift from the door (design principle 1, one door).
> 
> # Done when
> 
> Both callers read tracked paths through the shared door; the two loops are deleted; their tests point at the door's owning proof.
> 
> # Notes
> 
> Named debt from plans/261215-1236-coding-pack-and-authority/reports/closing-261217-0551-coding-pack-and-authority.md (Named debt).

**Verify command**

> cargo test -p fgos-git --test all all_tracked_paths

**Evidence**

> domains/coding/rust/src/authority/git.rs:61-67 - Checkout::tracked calls all_tracked_paths, no paging loop
> apps/fgos/src/wiring/outside_text.rs:259-271 - tracked_set calls all_tracked_paths, no paging loop
> packages/git/rust/src/inspect.rs:1637-1655 - tracked_paths and all_tracked_paths share one ls-files reader
> packages/git/rust/tests/inspect.rs:1340 - owning proof that all_tracked_paths equals the joined pages
> commit 0cf26a074a - 'one ls-files read for every tracked-path caller (p-3ao7lyltez)', an ancestor of HEAD

Source: p-3ao7lyltez

discussion: settled
