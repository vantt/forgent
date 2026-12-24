---
id: p-b77xionw2a
title: The git gate scan skips a starting process whose working directory is inside the workspace
status: proposed
area: holder-lock
workType: task
discoveredFrom: p-tihkmihglu
created: 2026-12-24
createdBy: lead:fgos-ihyv@fg-server2
---

# Why

In workspace-only mode a process with an empty argv (forked, not yet running its program) and a readable cwd inside the workspace is put in the scan's processes list, not in its unreadable list (packages/holder-lock/rust/src/route.rs, the hit branch of quiesce scan). validate_predecessor_scan then skips it because runs_fgos of an empty argv is false (packages/distribution/rust/src/git_gate.rs), so it is neither refused nor judged again. An fgOS writer starting at that instant can be missed, and init, upgrade or repair is admitted beside it.

# Done when

A process with an empty argv and a working directory inside the workspace is judged again after the bounded wait that already exists for a starting process outside it, still refuses if its argv never appears, and a test proves it.

# Notes

Found by the plan check of plans/261224-1247-fast-p-tihkmihglu (run unit-run-1798092821836-f2624d4f) and confirmed by the lead by reading the code; not reproduced live. This is a missed refusal, the opposite of p-tihkmihglu, which is about a false refusal. Existing repeat: settle_starting_processes, added by f9e70d6a3d.
