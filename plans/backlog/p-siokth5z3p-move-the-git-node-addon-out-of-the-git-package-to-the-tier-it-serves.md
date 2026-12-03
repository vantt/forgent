---
id: p-siokth5z3p
title: Move the git node-addon out of the git package to the tier it serves
status: done
priority: P3
area: git
created: 2026-12-02
createdBy: lead:fgos-3mwn@fg-server2
---

# Why

git keeps files whose code mixes rule logic with file, process or native work; such a file breaks a layering rule at any value, so the rule stays report-only for it (owner answer q-rvwbfgqkyh A).

# Done when

packages/git/node-addon/ no longer needs its stack T5-execution and ring dispatcher exceptions (it lives in its own component or the execution seam) and the reports show no violation in git paths.

# Notes

Files listed under git in plans/261127-1247-component-authority-layerings/reports/measure-layerings-after.md.

Done by plan 261203-0800-tier-2-git-terminal-rotation-one-door phase 13, landed at 1a931c5ccc (2026-12-03).
