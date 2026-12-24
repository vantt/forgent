---
id: p-uakc3mczcz
title: "No head can settle a unit run whose driver was killed: the request socket refuses fgos run --resume, so its reservation blocks the phase until the owner acts"
status: proposed
area: session-host
workType: task
created: 2026-12-24
createdBy: supervisor:fgos-ydst@fg-server
---

# Why

On 2026-12-24 unit-run-1798086664729-e5325680 lost its driver to the two-hour ticket limit (p-2ciqn723ca). Every seat had finished, but reservation rsv-my12dhya-834e725b stayed live and the lead's next writing run was refused writes-overlap. fgos can-i answers allow for the supervisor's fgos run --resume, yet the socket refuses it with flag-not-forwarded:--resume, for the lead and the supervisor alike. A person had to be asked for one mechanical command.

# Done when

A unit run with no live driver and no live seat is settled, and its reservation released, without the owner; and fgos can-i gives the same answer as the socket for run --resume.

# Notes

The refusal text is built in apps/fgos/src/routing.rs (flag-not-forwarded). fgos dispatch reconcile states that it never recovers a run. Owner question: q-bzehuuqls3. Related: p-2ciqn723ca, p-bmevpqizvw.
