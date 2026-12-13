---
id: p-hljnm3eaah
title: Flip executors.agy-herdr from -p (headless) to -i (interactive) + wire interactiveMode…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Flip executors.agy-herdr from -p (headless) to -i (interactive) + wire interactiveMode {exitCommand: /exit} so fgos-coding-implement's default dispatch uses the real-TTY pane mechanism built in tsk-10j. Direct main-checkout commit (ADR0020, same pattern as tsk-2ii), already landed at 1ffc61a0 (cherry-picked after an unrelated concurrent session's git reset --hard on main wiped the original commit 6c5538cb and this item's own event history -- original item id lost, this is a re-submission of the same already-verified work). Verified: npm test scoped (dispatch.test.mjs + herdr-spawn-adapter.test.mjs, 357/357 pass) and one real live dispatch (node src/runner/dispatch.mjs execute agy-herdr) confirming agy's real interactive TUI banner appears in the herdr pane, exit code 0, pane auto-closes (paneId confirmed gone from pane list afterward).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4zi
old status: blocked
kind: feature
deps: none
refs: none
