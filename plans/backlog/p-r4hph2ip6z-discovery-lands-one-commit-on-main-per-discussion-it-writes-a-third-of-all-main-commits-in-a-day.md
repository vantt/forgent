---
id: p-r4hph2ip6z
title: Discovery lands one commit on main per discussion it writes, a third of all main commits in a day
status: proposed
area: supervision
workType: task
created: 2026-12-24
createdBy: supervisor:fgos-rh6e@fg-server
---

# Why

In the 24 hours to 2026-12-25 05:00 (+07) main took 616 commits and 203 of them were `docs(discovery): discussion of <row>`, over 172 rows, 31 of which landed more than once. Every commit on main makes other lands wait or rerun, and the rule writes-to-main asks for one land at a checkpoint, not one per step. The hour from 04:00 raised main-notes-outrun-code with 15 discussion rounds in 27 commits.

# Done when

Discussions written by discovery reach main in batches, so an hour with many discoveries adds a few commits instead of one per discussion; a discussion that is written again before its batch lands reaches main once; and the planner or shaper that follows still finds its discussion without a longer wait than today's keeper tick.

# Notes

Counted with git log origin/main --since='24 hours ago', subjects starting docs(discovery). `fgos backlog checkpoint` already batches rendered files and may be the door to reuse; not checked. Related: p-cqzv55d2w6 (two machines discover the same row), which may cause some of the repeats; not checked.
