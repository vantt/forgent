# Phase 1: Withdraw, refuse and skip a wrong widen

## Inputs

- `plan.md` of this plan: the decisions and criteria 1 to 6.
- `packages/supervision/rust/src/pending.rs`: `PendingStore`, `install_entry`, `clear`.
- `packages/supervision/rust/src/portfolio.rs`: `WidenRefusal`, `text_with_pending`, `fast_lane_not_small`.
- `packages/supervision/rust/src/portfolio_verdict.rs`: `evaluate_units`. `apps/fgos/src/wiring/resource_check.rs`:
  `units_of_plan`, `DEFAULT_POLICY`.
- `apps/fgos/src/wiring/supervision.rs`: `widen_command`, `run_widen`, `path_kind`, `refused`.
- `apps/fgos/src/wiring/backlog_checkpoint.rs`: step 1 of `render`, the `settle` closure of `with_record_port`.
- `apps/fgos/src/wiring/backlog_host.rs`: `hold_write` (call it, do not edit).
- `packages/run-supervisor/rust/src/head_relay.rs`: `widen`. `apps/fgos/src/routing.rs`: `frame_flags` and the
  `supervisor widen` frame.

## Files this phase may write

The phase's footprint in `plan.md`, and nothing else. `packages/git/contracts/mutation-census.v1.json` belongs to phase 3:
do not run the regenerate chain here.

## Steps

1. **Store.** Add `PendingStore::withdraw(plan_dir, phase, paths)`. If any path is not pending in that phase, refuse
   and change nothing. Otherwise, for each entry of the phase that holds a named path, first install a new entry with
   the remaining paths (none when nothing remains), then remove the old file: a crash in between leaves a superset,
   never a lost path. Remove an emptied directory as `clear` does. Extend the `pending_widen_tests` module.
2. **One judge.** Move the phase-unit builder and the default ruleset from `resource_check.rs` into
   `portfolio_verdict.rs` and make `resource-check --plan` use them; its id check and its answers stay as they are. Beside
   them add a function that takes the plan before and after a widen and returns the blocking findings only the second
   one has, worded with the phases and shared paths.
3. **Host function.** In `supervision.rs` put one function around both rules: the fast-lane check that `run_widen`
   holds inline today, and the new judge. `run_widen` calls it. A fast-lane break keeps its code `fast-lane-not-small`;
   the other is `widen-breaks-plan` (exit `precondition`). Nothing is recorded on a refusal.
4. **Withdraw call.** `--withdraw` makes `--criterion` forbidden (`bad-args`); without it `--criterion` stays required.
   The call takes `hold_write` on the main checkout, canonicalizes the paths and calls the store. It does not catch up the
   checkout, read `plan.md` or check the plan status. It answers `{plan, phase, withdrawn, pending, warnings}`, where
   `pending` is true while the plan still has a queued widen. Map `pending-widen-not-found` to `not-found` and
   `lock-busy` to `precondition`.
5. **Checkpoint.** In `render`, apply the widens of a plan one at a time, oldest first, each judged by the function of
   step 3 against the text so far. A breaking one is left out of the text. When the `status` in `plan.md` is `done` or
   `withdrawn` it settles with the applied ones and is reported like a dropped widen; otherwise it is left out of
   `widens`, so `settle` does not clear it, and is named in `warnings` with the withdraw command. A widen whose phase row
   is gone is still dropped as today.
6. **Head route.** Accept `withdraw` in the `widen` relay: the same persona and own-plan checks, no criterion, argv with
   `--withdraw`. Add the flag to the frame in `routing.rs`, to `head-request.v1.json`, and to the manifest and the route
   table (`criterion` leaves the manifest's `required` list, and its description says when it is needed). No permission
   row changes: the prefix `supervisor widen` already covers it.
7. **Proofs.** Extend the owning files, one test per behaviour:
   - `supervision_verbs.rs`: withdraw one of two paths of one entry and read `supervisor footprint`; a path that is not
     pending; a `done` plan; the same-wave refusal.
   - `backlog_checkpoint.rs`: a withdrawn widen is absent from the landed `plan.md`; a breaking widen beside a valid one,
     on an open plan and on a closed fast plan with `.fgos/config.yaml`.
   - `portfolio_verdict.rs`: a finding the plan already had is not reported; a finished phase never collides.
   - `head-request-refusals.v1.json`: a lead on its own plan, a lead on another plan, the supervisor on another plan,
     withdraw with a criterion. The unit test of the frame in `routing.rs` covers the flag.

## Verify

```bash
cargo test -p fgos-supervision
cargo test -p fgos --test supervision_verbs --test backlog_checkpoint
cargo test -p fgos --bin fgos resource_check
cargo test -p fgos --bin fgos routing
cargo test -p fgos-run-supervisor
node --test test/cli/command-registry.test.mjs test/cli/subcommand-flag-drift.test.mjs test/rust-host/command-routes.test.mjs
node scripts/test-affected.mjs run --base withdraw-a-pending-footprint-widen/plan
```

Pass: all green, or red only where the branch point is red too. A red mutation census is expected here and is fixed in
phase 3.

## Rollback

Revert the phase's commits. Pending files written by this code are readable by the old code.
