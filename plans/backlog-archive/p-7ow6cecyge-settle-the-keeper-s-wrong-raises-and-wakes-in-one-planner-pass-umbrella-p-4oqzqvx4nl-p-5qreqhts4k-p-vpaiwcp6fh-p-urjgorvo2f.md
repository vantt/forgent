---
id: p-7ow6cecyge
title: "Settle the keeper's wrong raises and wakes in one planner pass (umbrella: p-4oqzqvx4nl, p-5qreqhts4k, p-vpaiwcp6fh, p-urjgorvo2f)"
status: done
statusC: done
area: supervision
workType: task
notBefore: 2026-12-23T03:25:00Z
waitingOn: owner:supervisor
created: 2026-12-22
createdBy: agent:claude-bdc4@fg-server
---

# Why

The keeper raises needs-missing for records that are not missing anything (workflow records of plans already done, a coding/discover record with no needs, leftover steps of a fast-lane case run whose plan is done or withdrawn) and wakes a supervisor with round-cap for a workflow run that failed days ago. Each is a false wake or a false event on work the keeper can decide on its own, which is what goal C1 (p-emxdvcabfq) measures: a 7-day false-wake share under 10% and no need raised that is not missing. Asked by the owner on 2026-12-22 to group these into one plan and drive it.

# Done when

The keeper raises none of the four wrong events: no needs-missing for a record of a done or withdrawn plan or for a record that carries no needs (a settled orphan record is reported as orphan-record or closed by a keeper rule), and no round-cap wake for a workflow run that failed before the supervisor could act on it. Each cause has one owning proof at the lowest layer that can observe it. The four child rows close through the plan.

# Notes

Children: p-4oqzqvx4nl, p-5qreqhts4k, p-vpaiwcp6fh, p-urjgorvo2f; related goal row p-emxdvcabfq. Sequencing: the 24-hour wake measure of plan 261219-2355-measure-supervisor-wakes-true-false is open from 2026-12-22 03:25Z to 2026-12-23 03:25Z, and any change to which events the keeper raises or wakes on would contaminate it, so no code of this plan lands on main before the window closes; plan and prove in the worktree meanwhile. Do not include p-rnutttikxh (watcher default action none) unless the planner finds it shares the same code path; if it does, say so and ask once. Keep the plan draft until the owner or the supervisor lifts it.
