---
id: p-ch3ylgdvwj
title: "Trunk red is detected and owned: a trunk verifier runs after code lands, and a red GitHub CI run on main is raised instead of staying silent"
status: proposed
priority: P1
area: supervision
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-15
createdBy: agent:claude-fhao@fg-server
---

# Why

Owner decision 2026-12-15: tests leave the land door first (speed), and trunk detection follows as named work so it is not forgotten. Today nobody detects trunk red systematically: every GitHub CI run on main from 2026-12-14 17:28Z through 2026-12-15 04:43Z failed (more than 12 hours) and no component reads CI results (supervisor and watcher do not); the Windows build break was found by chance. Once the land door stops running tests under its slot, two individually green branches can make main red with no gate to catch it.

# Done when

After a land that touches code, a verifier outside the land slot runs the affected tests on the new main tip (once per batch of lands), names the landed commit and plan or branch that turned it red, and raises it to the supervisor with that owner; a failed GitHub CI run on main is raised the same way; no auto-revert (owner default A, revisit when attribution is measured).

# Notes

Follow-up of plans/reports/brainstorm-261215-1137-core-domain-responsibility-land.md (approach A: tests leave the land slot, overlap check under the slot). Owned by the coding domain; docs and marketing lands never trigger it.

Archon evidence (2026-12-24; Archon landed.yaml, remaining.yaml, landgate.yaml of archon-software-factory; see plans/reports/research-261224-1305-six-structural-differences-archon-vs-fgos.md and plans/reports/research-261224-1208-archon-refresh-vs-fgos.md):
Archon runs a check after every merge (landed, observes: true, so it never moves the item): it reads the checks of the newest finished run on the landing branch at a commit that contains the merge (the merge commit, or a later push when CI replaced the run), and ends clear, broken_here, broken_before, unclear, waiting, not_landed or none. It merges, reverts and writes nothing itself.
- broken_here (this change broke the branch): the fix becomes an item of its own, `<key>-fix-<n>`, recorded as depending on the landed item, and a binding orders it.
- broken_before or unclear (the branch is red and it is not this change's failure, or whose it is cannot be told): the branch gets a repair issue labelled factory-repair, unless one is open already, ordered with priority; while the branch is red the land stage lands nothing else (fgOS does NOT copy this part: D-ADR0086 (done means others can rely on it) lets a plan land when it adds no new red against the branch point).
- waiting (CI still running at the commit): the check leaves a wait and the engine starts it again when the checks settle, so no agent polls CI.
- Opening the repair fails: an ask whose answer `fix` orders the fix, `dismiss` leaves it.
- Each failure is classed whose: this_change, earlier, flake or unknown; the result carries would nothing|fix_forward|roll_back|report|ask|wait.
Two things this row may take that it does not say yet: (1) when the verifier names the landed commit and plan that turned main red, the follow-up is a backlog item that depends on that plan, not only a supervisor event, so the red has a row with an owner (fgos supervisor raise --kind coordination-help already routes trunk red to the secretary; see ready-plan-runs-unattended); (2) wait for CI by an event on settle, not by polling. Also Archon `remaining` (after a merge, is the item's work done, or does its source issue still hold work for it: done, a next change named, or something remains that nobody planned, which asks) matches L9 (run, merge and durable are different); not checked whether fgOS asks this after a merge.
Where fgOS is already ahead: origin of each red check against the branch point (Origin introduced|inherited|environment|incomplete, noNewRed, commit 71007a5782, p-fitrhijwu5). No auto-revert, as this row already says.
Unverified: which run record names the landed commit after a batch of lands; whether GitHub CI results are readable from the host without a credential.
