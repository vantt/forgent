---
id: p-jrp477tz4r
title: Two private atomic file writers (tmp file then rename) have no shared door and no door row
status: dropped
statusC: dropped
priority: P3
area: component-authority
workType: task
created: 2026-12-12
createdBy: agent:claude-xuge@fg-server
---

# Why

F0 phase 01 of program 261114-2051 (report plans/261114-2051-rust-verb-migration-program/reports/phase-261114-2230-f0-p01-manifest-guard.md, 'Debt note for the one-door-debt plan') handed two private atomic writers to plan 261114-2215-one-door-debt, which closed without placing them. On main 46698287b9 they are still there: writeAtomic in scripts/export-command-selectors.mjs:373 and the exported writeFileAtomic in src/runner/dispatch/provider-credential-renewal.mjs:130, which src/runner/dispatch/confinement/cleanup.mjs also imports (lines 14, 107, 201). No door row under packages/component-authority/model/doors/ names atomic writes, so a further copy would pass every guard. Atomic writes are a shared primitive that design principle 2 places in the lowest layer that needs it.

# Done when

Either one shared atomic-write door exists in the lowest layer that needs it and both copies call it, with a door row that fails on a new private copy; or a door row records both copies as debt with their reason and a retiredBy naming the phase of 261124-1026-harden-next-round that removes them.

# Notes

Found while closing program 261114-2051 (red-team finding, 2026-12-13). The renewal module is tier-5 Node; harden-next-round's acceptance that no Node logic is left would remove it eventually, but nothing guards against a new copy meanwhile.
