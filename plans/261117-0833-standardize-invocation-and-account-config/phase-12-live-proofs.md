---
phase: 12
title: "Live proofs: mucdong at a low tier, its quarantine, agy writer"
status: ready
capability: code:test
---

# Phase 12: Live proofs

Every criterion here is `debt-ok` (5 and 6). Quota budget: at most 3 probe or writer runs on gemini
accounts in total (q-w6mxu4h26o, A). Order: the harness probe first, the direct probe only if a
quarantine is present, the writer run with what is left. A run the budget does not cover is named
debt in the phase-13 report.

## Inputs

- phase-08 "Applied" and "Risks" (the `gemini-lite` pool, cell `@gemini-lite` at low tiers)
- F6 and F13 of the discussion; phase-02 (agy args; permissions solved by `--settings`)
- `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md` RUL79 (probe-account legs, `--record`)
- `core/config-standard/runner.yaml`, the `agy-cli-bwrap` invocation

## Files it may write

- `plans/261117-0833-standardize-invocation-and-account-config/reports/phase-12-live-proofs.md`
- only if step 4 fails without the flag: `core/config-standard/runner.yaml`,
  `packages/seat-binding/contracts/seat-binding.golden.v1.json`, `test/fixtures/committed-config.yaml`,
  `test/runner/execution/bind-committed-config.test.mjs`

## Steps

1. No quota: `fgos dispatch explain --for <a low-tier gemini capability>` shows `gemini` then
   `@gemini-lite` (mucdong) in the candidates; a flagship cell shows only the `gemini` pool.
2. Quota 1: `fgos dispatch probe-account --provider gemini --account mucdong --leg harness`. Record
   outcome, model and `modelSource` (it must be a low-tier model) and verdict.
3. If the harness row is `quarantined` (or `fgos dispatch inspect` shows a manual mucdong
   quarantine): quota 2, `fgos dispatch probe-account --provider gemini --account mucdong --leg direct
   --record`; an `ok` direct row lifts the lock through `recordAccountProbe`. Never edit `state.json`.
   Re-run step 1.
4. Writer check (quota 2 or 3): in a linked worktree created with `fgos worktree create`, run `fgos
   run "<append one line to a named scratch file>" --provider gemini --capability execute --writes
   <that file> --worktree <worktree>`. Here `--provider gemini` names the object under test, not a
   routing choice. Pass: the runner commits the edit. If agy refuses because the directory is not a
   project, add `--new-project` to the standard's `agy-cli-bwrap` args (global inherits since phase 7),
   update the golden and committed-config fixture, extend the owning test in
   `bind-committed-config.test.mjs` with the flag assertion, and rerun only if budget remains.

## Verify

The report holds each run's outcome line. Criterion 5 passes on a harness `ok` at a low-tier model
(and, if step 3 ran, the quarantine gone in `fgos dispatch inspect`); criterion 6 passes on a
committed writer edit. Anything not reached is written as debt with its reason.

## Rollback

Repo edits: revert the phase's merge commit. A recorded probe is history in the audit log and is not
reverted.
