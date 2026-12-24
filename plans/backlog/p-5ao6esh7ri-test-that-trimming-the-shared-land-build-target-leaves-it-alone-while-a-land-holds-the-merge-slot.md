---
id: p-5ao6esh7ri
title: Test that trimming the shared land build target leaves it alone while a land holds the merge slot
status: proposed
area: supervision
workType: task
created: 2026-12-24
createdBy: shaper:fgos-j7u5@fg-server2
---

# Why

trim_land_target (apps/fgos/src/wiring/worktree.rs:383) takes the trunk merge slot without waiting through hold_land_slot (:318), so it never deletes build outputs under a land in flight. No test drives that path: a search of the Rust, JS and TS sources found the answer 'kept: land in progress' only in the code and in one JSON fixture (apps/fgos/src/wiring/supervision.rs:8197). If the slot were dropped, no test would fail.

# Done when

One test holds the merge slot of the trunk, runs a verb that trims (worktree targets or a keeper run) with an over-budget land target, and proves the answer is 'kept: land in progress' and the files are still there; after the slot is released the same run trims. The test sits in the file that owns this behaviour.

# Notes

Low priority. Found by the recheck in discussion ds-pxomhxf66s (section 3 row 3); the owner chose a separate row on 2026-12-24. Replaces the trim point of p-w3ix3kxwki, whose slot 0 no longer exists. Near proofs to extend: a_keeper_run_beside_a_land_holding_the_merge_slot_leaves_main_and_raises_no_event and a_keeper_run_below_the_disk_floor_trims_an_idle_head_target_over_its_budget in apps/fgos/tests/supervision_verbs.rs.
