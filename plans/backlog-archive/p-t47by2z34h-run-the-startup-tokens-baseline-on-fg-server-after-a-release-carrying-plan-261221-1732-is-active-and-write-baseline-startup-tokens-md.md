---
id: p-t47by2z34h
title: Run the startup-tokens baseline on fg-server after a release carrying plan 261221-1732 is active, and write baseline-startup-tokens.md
status: done
statusC: done
area: observe
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

Plan 261221-1732-startup-tokens-first-turn-metric (ds-43hlqp2ymv, step 1 of goal p-y7lompzyli) is on main and its definition answers on a worktree (17 sessions seen from a cage), but acceptance criterion 4 can only be proved on the activated release: the kind is embedded in the host binary, only the supervisor persona may run `metrics query` (lead and coach answer ask), and a head cage sees neither ~/.claude/projects nor the main checkout's run directories. Without this run the goal has no baseline to re-measure later steps against.

# Done when

After a release carrying the plan is active on fg-server, the supervisor runs `fgos metrics query --def core/coach/observe/definitions/startup-tokens.v1.query.json --json` and writes plans/261221-1732-startup-tokens-first-turn-metric/reports/baseline-startup-tokens.md with, per persona, the sample size, the cached/uncached split, the composed estimate (composed bytes / 4, marked estimated) and the remainder per match group, plus the count of records per match rule (ref, session, nearest, none). If `plain` shows 0 sessions while ~/.claude/projects holds transcripts of this project, the owner runs the same argv once with `! fgos metrics query ...` and the report says so.

# Notes

Owner: supervisor. Source: closing report plans/261221-1732-startup-tokens-first-turn-metric/reports/closing-report.md, criterion 4 [core][live-proof: supervisor]. Other agent CLIs (Codex, omp, pi, agy) are the existing row p-by7livlrl6, not this one. Goal p-y7lompzyli.
