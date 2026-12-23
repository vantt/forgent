---
id: p-rpukmgbse6
title: fgos plan-branch-push from a confined lead resolves FGOS_HEAD_CWD (main checkout) and refuses every push
status: proposed
area: git
workType: task
created: 2026-12-23
createdBy: agent:shell-capz@fg-server2
---

# Why

plan-branch-push-resolves-main-checkout (2 unsettled) and plan-branch-push-from-main-checkout (1 unsettled, all 3 on 2026-12-23 across plans 261222-1720, 261223-0017, 261223-0703): head_request.rs:5224 passes FGOS_HEAD_CWD as the head's own cwd (always the main checkout on refs/heads/main for a lead), and apps/fgos/src/wiring/plan_branch_push.rs:54-73 reads FGOS_HEAD_CWD while refusing any positional argument. Meanwhile core/skills/fgos-lead/SKILL.md:112 and domains/coding/AGENTS.md:28 require leads to run fgos plan-branch-push, so every lead call fails with 'refs/heads/main is not a plan branch'. Goal: Ship Faster - core/instructions/product-priority-order.md:21.

# Done when

A confined lead running fgos plan-branch-push can push its own <plan slug>/plan branch (either by resolving the lead's bound plan worktree or accepting a scoped plan worktree path checked against the lead's role), without allowing arbitrary branch pushes; an owning test proves a confined lead forwards and pushes its <slug>/plan branch while non-plan branches remain refused.

# Notes

Friction signatures: plan-branch-push-resolves-main-checkout, plan-branch-push-from-main-checkout. Evidence: apps/fgos/src/wiring/plan_branch_push.rs:54-99, packages/run-supervisor/rust/src/head_request.rs:5224, core/skills/fgos-lead/SKILL.md:112. Opened by coach run 2026-12-23.
