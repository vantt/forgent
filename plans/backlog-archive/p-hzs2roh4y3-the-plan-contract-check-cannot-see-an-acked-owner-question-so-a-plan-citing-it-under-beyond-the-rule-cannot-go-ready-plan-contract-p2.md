---
id: p-hzs2roh4y3
title: The plan contract check cannot see an acked owner question, so a plan citing it under Beyond the rule cannot go ready (plan-contract, P2)
status: done
statusC: done
priority: P2
area: unplaced
parent: p-u6geosaqa2
mergedInto: p-kit5nmwfch
created: 2026-12-01
createdBy: planner:fgos-qx7x@fg-server2
---

# Why

scripts/plan-contract-check.mjs QUESTIONS.read calls `fgos questions list --acked --json`, but `fgos questions list` has no --acked flag (valid: --all, --answered, --dir, --json); the error is swallowed, and --answered omits questions already acked. On 2026-12-01 q-tsonah3u7m (answer A, acked 04:07) was reported 'unknown to the question store' while planning 261201-1157-one-release-gate-per-machine-and-no-leftover-checkouts.

# Done when

The check reads answered and acked questions through a flag the host accepts (or --all filtered by state), a failed read is reported instead of swallowed, and one test in test/scripts/plan-contract-check.test.mjs shows an acked question counts as answered.

# Notes

Found by the planner of ds-mqxkeqf44j. Workaround used: the plan recorded the approval as prose under 'None.'
