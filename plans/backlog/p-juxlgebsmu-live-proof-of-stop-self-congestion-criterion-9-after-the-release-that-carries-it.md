---
id: p-juxlgebsmu
title: Live proof of stop-self-congestion criterion 9 after the release that carries it
status: proposed
priority: P1
area: supervision
workType: task
goal: p-o63guh5vrp
ceiling: execute
created: 2026-12-14
createdBy: supervisor:fgos-pqyk@fg-server2
---

# Why

Named follow-up of plan 261213-0816-stop-self-congestion: criterion 9 is [core][live-proof: supervisor] and can only be measured on an activated release carrying the plan.

# Done when

On the activated release: a burst of 20 cold read verbs leaves at most 1 `events sync --opportunistic` 3 s after; a cold `fgos backlog query ready` runs under 1 s and a cold `fgos questions list` under 2 s with no heavy job running; 24 h after activation `find .git/fgos/git/compacted -name 'remote-*' -mmin +1440 | wc -l` reads 0; a head's /tmp is on disk. Results recorded in the plan's reports.

# Notes

Owner of the measurement: supervisor. Full measure list: plans/261213-0816-stop-self-congestion/reports/closing-report.md, Named follow-ups.
