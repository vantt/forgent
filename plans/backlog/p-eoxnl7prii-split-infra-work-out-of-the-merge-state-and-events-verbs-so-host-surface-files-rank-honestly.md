---
id: p-eoxnl7prii
title: Split infra work out of the merge, state and events verbs so host-surface files rank honestly
status: proposed
priority: P3
area: host-surface
goal: p-fu4fk62u5v
ceiling: execute
created: 2026-12-02
createdBy: lead:fgos-3mwn@fg-server2
---

# Why

host-surface keeps files whose code mixes rule logic with file, process or native work; such a file breaks a layering rule at any value, so the rule stays report-only for it (owner answer q-rvwbfgqkyh A).

# Done when

src/cli/verb-exit.mjs, src/verbs/events/context.mjs, src/verbs/merge/{approve,catchup,iron-law-level,merge,promote-to-component,reject,review,sync-root}.mjs and src/verbs/state/{edit,move,read,step}.mjs carry their true hexagon value with no held exception, and the hexagon report shows no violation in host-surface paths.

# Notes

Files listed under host-surface in plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md.
