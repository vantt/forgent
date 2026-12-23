---
id: p-xd35fscbfy
title: fgos backlog checkpoint from a confined supervisor head times out with no detail and lands nothing
status: wontfix
statusC: dropped
area: supervision
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-o4l7@fg-server2
---

# Why

On fg-server2 on 2026-12-23 the supervisor head ran fgos backlog checkpoint four times (about 04:08Z, 04:10Z, 05:03Z and 05:50Z), the last one on the release of 58f2aaf500. Each call answered verb-timeout with an empty detail and landed nothing, so plan statuses and row facts stay unrendered on main. The last checkpoint commit on main is da86a9c7f5 from 02:45Z.

# Done when

A checkpoint started from a confined head either lands or answers a ticket or refusal that names the step it was in, and a test covers the slow case.

# Notes

The cause is not known. Machine load was between 10 and 54 on 24 cores. Seen beside it: fgos supervisor plans and fgos session list answer reply-too-large for the same head.
