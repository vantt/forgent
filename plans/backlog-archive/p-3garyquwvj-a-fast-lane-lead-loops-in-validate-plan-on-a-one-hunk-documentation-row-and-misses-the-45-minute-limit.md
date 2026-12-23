---
id: p-3garyquwvj
title: A fast-lane lead loops in validate-plan on a one-hunk documentation row and misses the 45-minute limit
status: done
statusC: done
priority: P2
area: supervision
workType: task
discoveredFrom: p-blfp65bwfp
parent: p-7qit2fi37z
goal: p-emxdvcabfq
ceiling: execute
created: 2026-12-20
createdBy: agent:claude-wzg5@fg-server
---

# Why

Live proof 2026-12-20 (plans/261219-2354-fast-lane-hardening/reports/live-proof-261220.md): row p-stne6udwdg, a one-hunk edit of a how-to, was admitted with a lead. The lead's validate-plan case ran four rounds in 30 minutes. It refused plan-validated three times with receipt-evidence-missing and a reality-gate row match, although both seats returned PASS, because the reviewer's report did not score the six reality-gate dimensions. The lead withdrew the plan; nothing landed. Limits missed: 45 minutes and 2 sessions.

# Done when

A one-hunk row on an unguarded file sent through fgos supervisor fast-lane lands within 45 minutes, 2 sessions and 3 commits, or the fast plan template asks for a validation the one-hunk case can pass; re-measured through the same live proof (p-blfp65bwfp).

# Notes

Discovered from p-blfp65bwfp. Owner: supervisor. Look first at why the reviewer seat's report lacks the reality-gate scores and whether a fast plan needs the full case at all.
