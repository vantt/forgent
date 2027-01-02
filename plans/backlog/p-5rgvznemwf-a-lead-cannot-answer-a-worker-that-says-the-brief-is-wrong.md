---
id: p-5rgvznemwf
title: "A lead cannot answer a worker that says the brief is wrong: fgos run --resume <id> --reason is refused 'run takes one prompt' from a head"
status: proposed
area: run-supervisor
workType: bug
discoveredFrom: p-ixrbglli5o
created: 2027-01-02
createdBy: lead:fgos-ukqt@fg-server
---

# Why

When a worker ends blocked with wrongBrief, the case refuses every further run of that activity with wrong-brief-unanswered and names `fgos run --resume <unitRunId> --reason "<answer>"`. The lead guide (fgos-leading, When a worker says the brief is wrong) names the same command. From a head's cage the request frame refuses it: in apps/fgos/src/routing.rs the `run` frame takes no words only with --abort-sync or --sync. With a prompt the host refuses it, since a resume takes none. So the lead has to open a new worktree and case. Seen 2027-01-02, unit-run-1798902240183-fcc4feaa.

# Done when

From a lead's head `fgos run --resume <unitRunId> --reason "<answer>"` reaches the host and resumes the run as a ticket, only for a unit run of the lead's own plan; a resume with no reason is either allowed on the same terms or refused with a message that says so; a test of the frame covers it.

# Notes

head_relay.rs handles only the abort form of a resume today (exact_keys abortSync, resume, worktree). Check the supervisor's head too.
