# Phase 5: Busy waits on the ticket

Serves D3 and acceptance criterion 2. Needs phase 1 (the `lock-busy` code) and phase 3 (the session write
publish file). Capability: `code:implement`.

## Inputs

- Discussion §6 shape item 2, E5, E8, E10.
- `packages/run-supervisor/rust/src/head_request.rs`: `forward` / `forward_exec` (60 s `VERB_TIMEOUT`),
  `write_and_publish` (`write-busy`), the release ticket flow (`write_ticket`, `.fgos/runtime/head-tickets/<role>/`).
- `packages/run-supervisor/contracts/head-request.v1.json`, `docs/platform/run-supervisor/spec.md` (argv window, tickets).
- `packages/supervision/rust/src/land.rs` `abandon` (`release abandoned attempt`) and
  `packages/git/rust/src/land.rs` `acknowledge_land` and the other `Wait::Ms(0)` merge-slot tries.
- `apps/fgos/src/wiring/session_write_publish.rs` busy budget constants (`BUSY_BUDGET`, `BUSY_ATTEMPT_WAIT_MS`).

## Files it may write

packages/holder-lock/rust/src/lib.rs, packages/run-supervisor/rust/src/head_request.rs,
packages/run-supervisor/rust/tests/head_request.rs, packages/run-supervisor/contracts/head-request.v1.json,
packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, packages/git/rust/src/land.rs,
apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/tests/session_write_publish.rs,
docs/platform/run-supervisor/spec.md.

## Steps

1. Add `BUSY_CEILING_MS` (15 minutes) to the holder-lock crate, documented as the one ceiling a head's lock wait
   may reach.
2. Cleanup waits: `acknowledge_land` and every merge-slot try on a cleanup or recovery path that today uses
   `Wait::Ms(0)` waits up to the ceiling; a zero-wait try stays only where a caller asked for no wait
   (`--no-wait`). Owning proof: a supervision land test that holds the merge slot during abandon and sees the
   abandon wait and then settle.
3. Retry safety: for each lock-taking head verb (`land`, `session write`, `supervisor widen`, `questions answer`),
   show in a test or by code reading that `lock-busy` is emitted before any effect. Only those verbs are retried.
4. Ticket wait: when one of those verbs is refused `lock-busy`, the run supervisor writes a ticket
   (`state: running`, `code: lock-busy`, the holder) under `.fgos/runtime/head-tickets/<role>/`, replies with the
   ticket id, and retries detached with backoff until it succeeds or the ceiling passes; it then settles the ticket
   `done` with the result or `failed` with `lock-busy` and the holder. The fast path is unchanged.
5. Replace the session write publish busy budget with the ticket wait (one wait, not two stacked), and delete the
   retired constants (L10).
6. Update the head-request contract (the reply `{ticket, state: running, code: lock-busy}` for these verbs) and
   the run-supervisor spec. Owning proof: a head_request test where the verb is busy, the reply is a ticket, the
   lock is released, and `request result` reads `done`.

## Verify

```bash
cargo test -p fgos-holder-lock
cargo test -p fgos-run-supervisor --test head_request
cargo test -p fgos-supervision --test land
cargo test -p fgos-git --test land
cargo test -p fgos --test session_write_publish
```

Pass: green, including the abandon-under-held-slot case and the ticket that waits then succeeds.

## Rollback

Revert the phase's commit; tickets already written stay readable (same shape as release tickets).
