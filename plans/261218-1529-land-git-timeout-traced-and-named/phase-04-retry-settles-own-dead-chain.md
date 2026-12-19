# Phase 4: A land or checkpoint retry settles its own dead run's chain

Capability: `code:implement`.

## Inputs

- `plan.md` of this plan: the checkpoint facts (rows on `backlog_checkpoint.rs`, `borrow-deadline` and the
  same-writer retry), criterion 5, Risks ("Settling the caller's own chain too early").
- `docs/platform/git/spec.md`: the recovery rules around lines 199 and 203 (the 2026-12-01 dead-writer rule) and the
  decision-history entry around line 1173.
- `packages/git/rust/src/land.rs`: the settling loop of the catch-up (`catch_up_main_checkout_settling`, around
  1700-1760), where a blocker whose `chain_writer == writer` returns the refusal.
- `packages/git/rust/src/incidents.rs`: `writer_proven_dead` and `settle_pending_chain` (around 939-973); a chain of
  the caller's own writer is settled with direct authority there, as `fgos git recover` does.
- `packages/git/rust/src/wal.rs`: `writer_process_dead` (the recorded-process judge).
- `packages/git/rust/tests/land_push_catch_up.rs`: `catch_up_settles_a_pending_land_of_a_writer_proven_dead_and_lands`
  and `catch_up_keeps_refusing_a_pending_land_of_a_writer_not_proven_dead` (the owning proofs, and the
  `leave_pending_land` helper); `packages/git/rust/tests/incidents.rs` `set_writer_process` (how a test records a
  dead or live writer process).
- Friction class `checkpoint-git-timeout-leaves-pending-chain` (`fgos friction list`, 2026-12-18).

## Footprint

- `packages/git/rust/src/land.rs`
- `packages/git/rust/tests/land_push_catch_up.rs`
- `docs/platform/git/spec.md`

## Steps

1. Run impact analysis on `catch_up_main_checkout_settling` and `settle_pending_chain` (`fgos dispatch decide --for
   impact-analysis --json` decides the posture) and note the callers (the land, the checkpoint through
   `land_paths_held`).
2. Write the failing cases first, extending the two owning tests (no new test file): a pending Land chain left by the
   caller's own writer whose recorded process is dead (`set_writer_process` with a pid that never runs; copy the
   helper into the test's support if it lives only in `incidents.rs`) is settled and the catch-up lands; the same
   chain whose recorded process is the live test process still refuses `resource-recovery-required` and keeps its
   pins. Record the red line.
3. In the settling loop, let a blocker of the caller's own writer through when `wal::writer_process_dead` judges its
   recorded process dead (Identity is not asked: the caller is that writer and is alive); every other condition stays
   (the destination ref, the slot rule, one settle per blocker). The settle goes through `settle_pending_chain`, which
   already settles an own chain with direct authority. Record the green line.
4. Update `docs/platform/git/spec.md`: the catch-up settles a pending Land chain of its own writer on the same
   recorded-process proof, so a checkpoint or land retried after its own run died needs no `fgos git recover`; add one
   decision-history line dated with the land day, naming the friction class as the cause.

## Verify

- `cargo test -p fgos-git --test land_push_catch_up`
- `cargo test -p fgos-git --test incidents`
- `fgos coding test run --base <branch point>` (the affected tests).

Pass: all green; the existing refusal tests pass unchanged.

## Rollback

Revert the phase commit on the plan branch; a same-writer retry then refuses again and `fgos git recover` settles it,
as before.
