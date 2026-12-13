# Phase 1: one opportunistic sync at a time

## Inputs

- `plans/reports/audit-261213-0036-coding-domain-speed-audit/audit-4-infra.md` F1. Synthesis section 1.3,
  `plans/reports/audit-261213-0036-coding-domain-speed-audit.md` lines 82-89: `open()` calls `diagnostics::facts`
  (a whole-ledger scan) before the seal lock is taken.
- `docs/platform/event-store/spec.md`: section 14, the 2026-10-25 update on the detached child (line ~454), and the
  lock table (`event-seal`, rank 58, `try` for opportunistic triggers).
- Prior art: commit `026bf4ef62` ("an opportunistic sync claims its attempt before the network work"). It left "a short
  start-up race ... bounded by one process start". Because of the facts scan, that race now lasts minutes.
- Code:
  - `packages/event-store/rust/src/lifecycle.rs` (`maintain`, `sync_due`);
  - `packages/event-store/rust/src/sync.rs:255-290` (`sync_with_fs`, `acquire_seal`, the window claim);
  - `packages/event-store/rust/src/locks.rs` (`acquire_seal`, `SEAL_NAME`);
  - `apps/fgos/src/wiring/events.rs:240-370` (`open`, `sync_verb`);
  - `apps/fgos/src/invocation_doors.rs:47-120` (the Rust caller; read only);
  - `src/event-store/maintenance.mjs` (the Node caller; read only: it acts on `syncDue` from the same Rust `maintain`).
- Holder-lock port: `docs/platform/holder-lock/spec.md` section on `probe`. A probe is a description opened and closed
  inside one call, and is allowed by rule 6.

## Footprint

`packages/event-store/rust/src/lifecycle.rs`, `packages/event-store/rust/src/sync.rs`,
`packages/event-store/rust/src/locks.rs`, `packages/event-store/rust/tests/lifecycle.rs`,
`apps/fgos/src/wiring/events.rs`, `test/event-store/triggers.test.mjs`, `docs/platform/event-store/spec.md`.

## Steps

1. **Probe in `maintain`.** When `sync_due` is true, probe the store's `event-seal` lock with the holder-lock port's
   `probe` (add one helper in `locks.rs` beside `acquire_seal`, using the same lock path). If another process holds the
   lock, set `sync_due = false`. The probe runs after this process's own `seal_one_if_due` has released the lock. One
   place serves both callers: the Rust end trigger and the Node `maintenance.mjs`.
2. **Seal lock first in an opportunistic child.** In `apps/fgos/src/wiring/events.rs`, `--opportunistic` must take the
   seal lock (non-blocking `acquire_seal(..., opportunistic=true)`) right after it resolves the repository and the
   layout. That is before `diagnostics::facts`, the config read beyond what the layout needs, and any ledger read. When
   the lock is busy, answer `{busy: true}` and exit 0.
3. **No facts for the opportunistic path.** Compute `facts` only for `events status` and for an explicit
   `events sync`, which reports status. The opportunistic path returns no status (spec line ~454), so it never reads
   the facts. Keep one `open()`. Make the facts lazy, or a field the status paths fill in, rather than writing a second
   open function.
4. **One acquire path.** Change `sync_with_fs` to take the held seal guard from its caller. The explicit verb acquires
   with a wait, the opportunistic child acquires with a try, and both pass the guard in. Delete the inner
   `acquire_seal` call. Keep the window claim (`state.time = now()` written to `sync.json`) as the first act under the
   guard.
5. **Tests**, extending the owning proofs (no new test file):
   - `packages/event-store/rust/tests/lifecycle.rs`: "a due end trigger answers no sync while another process holds
     the seal lock".
   - `test/event-store/triggers.test.mjs`, beside "end triggers that run while a publish child is in flight start no
     second child": "a burst of 20 simultaneous end triggers leaves at most one publish child past the seal lock and at
     most one alive 3 s later".
   - In-module test in `events.rs`: "an opportunistic sync whose seal lock is held answers busy without reading the
     facts". Make one ledger entry unreadable; the old order would fail `git-wal-unreadable`, and the new one answers
     busy.
6. **Spec.** In `docs/platform/event-store/spec.md`, replace the "short start-up race remains" sentence (section 14
   update of 2026-10-25) with the new rule. Add a decision-history entry dated 2026-12-13 with the cause (14 to 18
   children each reading 506 MB before the lock) and the reverse path (revert). State that `intervalSec` stays 60.

## Verify

```bash
cargo test -p fgos-event-store --test lifecycle
cargo test -p fgos -- wiring::events
node scripts/run-tests.mjs test/event-store/triggers.test.mjs
node scripts/test-affected.mjs plan --base 46698287b975fe275f0d069ceb894b121c61c6c9   # shows what the closing gate will run
```

Pass: all green. The burst test reports at most 1 child past the lock. The existing "no second child" test still passes.

## Rollback

`git revert` the phase commit. No state format changes: `sync.json` keeps its fields, and no lock row is added.
