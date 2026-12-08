---
id: p-lqjyc7umub
title: "Semantic runner-config refusals carry no `config-*` code except retired pattern keys, so the dispatch hook allows a call the config refuses (runner/dispatch, priority medium; needs an owner decision before work; source: `plans/261115-2328-execution-read-door/reports/phase-261117-1351-erd-p01-executor-model.md`, backlog candidate 1)"
status: done
priority: P2
area: execution-core
created: 2026-11-21
---

# Why

`fgos dispatch decide` refuses a project config that breaks, for example, a `prefer` target, but the dispatch hook allows the guarded call.

# Done when

Owner decides whether every semantic refusal carries a `config-*` code and blocks the hook; then each such refusal carries its code and the hook and `decide` agree.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Plan 261205-1653 (2026-12-07): landed in 58d082812c; a runner config refusal with no code carries config-runner-invalid and the dispatch hook blocks it.
