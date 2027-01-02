---
id: p-ssgqqhpsah
title: The keeper runs a requested release itself, so no supervisor head has to start it and wait for it
status: proposed
area: supervision
workType: task
created: 2026-12-26
createdBy: agent:claude-5ifu@fg-server2
---

# Why

Today a release is raised on the supervision queue, an LLM supervisor wakes, runs it and stays open about 40 minutes because done is refused while it runs. Measured 2026-12-26; the owner's supervisor lead was also called about 9 times in four days to push releases. Owner, 2026-12-26: the keeper does everything deterministic and the supervisor is only for stuck cases.

# Done when

A release starts only when somebody requested it (never on a mere new commit, because it takes the machine): the keeper tick starts it as its own process when a request is unserved, main is ahead of the released commit, no release or land is running and that commit has not already failed. Requests made during a run coalesce into one following run. Success or nothing new is silent; busy retries later; a real failure raises one event with ticket and code for the supervisor. The supervisor no longer runs releases or waits for them. Owning tests for each.

# Notes

Reuse the scheduler, release::run and raise_tending_failure. Fix together with p-p5bxw6kxfy (main moving during a run rolls a passing release back) and check p-7ucuarysia.
