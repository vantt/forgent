---
contract: plan-v1
title: "A watcher tick that errs names its problem in its log line"
status: draft
priority: P1
blockedBy: []
source:
  - p-mxd3twqmkt
footprint:
  - plans/261222-1146-watcher-tick-errors-name-their-problem/**
  - packages/observe/rust/src/friction.rs
  - packages/supervision/rust/src/watcher.rs
  - packages/supervision/rust/tests/watcher.rs
  - apps/fgos/src/wiring/supervision.rs
  - changelog.d/261222-1146-watcher-tick-log-names-problem.md
created: 2026-12-22
---

# A watcher tick that errs names its problem in its log line

Row `p-mxd3twqmkt`. The tick record already carries `fgos.watcher.problem` (commit 4a90ed9255, plan 261220-1401 phase 02); the one place still blind was the scheduler's `detect.log` line, `watcher tick: error (active)`. The line now ends `: <problem>`, one line, credential patterns masked, capped at 300 characters. Detection, actions and `defaultAction` are untouched.

## Acceptance criteria

1. [core] An error tick's log line names its problem on one masked, capped line; a clean tick's line is unchanged (`cargo test -p fgos-supervision --test all watcher`).
2. [debt-ok] The cause of the error spike is identified in `reports/` (diagnosis); the fix is its own row.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `TickReport::problem_line`, `friction::redact_credentials` | `supervision`, `observe` | reuses the friction redactor (one door); no new mechanism |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| phase-01 | Log line names the problem | | packages/supervision/rust/src/watcher.rs, packages/supervision/rust/tests/watcher.rs, packages/observe/rust/src/friction.rs, apps/fgos/src/wiring/supervision.rs | 1 | draft |
