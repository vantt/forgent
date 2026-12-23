---
id: ds-vtd7ibasfm
title: "Discovery: The Git fetch-mapping fix does not repair missing or stale provenance, so two Event Store refusals cannot point at `fgos doctor --fix` (Git and Event Store, priority medium; owner approved 2026-11-15, routed to OPC)"
status: open
source:
  - p-32aibvgmma
created: 2026-12-23
case: wf-run-1798053832443-78136909
---

# Discovery: The Git fetch-mapping fix does not repair missing or stale provenance, so two Event Store refusals cannot point at `fgos doctor --fix` (Git and Event Store, priority medium; owner approved 2026-11-15, routed to OPC)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Half of the item is already done: the Rust doctor fix records a missing or incomplete provenance again. The other half, repairing when the recorded URL differs from the remote's URL, contradicts the guard now in code and tests, which leaves a moved remote for a person to decide. The two refusal texts in refspec.rs still name no repair.

**Open: the missing point**

> Should `fgos doctor --fix` approve a changed remote URL, as the item's Done-when says, reversing the current never-approve guard? Or should the guard stay and the item narrow to the refusal texts: the missing-record refusal names `fgos doctor --fix`, and the remote-changed refusal names a manual step that still has to be defined?

**Evidence**

> plans/backlog/p-32aibvgmma-the-git-fetch-mapping-fix-does-not-repair.md:18 - Done-when asks the fix to repair when provenance is missing or its URL differs from the current remote URL, and both refusal texts to name `fgos doctor --fix`; the item was created 2026-11-15.
> apps/fgos/src/wiring/doctor/git.rs:223-231 - MappingRecord::Incomplete is recorded again by the fix; MappingRecord::RemoteChanged means a person decides and the fix never approves it.
> apps/fgos/src/wiring/doctor/git.rs:1108-1117 - a moved remote is left alone; an incomplete record is written again.
> apps/fgos/src/wiring/doctor/git.rs:1668-1694 - test: mappings in config with no recorded approval are recorded again by git-publication-refspecs.
> apps/fgos/src/wiring/doctor/git.rs:1797-1838 - test: the fetch mapping fix never approves a moved remote, even when the record or config is incomplete.
> packages/event-store/rust/src/refspec.rs:21-24 and 36-39 - neither the missing-record nor the remote-changed refusal names a repair.
> docs/platform/git/spec.md:564 - the Git primitive ensureFetchMapping can re-approve the observed remote URL, so reversing the guard is a policy choice, not a missing capability.
> docs/platform/event-store/spec.md:641 - the spec says the doctor row fails on a changed URL; the searched lines of the Event Store and Git specs showed no rule saying whether the fix may re-approve it.
> git log: ad9d8ade44, d9b91e1f3d and 8c42ce5389 (2026-12-23) added the missing-record repair and the mapping approval review fixes, after the item was written; their commit bodies are empty.

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> The Git fetch-mapping fix does not repair missing or stale provenance, so two Event Store refusals cannot point at `fgos doctor --fix` (Git and Event Store, priority medium; owner approved 2026-11-15, routed to OPC)
> 
> 
> # Why
> 
> `installFetchMapping` (`src/setup/git-checks.mjs:109-119`, fix `git-publication-refspecs`) repairs only a missing or obsolete mapping. When the mappings are present but the recorded provenance is missing, or records another remote URL than the remote has now, it does nothing, and `ensure_fetch_mapping` (the only writer of provenance) is never called again. The refusals in `packages/event-store/rust/src/refspec.rs:23,38` therefore name the condition instead of a repair (S4 phase 11 review).
> 
> # Done when
> 
> The fix also repairs when provenance is missing or its URL differs from the current remote URL (inspectGit exposes the recorded provenance); a test per case; both refusal texts name `fgos doctor --fix` again.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> Should `fgos doctor --fix` approve a changed remote URL, as the item's Done-when says, reversing the current never-approve guard? Or should the guard stay and the item narrow to the refusal texts: the missing-record refusal names `fgos doctor --fix`, and the remote-changed refusal names a manual step that still has to be defined?

Source: p-32aibvgmma
