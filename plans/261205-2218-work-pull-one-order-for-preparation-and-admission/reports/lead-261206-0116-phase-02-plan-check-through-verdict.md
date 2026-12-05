# Phase 2: plan contract check through the verdict (lead report)

The phase is done in two branches:

- **Branch `.../p02`** (`69574a8841` then `fef3a37b1e`) holds the whole phase.
- **Branch `.../p02a`** (`effd675516`) holds only its Rust and fixture half. That half is byte-identical to `fef3a37b1e`
  for `apps/fgos/src/wiring/resource_check.rs`, `packages/supervision/rust/tests/portfolio_verdict.rs` and
  `packages/supervision/rust/tests/fixtures/portfolio/**`.

## Why the phase lands in two steps

`scripts/plan-contract-check.mjs` calls the host through `resolveHostBin()`, which resolves the activated release
(`src/util/host-bin.mjs`). When this was written, the activated host answered `resource-check --portfolio` with
`unknown flag` (exit 4). If the script half lands before a release carrying phase 1 and the done-phase fix is
activated, every plan-v1 check fails "cannot judge": the pre-commit plan gate, the land gate, and every plan-file
commit on main.

The phase therefore lands in this order:

1. The Rust half (`p02a`) lands. It needs no new host.
2. The supervisor releases and activates main with phases 1 and 2a.
3. The script and skill half (`p02`, merged with main) lands. This step is parked on the supervisor's release.

## Review

The reviewer reported 4 blocking and 7 non-blocking findings.

**Accepted and fixed in `fef3a37b1e`:**

- **B1.** Done and withdrawn phases were judged again. `units_of_plan` now makes them read-only nodes. The footprint
  was widened for `apps/fgos/src/wiring/resource_check.rs` (criterion 4).
- **B3.** The shared fixture was only a mocked answer. It is now real plan directories under
  `packages/supervision/rust/tests/fixtures/portfolio/`, used by both the cargo test and the node test, and the node
  side runs the real working-tree host.
- **N1.** `footprint-entry-invalid` fails only ready and running plans, never drafts.
- **N2.** The hand-written `blockedBy` check is deleted.
- **N3.** Dead unwrap code is removed.
- **N4.** `plan-contract.md` §4 wording is fixed, and the skills were rebuilt.

**Accepted, handled outside the code:**

- **B2.** The activated host does not know `--portfolio`. This is handled by the split above.
- **B4.** The retired tests' new owners are listed below, because the commit body carries only the subject line.

**Rejected or noted, no change:**

- N5: a cost, not a defect.
- N6: same as the old legacy behaviour.
- N7: an accepted narrowing; `--root` must be named `plans`.

### Retired tests and their owners

| Retired node test | Owner now |
|---|---|
| same-wave overlapping footprints | `a_bad_plan_is_rejected_naming_the_pairs_the_shared_paths_and_the_finding_codes` (`apps/fgos/src/wiring/resource_check.rs`) |
| done-phase exemption | `a_done_phase_claims_nothing_so_two_ready_phases_beside_it_do_not_collide_with_it` (same file) |
| phase in a later wave than its dependency | `declared_layers_valid_judges_order_and_completeness_and_is_vacuous_without_layers` (`packages/resource-referee/rust/tests/referee.rs`) |
| two globs in one directory | `two_globs_meet_when_some_path_can_match_both` (`packages/write-scope/src/lib.rs`) |
| write-scope drop (entry-too-long, scope-too-large) | `claims_declared_flags_per_item_limits_and_still_evaluates_the_rest` (referee.rs) and `live_claim_admission_uses_the_units_evaluation_and_never_accepts_incomplete_claims` (resource_check.rs) |
| footprint cell star and backtick unwrap | `the_reader_keeps_every_star_in_a_footprint_cell` (`packages/supervision/rust/tests/portfolio.rs`) |
| non-canonical entry refused at ready | `a_ready_plan_with_an_invalid_footprint_entry_rejects_by_name` (`tests/portfolio_verdict.rs`); the draft scoping is owned by the node test "an invalid footprint entry fails a ready or running plan only, never a draft" |
| cross-plan overlap warning | `two_active_plans_sharing_a_path_are_reported_as_a_collision` (`tests/portfolio_verdict.rs`), plus the node test "--plan asks the referee about that plan alone..." |
| pair scan cap | `facts_not_truncated_blocks_whatever_the_policy_says` (referee.rs) and `colliding_pairs_truncate_at_the_caps_in_deterministic_order` (write-scope) |

## Proof (lead, outside the sandbox)

| Check | Result |
|---|---|
| `p02` | `cargo test -p fgos resource_check` 22 passed; `--test portfolio_verdict` 10 passed; `node --test test/scripts/plan-contract-check.test.mjs` 54 passed; `cargo fmt --all --check` clean |
| `p02a` | the same two cargo suites, 22 and 10 passed; fmt clean |

## Recheck

An independent recheck confirmed B1, B3, N1-N4 fixed and found all 11 owner tests present. The real-host node case
ran in about 133 ms with `FGOS_HOST_BIN` unset; it gets the host from the script's own staging. Cosmetic notes,
deferred:

- B1's test title says "ready phases" although its rows are `draft`.
- Phase units use `claims: None` while plan units use an empty list.

## Landed

- The Rust half landed as `febabdb3f3`.
- The supervisor activated a release from main `cf478a1d0b` at 03:02. The activated host then answered
  `resource-check --portfolio` with a verdict.
- `p02` was merged with main (`3445a32cad`, no conflicts). In the merged branch, `plan-contract-check.test.mjs` passed
  54/54 and `plan-contract-check.mjs --plan` printed ok.
- Release check `c-478676`: `cargo test --workspace` was green. `npm test` passed 6669 with 1 failure,
  `closing-block.test.mjs:155`, the known main failure `p-5dp7ira76a`.
- The script half landed as `e30b0cb5cd`, and its worktree was removed.
