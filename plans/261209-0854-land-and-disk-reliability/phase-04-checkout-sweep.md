# Phase 4: The checkout sweep names its failure and removes a settled checkout

Capability: `code:implement`. Row: `p-y36wy2jlhv`. Acceptance criteria 6 and 7. Wave 1.

## Inputs

- `apps/fgos/src/wiring/supervision.rs`: `fn sweep_check_checkouts` (line 2141): `report.errors.first()` becomes the bare
  `Err("reap-failed")`; the sweep list at line 2086 names the step `check-checkouts`, and the event reads
  `disk-sweep failed: check-checkouts-reap-failed`.
- `packages/run-supervisor/rust/src/head_request.rs`: `ReapReport` (line 2837; `errors` already holds
  `"<path>: <why>"` strings), `reap_release_checkouts`, `reap_root` (matching tickets to `release-check-*` checkouts,
  `removable` rule, `recorded_tip` or `checkout_head_tip`), `remove_check_checkout`
  (`fgos worktree remove <path> --delivered-to <tip> --discard-ignored --json`), `log_reap_report`.
- The case of the row: checkout `release-check-c-1307704-1796705507728` (clean, detached) of ticket
  `c-1307704-1796705507728`, settled `failed` / `check-not-run`; the sweep overlapped a running release.
- `apps/fgos/tests/supervision_verbs.rs` (the tick-sweep proof around line 440 builds worktrees, a head target and a
  dead candidate); `packages/run-supervisor/rust/tests/head_request.rs` (existing reaper tests).
- Related, already done: `p-2pv5c5o25g` (gate reaper); it does not cover this path.

## Footprint

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`,
`packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`,
`changelog.d/261209-0854-land-and-disk-reliability-checkout-sweep.md`. The last two run files are written only if the
reproduction in step 2 puts the cause in the reaper.

## Steps

1. Run `fgos dispatch decide --for impact-analysis --json`; `impact` upstream on `sweep_check_checkouts`,
   `reap_root`; `rg` callers.
2. Reproduce before fixing. In `apps/fgos/tests/supervision_verbs.rs`, build the row's state: a release ticket settled
   `failed` with result `check-not-run` and no `result.tip`, its clean detached `release-check-<id>` checkout, and a
   second ticket `running` with a live runner (the overlapping release). Title:
   `a_clean_release_check_checkout_of_a_settled_ticket_is_removed_by_one_sweep_while_another_release_runs`. If it
   fails, the failure names the cause; fix it where it is (`reap_root` conditions, the tip fallback, the removal
   door's refusal) and move the proof to `head_request.rs` if the cause is a reaper rule. If it passes, the 14:50 UTC
   failure was a cause the reason hid: criterion 7 is then met by that test and the diagnosis rests on step 3's
   reason text, recorded in the closing report (the row's own note says the overlap is unproven).
3. Failing test for the reason, in the same file:
   `a_disk_sweep_reap_failure_names_the_checkout_and_the_refusal_in_its_reason`. Arrange a checkout the removal door
   refuses (a dirty or unregistered checkout of a settled ticket); assert the sweep's failure string and the event
   reason contain the checkout path and the refusal text, not only `reap-failed`. Why no existing test proves it: the
   existing sweep test asserts removal, not the failure text.
4. Fix `sweep_check_checkouts`: return `Err(format!("reap-failed: {}", first))` for the first error and the count of
   the rest (`+N more`); reuse the strings `ReapReport.errors` already carries, no new type. Keep the step name
   `check-checkouts` so the event kind is stable. If a long path or refusal could exceed the event-reason bound,
   truncate at the event door's existing limit (`rg` the limit; do not add one).
5. Changelog fragment, `- Fixed:` bullet.

## Verify

`cargo test -p fgos --test supervision_verbs` (and `-p fgos-run-supervisor --test head_request` if touched), then
`cargo fmt --all --check`. Pass condition: the two new tests pass; the existing sweep test stays green.

## Rollback

`git revert` the commit. Nothing outside the worktree is touched.
