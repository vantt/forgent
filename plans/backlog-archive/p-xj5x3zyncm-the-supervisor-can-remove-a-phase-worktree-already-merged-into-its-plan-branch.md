---
id: p-xj5x3zyncm
title: The supervisor can remove a phase worktree already merged into its plan branch
status: done
statusC: done
priority: P2
area: supervision
workType: task
parent: p-fs3fn3enlo
created: 2026-12-16
createdBy: supervisor:fgos-6jgd@fg-server2
---

# Why

The ready-plan rule has the supervisor remove superseded worktrees whose tip is on main or on the branch that replaced them, but the head permission table lets it pass only --delivered-to main. Merged phase worktrees therefore keep their disk until the whole plan lands, and the lead's request for removal cannot be met.

# Done when

The supervisor removes a clean phase worktree contained in its plan branch before the plan lands, and is still refused for one whose tip is in neither main nor the plan branch; or the rule text is changed to say main only.

# Notes

Seen 2026-12-16 on plan 261216-1927: argv-not-allowed, '--delivered-to takes one of main'. The row is in packages/session-host/contracts/head-permissions.v1.json. Friction signature lead-worktree-remove-not-granted.
