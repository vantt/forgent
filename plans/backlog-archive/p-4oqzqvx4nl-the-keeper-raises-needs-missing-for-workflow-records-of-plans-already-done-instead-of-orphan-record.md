---
id: p-4oqzqvx4nl
title: The keeper raises needs-missing for workflow records of plans already done, instead of orphan-record
status: done
statusC: done
area: supervision
workType: task
parent: p-7ow6cecyge
created: 2026-12-21
createdBy: supervisor:fgos-exd6@fg-server
---

# Why

On 2026-12-21 06:30:43Z the keeper raised 18 needs-judgement needs-missing events at once for coding/deliver step records of four runs (wf-run-1797750761936, -1797771013707, -1797776491563, -1797826369914) whose plans are done and whose worktree bindings are unbound, plus one round-cap for an October shaping run (wf-run-1792588557887). Each costs a supervisor wake a judgement that has only one answer.

# Done when

A workflow step record whose plan or item is done, withdrawn or closed is decided orphan-record (or held silently), not needs-missing; a keeper test covers a done plan's leftover deliver record.

# Notes

Decision code: packages/supervision/rust/src/keeper.rs:227-253 (item_closed decides orphan-record; a done plan's deliver record apparently does not set it). Supervisor events 16871dea05b41ba5 and 18 siblings, all handled as stale on 2026-12-21.
