---
id: p-d6wynl7pgu
title: "The land's reverse load judges only the rendered files its own branch writes: a both-sides field in another plan's file never refuses an unrelated land"
status: dropped
statusC: dropped
priority: P1
area: supervision
workType: task
created: 2026-12-15
createdBy: agent:claude-fhao@fg-server
---

# Why

Plan 261201-1240-land-judges-only-what-it-writes (done) made a land count as dirty scope only the paths its own diff writes, but the reverse load at the land's door-files step still compares every rendered file on the target with the store. On 2026-12-15 plan 261213-0816-narrow-test-evidence had phase 6 changed in the file (ready to running, carried by the convention-second-wave merge 1f19ffd0d0) and in the store (parked, by its lead at 03:07Z). From then every land that carried no plan or discussion ref (plan/drop-wf-files among them) was refused land-question-ref-missing, and main took no commit for over 48 minutes: one plan's disagreement stopped every other land.

# Done when

A land whose diff does not write a rendered file never files or needs a question for that file: the both-sides question is asked by the land that writes the file (or by the plan's own next land), and a branch with no plan ref lands while another plan's field is in dispute. One owning test proves it at the reverse-load layer.

# Notes

Owner raised it 2026-12-15 ("land chỉ kiểm tra việc của nó"). Extends the principle of plan 261201-1240-land-judges-only-what-it-writes to the reverse load in apps/fgos/src/wiring/session_write_publish.rs (land-question-ref-missing). Supervisor help raised as 9b703b48022bc248.
