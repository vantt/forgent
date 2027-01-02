---
id: p-w23yjd7guu
title: "Flaky test two_clones_meet_through_window_refs in allocator_two_machines.rs: red twice, then green on the same commit, cause unknown"
status: proposed
area: supervision
workType: bug
created: 2027-01-02
createdBy: supervisor:fgos-ygzx@fg-server
---

# Why

On 2027-01-02, during the closing host run of plan 261231-1228-backlog-view-off-main on commit 36d72f28c7 (ticket c-116673), the test two_clones_meet_through_window_refs_and_a_snapshot_and_no_event_ref_holds_an_allocation (apps/fgos/tests/allocator_two_machines.rs:959) was red twice. It was green earlier in a unit's cage and green in the next host run on the same commit. The failure message was not kept. A random red here can stop a pre-land verify or a release.

# Done when

The cause of the red is named with evidence (a kept failure message or a reproduction), the test or the code it found is fixed, and repeated runs of the test under parallel host load stay green.

# Notes

First suspect, not verified: the plan's merge changed the fixture two_machines.rs, where World::new now syncs clones a and b through the store instead of checkpoint plus import. Sources: reports/lead-notebook.md (11:44 entry, untracked on fg-server) and reports/closing-270102-1512-backlog-view-off-main.md of that plan. The closing report names this follow-up as row p-yct5h6vfab, but on 2027-01-02 15:29 (+07:00) the record on fg-server answered unknown-item for that id, so this row takes its place.

Correction, 2027-01-02: the duplicate search of `fgos backlog add` does know p-yct5h6vfab ("The two-clone window test of the allocator is red on some host runs and green on others", score 0.955), while `fgos backlog show p-yct5h6vfab` on fg-server still answers unknown-item. Both rows describe the same work. When p-yct5h6vfab can be read again, keep that one and close this row as its duplicate; until then this row is the readable one.
