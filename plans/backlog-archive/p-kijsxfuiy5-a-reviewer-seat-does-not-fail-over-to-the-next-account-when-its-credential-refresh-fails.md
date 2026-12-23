---
id: p-kijsxfuiy5
title: A reviewer seat does not fail over to the next account when its credential refresh fails
status: done
statusC: done
priority: P2
area: runner
workType: task
parent: p-7qit2fi37z
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-19
createdBy: agent:claude-ajue@fg-server2
---

# Why

When the credential refresh for the first account (xai/vantt via omp) fails with probe-failed, the seat dies after about 4 seconds. The system does not move to the next entry of runner.roles.reviewer.prefer (openai, claude, gemini), and running one activity solo counts as a route outside the allowed list. This stopped a fast-lane lead twice in one day (friction recorded as credential-provisioning-no-account-failover). The only way out was a manual re-login or an owner decision.

# Done when

With the first preferred account's credential refresh failing, the seat starts on the next account in the prefer list without owner action, and the failover is visible in the run record. One owning test proves it.

# Notes

Workaround used so far: an independent general-purpose reviewer. Open question for the owner: why xai was placed first in runner.roles.reviewer.prefer.
