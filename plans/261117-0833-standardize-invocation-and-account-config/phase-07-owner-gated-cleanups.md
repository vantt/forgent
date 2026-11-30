---
phase: 7
title: "fg-server2 global cleanup: redundant invocation lists and provider shells"
status: ready
capability: execute
---

# Phase 7: fg-server2 global cleanup

Rewritten 2026-11-29 from the earlier "Owner-gated cleanups" phase. Its old step 1 (mucdong
quarantine) moved to phase 12, its global-description step is already done (F12: fg-server2's global
config carries no agent executor description), its project-description step is phase 10, and its
`runner.executor` part is phase 11. What stays is D4 (owner, 2026-11-17: unset the global lists once
every activated workspace runs the new standard) and the empty `runner.providers` shells (D3).
Allowed by q-w6mxu4h26o (A): these writes, on fg-server2 only, with a backup first.

## Inputs

- `plans/discussions/ds-wa4uh5fx2k-invocation-account-config-revalidate/DISCUSSION.md` §3 F8, F10, §7 task-machine-cleanup
- `decisions.md` D3, D4 in this plan directory
- `~/.fgos/config.yaml` on fg-server2 (`runner.providers` near line 344; `runner.executors.claude|gemini.invocations`)

## Files it may write

- `~/.fgos/config.yaml` on fg-server2, only through the argvs below
- the backup under `.fgos/runtime/tmp/invocation-cleanup/` (untracked)
- `plans/261117-0833-standardize-invocation-and-account-config/reports/phase-07-fg-server2-cleanup.md`

## Steps

1. Confirm the machine: `fgos identity machine` answers `fg-server2-jdp2bv`; on another machine, stop
   and record it for phase 13.
2. Confirm D4's condition again: every `~/projects/*/.fgos/installation/activation.json` names a
   release that ships the current standard (F10 found only `forgent` and `doors-audit-fixture`).
3. Baseline, no writes: `fgos config check --json` (save the finding codes and paths), and `fgos
   dispatch explain --for <cap>` for `review`, `code:implement`, `code:review`, `code:test`, `advise`
   (save executor and invocation of each).
4. Back up: copy `~/.fgos/config.yaml` to `.fgos/runtime/tmp/invocation-cleanup/config.yaml.<UTC
   stamp>` in the main checkout and record its sha256 in the report. If the lead's sandbox cannot
   write there, raise `fgos supervisor raise --kind coordination-chore` naming the copy, and wait for
   it before step 5.
5. `fgos config unset runner.executors.claude.invocations --global --acknowledge-comment-loss --reason "equals the standard"`
6. `fgos config unset runner.executors.gemini.invocations --global --acknowledge-comment-loss --reason "equals the standard"`
7. `fgos doctor --fix --only config-remove-empty-provider-accounts` (cleans empty `accounts` keys in
   `~/.fgos/private/accounts.yaml` only), then `fgos config unset runner.providers --global
   --acknowledge-comment-loss --reason "empty retired provider shells"` for the `{}` provider shells left in
   `~/.fgos/config.yaml`, which the doctor fix does not read.
8. Re-run step 3's reads. Each binding must equal the baseline. On any difference, restore the backup
   (copy it back), re-run `fgos config check`, and record the difference in the report instead of
   going on.

## Verify

`fgos config check --json` has no `config-redundant-value` on either invocations path and no finding
under `runner.providers`; `grep -n "^  providers:" ~/.fgos/config.yaml` prints nothing; the five
`explain` bindings equal the baseline and each names a generic invocation (`-bwrap` where confined).
The report lists before/after for each.

## Rollback

Copy the step-4 backup back over `~/.fgos/config.yaml`, then `fgos config check`.
