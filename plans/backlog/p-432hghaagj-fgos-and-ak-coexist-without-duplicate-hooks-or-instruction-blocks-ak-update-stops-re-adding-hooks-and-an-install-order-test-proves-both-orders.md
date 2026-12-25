---
id: p-432hghaagj
title: "fgOS and `ak` coexist without duplicate hooks or instruction blocks: `ak update` stops re-adding hooks and an install-order test proves both orders"
status: proposed
priority: P2
area: packaging-distribution
source:
  - discussion:ds-xv3yks3w6f
goal: p-n536gu4to3
ceiling: execute
created: 2026-12-09
createdBy: lead:fgos-lti6@fg-server2
---

# Why

fgOS's side landed: doctor row `agent-hooks-not-duplicated` finds duplicate hook entries and its fix removes only fgOS's own copies; the ownership rule is in `docs/platform/coexistence/spec.md` (7c07c30ccc, b2931f3c34). Still open: `ak update --target claude-code` re-appends its hooks (two ak-owned duplicates sit in tracked `.claude/settings.json`: `secret-output-guardrail.cjs` and `simplify-gate.cjs` under UserPromptSubmit), instruction blocks are loaded twice, and no test installs fgOS and `ak` in either order.

# Done when

After `ak update` each hook is registered once per event; `fgos doctor` also reports instruction blocks loaded twice; one test installs fgOS then `ak` and `ak` then fgOS and finds no duplicate and no overwritten entry. The `ak` side is outside this repository and needs the owner or the ak maintainers.

# Notes

Plan 261205-1709-stabilize-install-and-other-projects closed on 2026-12-09 (main ba98ffe526, gate c-23790-1796780005420 green); the land door set every row in the plan's source to done, so this row carries the part of p-bssnrehp7e and p-7eb9e65b that is still open.
