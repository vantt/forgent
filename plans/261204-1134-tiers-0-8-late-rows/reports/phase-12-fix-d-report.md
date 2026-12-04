# Phase 12 fix D: fgos-holder-lock status test deadlock

## Cause

The status tests share `SPAWN_GATE`, a std `RwLock`. Every `Fixture::new()` takes a read and keeps it for
the whole test. `holding_child` drops its read, then takes the write while it forks the child.

On Linux the std `RwLock` is writer-preferring: once a writer waits, new reads block.

`problem_of(raw)` in `status.rs` built its own `Fixture::new()`. It is called from inside
`a_predecessor_record_that_is_absent_...`, which already holds a `Fixture` and so already holds a read.

### The cycle (reproduced, traced with temporary eprintln, since removed)

| Thread | Holds | Waits for |
|---|---|---|
| `a_predecessor_record_that_is_absent_...` | read #1 (its `Fixture`) | read #2, inside `problem_of` -> `Fixture::new` |
| `a_holder_that_is_not_a_fgos_process_...` (`holding_child`) | nothing (dropped its read) | write: every reader must leave first |
| 12 other tests | nothing | read (blocked behind the waiting writer) |

- The writer waits on read #1.
- Read #2 waits behind the writer.
- Read #1 is released only when its test ends, and that test is stuck on read #2.

The hang needs `holding_child` to queue its write while `a_predecessor_record_that_is_absent_...` sits between its
outer `Fixture::new` and its first `problem_of` call. That window is a few microseconds wide, so it depends on
the schedule. This is why the gate hung twice and passed at 9a31b35103.

All 13 libtest threads ended up parked in `futex_do_wait`. No child was alive because the writer never got the lock.
The first unmodified run reproduced it: 7 tests finished, 13 stayed over 60 s.

## Fix

`packages/holder-lock/rust/src/status.rs`, test module only:

- `problem_of(fx: &Fixture, raw)` borrows the caller's fixture instead of creating a second one.
  The doc comment states the invariant: one `Fixture` per thread.
- `a_predecessor_record_that_is_absent_...` passes its existing `fx`.
- `a_predecessor_domain_is_a_problem_unless_the_judge_proves_it_dead` creates one `Fixture` at the start
  and reuses it for its three `problem_of` calls.
  It previously created three fixtures in sequence.
  It now holds its read while it forks `true`.
  A `/proc` holder scan counting that short-lived child is harmless there, because the test checks predecessor records and not lock holders.
- No assertion changed. The gate semantics are unchanged: `holding_child` still excludes every fixture test while it forks and execs.

After the fix, no test thread takes the gate read twice. The lock order is read, then release, then write,
then release, then read.

## Proof

- Before the fix, one unmodified `cargo test -p fgos-holder-lock --lib status::` hung (13 tests over 60 s).
- After the fix, `cargo test -p fgos-holder-lock --lib status::` passed 3 times (20/20, 0.02-0.03 s each).
- After the fix, `cargo test -p fgos-holder-lock` (the whole crate) passed: 76 lib tests and every integration binary.
- `cargo fmt -p fgos-holder-lock --check` is clean.

Limit of the proof: this shell blocked loops, `xargs` and script files, so the requested 50-run loop under
load was not run. Only the 3 status-only runs and 1 crate-wide run above were. The cause is a deterministic
lock-order argument backed by the trace, not a statistical result.

Status: DONE
