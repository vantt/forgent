# Phase 1: The WAL records the writer process; one proof

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-ip5m4sbzyd`, `p-dgsxugpdgd`.

## Inputs

- `plan.md` Outcomes 1-2, criteria 1 and 5, and the Risks entry "Older readers meet the new field".
- `packages/git/rust/src/wal.rs`: `Intent` (860-870, `deny_unknown_fields`), `Record` (about 979), `Wal` and its
  `op_locks` (1938-1950), `begin`, `hold_operation` (about 2272-2291), `operation_live` (2292-2304).
- `packages/git/rust/src/incidents.rs`: `recover_git_operations` (483), `settle_pending_chain` (577-596),
  `free_retained_land` (601-660). `packages/git/rust/src/land.rs` `release_dead_writer_land` (about 2447-2475) and the
  catch-up settle (about 1255-1316) are read only; they take the same `writer_is_dead` closure.
- Process facts door: `packages/process/rust/src/facts.rs` (`self_identity`, `judge` about 215, `judge_here` 251,
  `Verdict`). The git crate already depends on `fgos-process` (`packages/git/rust/Cargo.toml` line 14).
- Owning tests: `packages/git/rust/tests/incidents.rs` (dead-writer tests about 475-707),
  `packages/git/rust/tests/pending_op_liveness.rs` (121, 157).
- Which releases are active on the machine (`.fgos/installation/activation.json` and the release directories), for
  the format choice.

## Files it may write

`packages/git/rust/src/wal.rs`, `packages/git/rust/src/incidents.rs`, `packages/git/rust/tests/incidents.rs`,
`packages/git/rust/tests/pending_op_liveness.rs`, and its report under
`plans/261201-1203-git-settles-a-dead-writers-operation-itself/reports/`.

## Steps

1. Choose the format and write the choice and reason in `reports/phase-01-format.md`. Either an optional
   `writerProcess` on `Intent` that every active release's reader accepts, or a sibling record keyed by operation id
   in the chain's directory, which old readers ignore. Never land a record an active release refuses.
2. At `begin`, record `self_identity()`'s pid, start time and boot id for the process that writes the chain.
3. Add `writer_proven_dead(chain, identity_proof) -> bool` in the git crate. It is true when `identity_proof(writer)`
   holds, or when the chain's recorded process facts are judged `Verdict::Dead`. `Unknown` and `Alive` are never
   proof. A foreign boot id answers `Unknown`.
4. Make `settle_pending_chain`, `free_retained_land` and the callers of `release_dead_writer_land` and the land
   catch-up take their `writer_is_dead` closure from this one function, so every settle path uses one proof.
5. Tests: a fixture chain whose writer process exited is settled with no Identity entry; a live writer's chain is
   not; a reused pid (same pid, other start time) is dead; a foreign boot is not proof; a record without the facts
   behaves exactly as today (existing fixtures unchanged).

## Verify

`cargo test -p fgos-git --test incidents --test pending_op_liveness` passes. Pass condition: criteria 1 (recover
half) and 5.

## Rollback

Revert the phase's merge commit; the chosen format is readable by the reverted reader (step 1).
