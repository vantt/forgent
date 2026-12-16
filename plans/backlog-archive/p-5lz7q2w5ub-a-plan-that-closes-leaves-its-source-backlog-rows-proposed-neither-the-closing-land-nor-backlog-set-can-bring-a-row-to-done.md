---
id: p-5lz7q2w5ub
title: "A plan that closes leaves its source backlog rows proposed: neither the closing land nor backlog set can bring a row to done"
status: done
statusC: done
priority: P1
area: supervision
workType: task
created: 2026-12-15
createdBy: supervisor:fgos-i24y@fg-server2
---

# Why

Plans 261215-1907-fast-p-35tyozig4z (closing land c6866b6982) and 261215-1738-fast-p-ul4fzg7m7f (closing land 7ef090b1cc) are done on main, but their source rows p-35tyozig4z and p-ul4fzg7m7f still read status backlog (proposed) in the store. The closing land succeeded and reported no refusal. `fgos backlog set p-35tyozig4z --status done` is refused: transition-not-allowed condition=null from=backlog to=done. The status table has no edge from backlog to done; the only open path goes through awaiting-approval and delivered, which would record an approval nobody gave. A finished row therefore stays in the ready and order views and can be picked again, and a person has to read the plan to learn it is finished.

# Done when

- A land that turns a plan done brings every source row of that plan not listed under keepOpen to done in the store, from status backlog and from todo, with the plan named as the reason, or refuses the land naming the row; it never succeeds silently with the row open.
- The two rows p-35tyozig4z and p-ul4fzg7m7f read done.
- The other rows still open under a done plan are each closed or confirmed open on purpose.

# Notes

Code read on 2026-12-15: checkpoint_close_items in apps/fgos/src/wiring/session_write_publish.rs dry-runs a set to done and its comment says a refusal stops the land; why the two lands passed was not established. Edges: transitions in packages/work-item/contracts/work-item-vocabulary.v2.json.
A scan of done plans with a source row not done and not under keepOpen found 21 plan-row pairs, among them p-pjc36yau3r, p-w26qcthj37, p-lkankv25yz, p-jeiiqpugwc, p-pe3zvyr3sk and p-w5meuxhkgy; some may be open on purpose.
Related: p-onhoywwudh (a close that marked a wrong row done). Seen by supervisor-forgent, queue event c3bbb4c163b0d181.

Planner input, 2026-12-15 20:05: the fast lane withdrew plan 261215-1953-fast-p-5lz7q2w5ub (`fast-lane-not-small`), because the fix needs a way to `done` in the guarded contract packages/work-item/contracts/work-item-vocabulary.v2.json. No worktree was created and no code was written, so there is nothing to reuse but the finding.
Read plans/261215-1953-fast-p-5lz7q2w5ub/reports/lead-261215-1959-fast-lane-escalated.md first. It explains why the two lands passed (the close check reads `plan.md` before the checkpoint renders `done` into it), what the full path has to change, why both parts must ship together, and lists the 20 rows still open under a done plan. The cause comes from reading code and commits; it was not reproduced in a test.
