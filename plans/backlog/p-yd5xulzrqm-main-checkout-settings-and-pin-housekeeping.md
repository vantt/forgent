---
id: p-yd5xulzrqm
title: "Main checkout housekeeping: move the permissions.allow block of tracked .claude/settings.json into ignored settings.local.json, then restore .fgos/distribution.json to main's version (owner, housekeeping)"
status: proposed
priority: P2
area: main-checkout
created: 2026-11-29
---

# Why

The main checkout carries two dirty tracked files (.claude/settings.json, .fgos/distribution.json); a dirty tracked file in main refuses other heads' lands (rule writes-to-main). No door runs these steps; it is the owner's shell.

# Done when

In the main checkout: the permissions.allow entries live in .claude/settings.local.json, and after the active release is the new one, git restore .claude/settings.json .fgos/distribution.json leaves both clean.

# Notes

Named debt of plan 261129-0800-landing-load-dirty-main; source: plans/261129-0800-landing-load-dirty-main/reports/lead-261129-1545-landing-load-closing.md.
