---
id: p-fll4en3jwm
title: A branch land refuses instead of starting over when main moves during its first step (sync)
status: proposed
area: land
workType: bug
discoveredFrom: p-vy7ovg75de
created: 2026-12-24
createdBy: planner:fgos-5bva@fg-server2
---

# Why

A branch land starts over when main moves after its sync step, but the sync step itself (fetch and fast-forward, before the merge slot) returns a race as a refusal, so the caller has to land again by hand. Read in the code on 21f35c7187: another fetch moving the tracking ref during the fetch is answered land-remote-diverged (packages/git/rust/src/remote.rs, packages/land/rust/src/land.rs fetch_and_fast_forward); a paths land of another session that has committed but not pushed yet is answered land-target-ahead; local main moving before the fast-forward is compare-and-swap-stale; a live writer on the same ref is resource-busy. branch_attempt returns all four without a retry. Seen on the older land door: plans/261204-0915-tier-9-surface/reports/lead-261204-1901-wave-2-lands.md (land-remote-diverged while main moved) and the wave 1 notes of plan 261205-1653 (land-target-ahead from a paths land in flight, landed on a plain retry). None is recorded for a branch land on fg-server2 from 2026-12-17 to 2026-12-24.

# Done when

A branch land whose sync step loses a race to another writer (tracking ref moved, a paths land in flight, local main moved, a live writer on the ref) starts over within the existing retry limits and lands; a refusal that is not a race (a remote that refuses, a commit made by hand on local main) is still returned at once. One owning test per case in packages/land/rust/tests/land.rs.

# Notes

Found by the reality check of plan 261224-0747-branch-land-retry-already-delivered. Discussion ds-xapbzwteij settled that these refusals stay out of row p-vy7ovg75de. The refusal codes are shared by races and real faults, so a fix must tell them apart first.
