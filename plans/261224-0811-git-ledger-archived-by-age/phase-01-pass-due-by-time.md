# Phase 1: Make a pass due by time and give the archive its own budget

Parked: waits for the owner to approve the run frame (8 dispatches, 3 writing); lifts: q-6s55zfvxw6

Capability: code:implement

## Inputs

- `plan.md` of this directory: Acceptance criteria and Design.
- `packages/git/rust/src/wal.rs`: `PassBound`, `Drained`, `Archived`, `compact_finished`, `archive_old_ledger`.
- `packages/git/rust/src/incidents.rs`: `compact_git_journal`, `compact_git_journal_when_crowded`, `HOUSEKEEPING_ABOVE_CHAINS`.
- `apps/fgos/src/wiring/git_housekeeping.rs`, and its caller `tend_disk` in `apps/fgos/src/wiring/supervision.rs` (read only).
- `docs/platform/git/spec.md`: the item that starts `- **Compaction.**`, and section 20.

## Files

- `packages/git/rust/src/wal.rs`
- `packages/git/rust/src/incidents.rs`
- `packages/git/rust/tests/incidents.rs`
- `apps/fgos/src/wiring/git_housekeeping.rs`
- `packages/supervision/rust/observe-kinds.json`
- `packages/git/contracts/mutation-census.v1.json` (generated)
- `docs/platform/git/spec.md`
- `changelog.d/261224-0811-git-ledger-archived-by-age.md` (new)

## Steps

1. **Budgets.** Replace `PassBound.deadline` by `chain_budget` and `ledger_budget`, both `Option<Duration>`, counted from
   the start of `compact_finished` and of `archive_old_ledger`. `UNBOUNDED` has neither. Add `stopped_at_bound` to
   `Archived`, set when the listing stops at the move limit or the budget with entries unvisited. Entries already
   found due are still moved.
2. **Due rule.** Rename `compact_git_journal_when_crowded` to `compact_git_journal_when_due` with an `overdue: bool`
   input: overdue skips the directory count. Keep the answers for no repository and no journal. Leave no old name.
3. **Sweep.** In `git_housekeeping.rs` read the stamp once into: recent (under 5 minutes, no pass), overdue (missing, an
   hour old, dated in the future, or holding `more`), or neither (only crowding makes a pass due). Write `more` when the ledger stopped at its
   bound, else an empty stamp; stamp a failed pass too, and still return its error. `pass_end` is `bound` when either part
   stopped. `fgos.git.trigger` is `overdue` for an overdue pass, else `sweep`; add the value to `observe-kinds.json`.
   Budgets: 20 seconds each.
4. **Tests.** Extend the existing test of the sweep's pass for the new input. Add the two tests that criteria 1 and 2
   name (use `set_modified` for the age, as the two-row test does, and a zero chain budget with one finished chain), and one for
   `stopped_at_bound`. Extend the stamp test with the hour, `more`, a future date and a failed pass. Show that the tests of criteria 1 and 2 fail
   with the old rule and the old shared deadline in place, and quote both results.
5. **Document.** Update the Compaction item and the comments that state the old rule. Add the section 20 entry with the
   table of the plan's Design. Write the changelog fragment (`- Fixed: ...`), naming the new `stoppedAtBound` field of
   `fgos git compact --json`.
6. Run the project's `verify.regenerate.run` (`.fgos/config.yaml`). Never edit the census by hand.

Write no plan id, phase number or finding label in code comments or test names.

## Verify

- `cargo check -p fgos-git --all-targets` and `cargo check -p fgos --all-targets` after an edit; `cargo clippy` on both once at the end.
- `cargo test -p fgos-git` passes, and `cargo test -p fgos --bin fgos git_housekeeping` passes.
- `fgos coding test run --base <branch point>` shows no new red.
- `fgos coding authority check --diff <branch point>` passes.

Two cargo builds that share a target directory cannot run side by side; the authority check can run beside a build.
Tests already red at the branch point are compared by name, never by count.

## At close

The closing report carries the live proofs of criteria 6 and 7: owner supervisor, on fg-server, due 24 hours after the
release that carries this plan is activated. The lead asks the secretary to open their row.

## Rollback

`git revert` of the phase commit.
