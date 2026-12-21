---
id: p-kh3wz44afb
title: A confined head can add a line to the platform board log, which session write refuses as request-too-large
status: done
statusC: done
priority: P2
area: supervision
workType: task
parent: p-hfcsr32zyt
goal: p-xhbbdcvpct
ceiling: execute
created: 2026-12-18
createdBy: supervisor:fgos-gctj@fg-server2
---

# Why

The supervisor closes every done plan with one board line in plans/261017-1313-fgos-platform-program-board/log.md. That file is 1.5 MB and only grows, and from a confined seat fgos session write refuses it request-too-large with empty detail (two wakes on 2026-12-18, friction session-write-request-too-large). The board line for plan 261218-0042-authority-violations-to-zero cannot be landed.

# Done when

A confined supervisor can add one line to the board log through a door, and the refusal, when one remains, names the limit it hit.

# Notes

Options: an append/prepend form of session write, a request cap the board log fits, or a board log split by period. Owner picks if it needs a new mechanism (RUL104 (better, not bigger)).
