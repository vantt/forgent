---
id: p-yw7atqb7yl
title: A grok reviewer seat ends its turn while its own background test still runs, so the test is cancelled and the review settles with no report
status: proposed
area: agent-protocol
workType: task
created: 2026-12-25
createdBy: supervisor:fgos-zkbc@fg-server2
---

# Why

The review is lost after minutes of work and the lead must pay for another run. Measured on fg-server2 on 2026-12-25: of 200 xai seats settled in the last 5 days, 11 settled no-report, and 9 of those 11 carry awaitingAsyncWork true near the end of their stdout.log.

# Done when

A seat whose agent ends its turn while its own background command is pending either gets the command's result and goes on to write its report, or never starts such a command; a test shows a seat in that state does not settle as no-report.

# Notes

Example: unit-run-1798207957508-1f20caf9/reviewer/1 (executor xai, model grok-4.5, usage source omp), settled 2026-12-25T14:33:41Z. The model said it was waiting on cargo test results, the turn stopped with isTerminal false, yielded true and awaitingAsyncWork true, then the background jobs were reported as Command cancelled. exitCode was 0 and the result is infra-no-report. Others: unit-run-1798192809343-0aea244a, unit-run-1798189396257-127d5768, unit-run-1798185187237-a3f8fa42, unit-run-1798185184212-7d5f5a0b, all reviewer seats. The cause inside the CLI was not investigated. Different from p-imrvkggfje, which is a codex usage limit read as no-report.
