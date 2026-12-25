---
id: p-5efmajkoov
title: A light fgos call costs about 0.18 CPU seconds, and the scheduler pulse pays it for every project every minute
status: proposed
area: scheduler
workType: task
created: 2026-12-24
createdBy: shaper:fgos-bpbk@fg-server2
---

# Why

Measured on fg-server2 on 2026-12-24 with the activated release: `fgos scheduler jobs` takes 0.18 to 0.19 s wall, 0.16 s user and 0.02 s system, three runs and one more. The pulse of each project is such a call every 60 s, before any job it starts. Estimate, not measured: 20 projects make about 3.6 CPU seconds a minute, 6 % of one core, while doing nothing. fgosd (ds-dewrrfsb7k) itself is budgeted under 0.1 %, so this call is the real idle cost.

# Done when

1. A profile names where the time goes (release verification, config load, process start, other). 2. A pulse with no job due costs at most 0.03 CPU seconds on fg-server2, or the closing report says with numbers why not. 3. No check that protects release integrity is dropped without the owner's answer.

# Notes

Found while shaping ds-dewrrfsb7k (round 26); not part of the fgosd plan. The pulse itself was not timed, only `scheduler jobs`, which reads the same table. The target of 0.03 s is a proposal.
