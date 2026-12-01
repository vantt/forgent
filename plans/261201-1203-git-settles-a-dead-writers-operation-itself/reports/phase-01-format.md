# Phase 1: format choice for the recorded writer process

**Choice: a sibling record keyed by operation id, not a `writerProcess` field on `Intent`.**

The record is `<common>/fgos/git/locks/op--<operationId>.writer.json`. It sits beside the operation's
`git-operation` lock, and its path comes from the same registry template (`wal::writer_process_path`). It holds the
writer's process-facts record (host, boot id, pid namespace, pid, start time), written through `fgos_process::facts`
(`self_identity().to_record().to_json()`).

## Why

- `Intent` has `deny_unknown_fields`, so a release older than this change would refuse a record carrying a new field.
  `Wal::inspect` also refuses any unknown file in the operation directory ("record gap or unknown evidence"), and the
  WAL root scans (`retained`, `scan`) treat every root entry as an operation. A record anywhere inside the WAL tree
  would therefore break older readers.
- The lock directory is outside both scans, so older readers never see the file. A reverted reader is unaffected.
- `Intent` is built by struct literal in about 20 files outside this phase's write scope. A new field would have
  forced edits to all of them.
- The record is best effort, as the lock is. A chain without it (begun before this change, or when the write failed)
  has no process proof and settles only through Identity or the owner's `--confirm-writer-dead`.
- The record is deleted when the outcome is written (as the lock is released there), and again by `remove_operation`.
  The process proof therefore holds only for a pending chain: a finished Land whose short-lived begin process exited is
  never judged a dead writer, so retained-land release still needs the Identity proof.
- Active releases were not enumerated. The sibling format needs no answer to that, because it is invisible to every
  reader.

## The one proof

`incidents::writer_proven_dead(common, id, writer, identity_proof)` is true when `identity_proof(writer)` holds, or
when `wal::writer_process_dead` finds the recorded facts judged `Dead` by `fgos_process::facts::judge_here`.
`settle_pending_chain` (recover) and a land's catch-up go through it. `free_retained_land` does not: it hands
`release_dead_writer_land` the Identity closure alone. The rule is enforced by code, twice: a finished Land never meets
the process proof, and `wal::writer_process_dead` itself answers `false` for any chain that has an outcome or cannot be
read, so a stale record left by a crash between installing the outcome and its (best-effort) deletion proves nothing.
Test `a_stale_writer_process_record_left_on_a_finished_land_is_never_a_dead_writer` proves it.

Criterion 5 (a chain with no recorded writer process is settled only by Identity) is proven by
`a_chain_with_no_recorded_writer_process_is_settled_only_by_the_identity_proof`; the other fixtures now carry a record.

## Boot id and host

`judge` answers `Dead` for a different boot id on the same host (a reboot kills the writer) and `Unknown` for a
different host. The plan text says "a foreign boot answers Unknown"; the judge's contract is the rule above. Tests
cover both: a foreign host is not proof, the same host with another boot id is dead.

## Land catch-up uses the one proof

`catch_up_main_checkout_settling` in `packages/git/rust/src/land.rs` decides through `writer_proven_dead` (Identity,
or the chain's recorded process judged `Dead`) before it settles a pending Land chain, keeping the same-writer guard.
Retained, finished chains (`release_dead_writer_land`) keep Identity only: the record is retired at the outcome, so
the process proof never applies to them.
