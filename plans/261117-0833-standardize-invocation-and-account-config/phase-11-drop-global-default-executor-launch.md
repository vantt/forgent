---
phase: 11
title: "Drop the global default executor's launch fields on fg-server2"
status: ready
capability: execute
---

# Phase 11: Drop the global default executor's launch fields

fg-server2's `~/.fgos/config.yaml` lines 7-21 declare `runner.executor` with `command: claude` and an
`args` list (F11). After phase 9 lands and is activated, the default is mounted as an invocation; the
global copy only repeats the detected claude template plus an `--allowedTools` list. Allowed by
q-w6mxu4h26o (A), third of the three cleanups.

## Inputs

- phase 9's landed commit on main
- `packages/config/contracts/detected.v1.json` (the claude template that applies once the key is unset; `x-fgos-absent: detected` in `core/config-schema/runner.schema.yaml`)
- the phase-7 backup and report

## Files it may write

- `~/.fgos/config.yaml` on fg-server2, only through the argv below
- `plans/261117-0833-standardize-invocation-and-account-config/reports/phase-11-default-executor-global.md`

## Steps

1. Wait for the supervisor's `fgos release run` of the tree that holds phase 9 (ask it with `fgos
   supervisor raise --kind coordination-chore` naming the commit), and confirm the activation names
   that commit.
2. Baseline: `fgos config check --json`, `fgos dispatch explain --for execute` and the five reads of
   phase 7 step 3. List which capabilities on fg-server2 resolve to the default executor (none
   expected: every agent capability names a family).
3. Take a fresh backup the same way as phase 7 step 4.
4. `fgos config unset --global runner.executor --acknowledge-comment-loss --reason "the default executor is mounted from the detected invocation"`
5. Re-run step 2's reads. The five capability bindings must equal the baseline. `explain --for
   execute` now shows the detected `claude-cli` invocation; record that the `--allowedTools` grants
   of the old global default are gone and which capability, if any, used them. If one did, restore the
   backup and record it for phase 13 as a deviation on criterion 2 instead of going on.

## Verify

`grep -n "^  executor:" ~/.fgos/config.yaml` prints nothing; `fgos config check --json` has no new
finding; the five bindings equal the baseline.

## Rollback

Copy the step-3 backup back over `~/.fgos/config.yaml`, then `fgos config check`.
