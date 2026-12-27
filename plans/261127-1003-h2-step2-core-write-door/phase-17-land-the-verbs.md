---
phase: 17
title: "Land the verbs and get them released, with nothing switched on"
status: draft
dependencies: [8, 9, 10, 11, 12, 13, 15, 16]
---

# Phase 17: land the verbs, nothing switched on

Main's hook serves every worktree, and it calls the activated release. So the verbs must be in that release before the hook, the rules and the
procedure name them.

## Inputs

- The merged plan branch; `plan.md`, Split.

## Footprint

The row of phase 17 in `plan.md`.

## Steps

1. Check that nothing on the branch tells an agent to use `fgos doc ticket` or `fgos doc check` yet: `.githooks/pre-commit`, `AGENTS.md`, `core/skills`
   and `core/instructions` do not name them, and `scripts/doc-health.mjs` still has its callers.
2. Merge `main`, regenerate, run the closing gate, land the plan branch.
3. Ask for a release that carries it, active on each machine that runs heads (`plan.md`, Host steps), and wait for it.

## Verify

```bash
rg -n 'fgos doc (ticket|check)' .githooks AGENTS.md core/skills core/instructions
npm run fgos:dev -- doc check --all
fgos coding verify --base main --worktree <path>
```

Pass: `rg` finds nothing, and the closing gate answers `passed`.

## Rollback

Revert the land. The verbs are new and nobody calls them. The rename and the grant come back with the next release.
