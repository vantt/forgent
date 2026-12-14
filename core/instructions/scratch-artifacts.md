---
id: scratch-artifacts
kind: boundary
owner: core
scope: repo
mode: append
specificity: 10
title: Scratch Artifacts
description: Keep draft scripts, logs, patches and dumps out of the repository root; the Convention rules own the root-file list
lifecycle: live
valid_from: 2026-11-26
related:
  - "[[coding-worktree-safety]]"
---

# Scratch Artifacts

Keep draft scripts, logs, patches and dumps out of the repository root. Use
`.fgos/runtime/tmp/`, falling back to `${TMPDIR:-/tmp}/fgos-work/`.
The `root-file` rules in `packages/convention/contracts/convention.rules.v1.json`
are the single root-file list; `.githooks/pre-commit` asks the Convention host
about each new root file and refuses one the rules do not admit, including in
linked worktrees, and refuses it when no host can judge it. A legitimate root
addition requires a `root-file` rule in a separate commit, landed on main and
carried by the activated release before the addition.
The hook runs only when wired via `npm run setup:hooks`; `fgos doctor` checks
that wiring with `main-checkout-hook-wired`. `MERGE_HEAD` skips the root
guard, and the `.fgos` deletion and worker guards accept only a staged entry
equal to the merge parent's where that parent changed it since the merge base;
no other data-loss guard is skipped.
