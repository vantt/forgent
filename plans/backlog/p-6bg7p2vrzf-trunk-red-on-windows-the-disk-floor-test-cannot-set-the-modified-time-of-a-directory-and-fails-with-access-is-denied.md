---
id: p-6bg7p2vrzf
title: "Trunk red on Windows: the disk floor test cannot set the modified time of a directory and fails with Access is denied"
status: proposed
area: cleanup
workType: bug
created: 2026-12-28
createdBy: agent:claude-onxd@fg-server2
---

# Why

CI run 52205909243 on main 5095216e7a, cross-os (windows-latest) cargo test: packages/distribution/rust/tests/targets.rs:772 targets::a_floor_is_judged_and_trimmed_on_the_filesystem_holding_each_directory_oldest_idle_first panics with PermissionDenied. The built() helper opens directories with std::fs::File::open to call set_modified, which Windows refuses for a directory. The test came with d6905174cc.

# Done when

The test passes in the Windows cargo job of CI.

# Notes

Separate from p-mkne6kdoh2 (job-keeper does not open borrowed jobs), which still fails 73 cases in the same job.
