---
id: p-gxfoxmsdxn
title: Decide and fix herdr admin-lane loop relaunch guard (merge/retro/cleanup)
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Third of tsk-40g's three defects, split out because unlike the other two it has no repo-derivable fix direction -- it needs a real product-behavior decision first. main.rs:623-625 gates the merge/retro/cleanup admin-lane loop launchers on registry.has_labeled_pane("fgos-auto-merge"/"-retro"/"-cleanup"), but grep across the whole repo (excluding target/node_modules) finds zero writers of those exact label strings anywhere in production code -- the only real pane-label writer (plugins/fgOS/skills/terminal/rename.sh) writes task-id-shaped labels, never these fixed slot titles, and layout.rs:461 is a herdr tab rename, not a pane rename. The guard is permanently false-ish (has_labeled_pane always returns false in practice), so once a toggle (autoMerge/autoRetro/autoCleanup) is flipped on, its loop relaunches every poll tick. OPEN QUESTION (why this is its own item, not folded into the sibling fix): src/state/worker-slots.mjs's own documented D9 decision states the admin lane deliberately has NO engine-tracked occupancy ("the admin lane never claims a work item at all... nothing here to count") -- so the same engine-truth pattern used to fix auto-discover (discovery_worker_alive) cannot be replicated here structurally, not just as an implementation detail. And docs/history/orchestrator-worker-slots/DISCUSSION.md's Round 6-8 arc, which explicitly resolved 'how do we know a worker is done' for the EXECUTION lane (hard state transitions only, no heuristics/labels), never covers a long-running ADMIN loop's relaunch-after-natural-exit question. The only D2-consistent shape identified (never read a label to decide) is an adapter-local one-shot 'already launched this toggle-on period' latch, mirroring the sibling item's pending_discover_pane fix -- but that changes real operator-visible behavior: a merge-loop that naturally exits (pool empty, a normal frequent event per /fgOS:merge-loop's own stop rules) would, under a one-shot latch, never auto-relaunch until a person manually flips the toggle off and back on. Whether that is the intended behavior for these toggles, versus an auto-relaunch-on-natural-exit design, cannot be answered from repo evidence alone. See docs/history/herdr-cockpit-pane-guard-reuse-and-boot-window/RESEARCH.md and plan.md for the full evidence trail (worker-slots.mjs:39-59, DISCUSSION.md D2/D9 and Round 6-8).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-4ry
old status: blocked
kind: bug
deps: none
refs: none
