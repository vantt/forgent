---
id: p-5t2dc4k7va
title: A new component-authority model field cannot land in one step
status: proposed
priority: P2
area: component-authority
created: 2026-12-02
createdBy: lead:fgos-2eme@fg-server2
---

# Why

The pre-commit rule-unit gate and the land regenerate step (build:skills, instruction projections) run the context engine on the activated host, whose model parser refuses any component field it does not know. A change that adds a model field and also stages a rule unit is refused until a release carrying the new parser is activated. This was hit by plan 261201-1206 phase 10 with the field `decisions` (event c9d7b89caa095269).

# Done when

A change that adds a component-authority model field and edits a rule unit lands in one branch without a manual release activation in between, or the two-step order is written as the standing procedure in the component-authority spec.

# Notes

Reproduce: fgos internal context-engine check --protocol 1 --paths core/instructions/design-principles.md with root set to a worktree whose components.yaml carries a new field.
