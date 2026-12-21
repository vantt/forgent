---
id: p-pyzphtk4ru
title: The periodic review still settles blocked on the claude seat after p-k264v7n6an closed, and ran every minute on 2026-12-11
status: done
statusC: done
priority: P1
area: supervision
workType: task
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-11
createdBy: supervisor:fgos-7jes@fg-server2
---

# Why

On 2026-12-11 08:45-08:54Z the adhoc independent periodic review (capability review, claude/sonnet seat) started 8 times, about once a minute, and every run settled blocked in about 20 s: each fgos read verb (events --help, supervisor queue/plans --json, workflow records --json) was refused "This command requires approval" (e.g. .fgos/assignments/unit-run-1796979277581-17bcf522/producer/1/runs/01/result.json). p-k264v7n6an is marked done, but its claude-seat half is not fixed, and the cadence was minutes, not hourly. The runs stopped only after watcher actions.review-due was tuned to none, which sits uncommitted in the main checkout's .fgos/config.yaml.

# Done when

A periodic review Unit on the claude seat reads fgos events, supervisor plans/queue and workflow records and settles pass, it starts at most at its configured cadence, and review-due is set back to start-review in committed config.

# Notes

Follows p-k264v7n6an (done) and p-vxklimatrs (done). Events 4080d0370a64572a and 9ab2fe22152bda80 were handled by the supervisor on 2026-12-11. The second was a passing plan-261125-2137 worker, which is not this cause.
