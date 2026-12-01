---
id: p-2gucjbaqev
title: "Live fallback for code:implement walks to deepseek/thehive, which dispatch explain marks pool-unusable, and never tries the claude candidate that explain lists next (execution, P1; source: lead of plan 261117-0833, help event 0c22d522ef1ea846, 2026-11-30)"
status: proposed
priority: P1
area: execution-core
created: 2026-11-30
---

# Why

Plan 261117-0833 phase 9 ran a fourth time as `unit-run-1796002866479-9373ed91` (ticket `c-2242-1796002865800`), with prefer `gemini`. Attempts `1` and `1-fb1` (gemini, `agy-cli-bwrap`) were refused before start: `provider-capacity.lease-conflict` on pools `gemini` and `gemini-lite`, because account `gemini/tetnu` is quarantined. Attempt `1-fb2` then bound `deepseek`/`thehive`, compacted and settled with no edits (`exit-11 infra-no-report`). Yet `fgos dispatch explain --for code:implement` marks `thehive` pool-unusable and lists `claude-cli-bwrap` as the next candidate. Claude was never attempted. The live fallback walk and `explain` disagree, so a lead cannot predict where its unit lands. Phase 9 is now parked on owner question q-p7nb2ez35z (a claude override) after failing four times, three of them on deepseek.

# Done when

`bind()`'s live fallback walk and `dispatch explain` derive the candidate order and pool usability from one function. A pool that `explain` marks unusable is never chosen by a live fallback. One owning test fixes a pool as unusable and shows that both explain and a live walk skip it and pick the same next candidate.

# Notes

Run evidence: `.fgos/assignments/unit-run-1796002866479-9373ed91/producer/{1,1-fb1,1-fb2}/runs/01/`. A gemini attempt refused before start also raised `session-no-result`, and its keeper wake failed blank (`p-cufo443yoe`).
