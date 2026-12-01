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
- `remove_operation` deletes the record together with the lock file.
- Active releases were not enumerated. The sibling format needs no answer to that, because it is invisible to every
  reader.

## The one proof

`incidents::writer_proven_dead(common, id, writer, identity_proof)` is true when `identity_proof(writer)` holds, or
when `wal::writer_process_dead` finds the recorded facts judged `Dead` by `fgos_process::facts::judge_here`.
`settle_pending_chain` (recover and the land catch-up) and `free_retained_land` (which feeds `release_dead_writer_land`
through its closure) both go through it.

## Foreign boot

`judge` answers `Dead` for a different boot id on the same host (a reboot) and `Unknown` for a different host. The plan
text says "a foreign boot answers Unknown". The judge's own contract is that a reboot is `Dead` and another host is
`Unknown`. The test uses a foreign host for the not-proof case. A chain written on another machine carries that
machine's host name, so it stays `Unknown`.
