---
id: p-jad2fnogoq
title: "Flaky test: the fast-lane plan test sees a third fast-lane call succeed where it expects row-already-planned"
status: done
statusC: done
area: supervision
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-pjz6@fg-server
---

# Why

apps/fgos/tests/supervision_verbs.rs, test fast_lane_lands_one_plan_commit_and_starts_one_lead_and_at_the_cap_writes_the_plan_ready, fails at times on its last assertion: the repeated `supervisor fast-lane <first row>` call exits 0 instead of being refused row-already-planned. It was red in closing gates c-528995 and c-588363 of plan 261222-1138-value-facts-intake-discover and in c-212302 of plan 261222-1321-free-agent-slots-per-machine, and green on reruns. The gate compares with the branch point once, so an intermittent red is labelled introduced and noNewRed is false: it can stop the closing gate of any plan.

# Done when

The cause of the accepted third call is named and fixed: either fast_lane resumes a running plan whose lead is alive but not seen, and that is corrected, or the scene lets its stub lead end, and the scene keeps it alive. The test keeps its row-already-planned assertion and passes 20 runs in a row under load.

# Notes

Suspected, not proven: fast_lane::resumable (packages/supervision/rust/src/fast_lane.rs) treats a running plan as an orphan when lead_alive answers false for the stub lead, so the call resumes the plan. Reported by the lead of plan 261222-1138-value-facts-intake-discover on 2026-12-23. Near relative in the same file, also about a lead the scene leaves not live: p-o6vzj27iuv. The second flaky test in that report, two_adds_of_one_idea_at_once, already has row p-ln6kvsltgm.
Gate c-24578-1798097094994 (2026-12-24, plan 261224-0717, tip 8e9b13134a) was red on this test and green in the branch-point rerun: the third fast-lane call exited 0 (supervision_verbs.rs:1314).
