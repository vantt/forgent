---
id: p-6g4ooxy2yq
title: "Release check red: the fsync door row breaks after the Event Store and durable-file Windows commits"
status: done
statusC: done
priority: P1
area: durable-file
workType: task
mergedInto: p-elyifnn2my
created: 2026-12-20
createdBy: supervisor:fgos-75yf@fg-server2
---

# Why

Release ticket c-2759099-1797773907134 on trunk 3f1fb58bdd (2026-12-20) failed node test "every door row holds: patterns appear only in allowed or debt files, and no entry is stale": the row [fsync a file or directory from Rust] flags packages/durable-file/rust/src/beneath_windows.rs:170 as doing the job outside its door, and its entry packages/event-store/rust/src/identity.rs no longer matches (stale). Both files changed in 7f08e30288 and e8356f6d20 (Windows durable-file and Event Store). Releases are held while trunk is red.

# Done when

The door row is correct for both files (the Windows fsync goes through the door or is listed as allowed or debt, and the stale entry is dropped), and the door-row test passes in fgos release check.

# Notes

Same release run also failed the sync controller-death test (already p-jt6lp4ce7f) and the fgos --help --json fgos:dev test, which exited with no status after 67 s (likely a build timeout under load, not confirmed). Supervisor help event d082c5e98b5b6e18.
