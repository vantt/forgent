---
id: p-3xq25pxnbk
title: Split the session-rotation launcher part out of rotate.mjs
status: done
priority: P3
area: session-rotation
created: 2026-12-02
createdBy: lead:fgos-3mwn@fg-server2
---

# Why

session-rotation keeps files whose code mixes rule logic with file, process or native work; such a file breaks a layering rule at any value, so the rule stays report-only for it (owner answer q-rvwbfgqkyh A).

# Done when

src/session-rotation/rotate.mjs no longer needs its ring launcher exception and the reports show no violation in session-rotation paths.

# Notes

Files listed under session-rotation in plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md.

Done by plan 261203-0800-tier-2-git-terminal-rotation-one-door phase 7, landed at ae4a82feb2 (2026-12-03).
