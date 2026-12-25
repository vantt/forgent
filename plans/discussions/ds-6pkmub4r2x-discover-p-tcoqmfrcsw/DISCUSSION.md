---
id: ds-6pkmub4r2x
title: "Discovery: git-addon-stage test helper builds into the shared default Cargo target when no per-worktree target is set"
status: settled
source:
  - p-tcoqmfrcsw
created: 2026-12-24
case: wf-run-1798113852945-2c022579
---

# Discovery: git-addon-stage test helper builds into the shared default Cargo target when no per-worktree target is set

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> ensureGitAddon and ensureHostBin in scripts/lib/git-addon-stage.mjs take CARGO_TARGET_DIR from the inherited env with no ownership check, so a session-wide shared default is built into. The fix is local to that helper. A literal 'inside the worktree only' rule would break the release check, confined seats and heads, which deliberately set a target outside the worktree they run in.

## 4. Quyết định đã chốt

**D1**

> Scope is the git-addon-stage helper (both build paths, ensureGitAddon and ensureHostBin); the check belongs at one shared point that both use.

**D2**

> With CARGO_TARGET_DIR unset the helper keeps building into <worktree>/target.

**D3**

> Accept a target that is inside the caller's worktree or that fgOS itself assigns to the run (release, seat and land targets under the main checkout's .fgos/runtime, lane and head targets under <project>-worktrees); refuse any other inherited value with a message naming CARGO_TARGET_DIR. This reads 'owned by the caller's worktree' as including fgOS-assigned targets, because refusing them would break existing gates. Planning picks the mechanism that recognises them.

**D4**

> An existing proof that an arbitrary external CARGO_TARGET_DIR is honoured (test/distribution/native-addon.test.mjs:35-101) must be changed to match the new rule, in the file that owns this behaviour.

## Hand-off

**Outcome (the item as written)**

> git-addon-stage test helper builds into the shared default Cargo target when no per-worktree target is set
> 
> 
> # Why
> 
> During plan 261218-2353 phase 9 a test run in a linked worktree inherited the session default CARGO_TARGET_DIR, and scripts/lib/git-addon-stage.mjs started cargo build -p fgos -p fgos-coding in the machine-wide shared target, which belongs to other sessions. It only added build output, but a test should not write into a build folder it does not own.
> 
> # Done when
> 
> The helper builds only into a target directory owned by the caller's worktree or refuses with a message naming the variable to set, and a test proves it.
> 
> # Notes
> 
> Found by the phase 9 implementer; no damage observed.

**Verify command**

> node scripts/run-tests.mjs test/distribution/native-addon.test.mjs test/distribution/git-addon-if-stale.test.mjs

**Evidence**

> scripts/lib/git-addon-stage.mjs:164 - ensureGitAddon resolves env.CARGO_TARGET_DIR, else <cwd>/target, with no ownership check
> scripts/lib/git-addon-stage.mjs:403 - ensureHostBin does the same
> scripts/lib/git-addon-stage.mjs:417 - cargo build -p fgos -p fgos-coding, the command the item reports
> docs/platform/run-supervisor/spec.md:204 - release checks set CARGO_TARGET_DIR to <main checkout>/.fgos/runtime/release/cargo-target
> packages/execution/engine/src/confinement/policy/resolver.rs:517-564 - a confined writing seat is given the shared seat target
> packages/execution/engine/src/confinement/policy/resolver.rs:664-729 - a head is given <project>-worktrees/targets/head-<key>
> test/distribution/native-addon.test.mjs:64-72 - existing proof that an external CARGO_TARGET_DIR is honoured

Source: p-tcoqmfrcsw

discussion: settled
