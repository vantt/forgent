---
id: p-lnlk35xagy
title: A unit verify waits silently behind another plan's test run on the machine-wide full-suite lock
status: done
statusC: done
area: runner
workType: task
created: 2026-12-26
createdBy: agent:claude-onxd@fg-server2
---

# Why

Trial lead of plan 261226-1015, 2026-12-26: phase 1 code was committed at 22:36 and both checkers closed by 22:44, yet the unit stayed running; its verify (fgos coding test run) was waiting on ~/.local/state/fgos/locks/full-suite.lock, held by the verify of plan 261226-1233 (holder pid 2243211, its cargo test running about 29 minutes). Over 18 minutes lost at 22:55, still waiting; no output, ticket or lead pane said so.

# Done when

A unit waiting for the full-suite lock says who holds it and since when in the facts the lead and owner read, and the owner has decided whether a unit verify of affected tests must take the machine-wide full-suite lock at all.

# Notes

Related: the row that names the full-suite build seats in the lock registry (p-uzydb6mpe5), and p-7u5fqv45y5 (a waiting lead shows nothing).
