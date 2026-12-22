---
id: p-jw2i5v4ee5
title: "Release blocked: node test \"every shape list has vector rows on its true and its false side\" is red"
status: wontfix
statusC: dropped
area: release
workType: task
created: 2026-12-21
createdBy: supervisor:fgos-gorj@fg-server2
---

# Why

fgos release run ticket c-2823465-1797877341760 ended checks-failed on 2026-12-22 with this one node test failing, so no release can ship until it is green or shown to be stale-trunk red.

# Done when

The node suite (fgos coding test run --only node) passes on main and a fgos release run answers released or nothing-new.

# Notes

Log: .fgos/runtime/head-tickets/supervisor-forgent/c-2823465-1797877341760.log. The main checkout is behind origin because catch-up is refused by a dirty plans/discussions/ds-5o4n4rmclt-watcher-keeper-boundary-and-cleanup/DISCUSSION.md that matches origin (q-a7igjvxse2 defaulted). Check on origin/main first.
