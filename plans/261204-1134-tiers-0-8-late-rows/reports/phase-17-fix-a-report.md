# Phase 17 fix A: a lease-conflict rebind returns to the candidate that just timed out

Command: `fix(execution-engine): a lease-conflict rebind never returns to a candidate the seat already ran on`

## What the live walk did

`unit-run-1796442089977-890b1fe9`, seat `producer`:

1. attempt 1 bound `deepseek/thehive` and hit the soft deadline (`execution-timeout`, no report).
2. the walk rebinds and lands on `deepseek/openrouter`, whose account is quarantined; the lease is refused
   (`provider-capacity.lease-conflict`).
3. `answer_provider_limit` answers with a rebind whose `failedAccounts` names the openrouter account only — and the
   rebind binds `deepseek/thehive` again: back on the route whose attempt had just timed out.

A slow route therefore kept the seat: the walk never reached the next candidate.

## Cause

`packages/execution/engine/src/unit_run/provider_limit.rs`, the lease-conflict branch of `answer_provider_limit`.

The lease conflict is answered from a fresh account view: `{ rebind: { from, reason: "lease-conflict",
failedAccounts } }`. It carries no `tried`, so the bind sees a seat that has tried nothing and starts the walk from the
top. A timeout is deliberately not an account fact (`failedAccounts`), so nothing in that answer remembered the
candidate attempt 1 ran on. The later, non-lease branches of the same function already pass
`tried_bindings_of(ask.attempts, ask.attempt_no + 1)`; only this branch did not. `run.rs` needed no change: it hands
the whole `rebind` object to `bind_in_queue`, and `packages/execution/rust/src/bind.rs` already reads `walk.tried`
(`bind.rs:527`, `bind.rs:1161`) to rank the candidates after the last tried one.

## The change

`provider_limit.rs`, lease-conflict branch only:

- the `rebind` now also carries `tried: tried_bindings_of(ask.attempts, ask.attempt_no + 1)` when that set is
  non-empty;
- a first-attempt conflict has nothing tried, so its rebind stays the plain recorded `{ from, reason,
  failedAccounts }` — the shape the vector `answers_to_a_provider_limit_match_what_node_made` compares against is
  untouched;
- the module doc for the lease-conflict row says what the rebind now means.

`packages/execution/engine/src/unit_run/run.rs` is unchanged.

## The proof, before and after

Two proofs, one for each layer of the behaviour (design principle 8):

**`run_loop_vectors::a_lease_conflict_rebind_carries_what_the_seat_already_tried`** (decision-table row, in
`tests/unit_run.rs` next to the other `answer_provider_limit` rows): a first-attempt lease conflict answers with no
`tried`; a conflict whose seat already ran one candidate carries that candidate in `rebind.tried`.

**`run_loop::a_seat_between_a_timed_out_candidate_and_a_lease_conflict_never_returns_to_the_timed_out_one`** (the
owning proof at the run level, next to
`a_started_seat_that_timed_out_or_left_no_report_is_followed_by_the_next_member`): three members —
`member-one` (openrouter `a1`), `member-two` (anthropic `b1`), `member-three` (anthropic `b2`). The bind closure ranks
like the crate: the first member after the last tried one, skipping a candidate whose only account already appears in
`failedAccounts`, and with nothing tried it starts at the first member. The stub seat times out on `/1`, takes a lease
refusal on `/1-fb1`, and finishes on `/1-fb2`. The test asserts the pass, the three dispatched assignment ids in order,
and the recorded bindings: `member-one` `endedWithoutReport`, `member-two` `leaseConflict`, `member-three` `pass`.

With the fix reverted (the lease-conflict `rebind` back to `{ from, reason, failedAccounts }`):

```
test run_loop_vectors::a_lease_conflict_rebind_carries_what_the_seat_already_tried ... FAILED
test run_loop::a_seat_between_a_timed_out_candidate_and_a_lease_conflict_never_returns_to_the_timed_out_one ... FAILED
test result: FAILED. 64 passed; 2 failed
```

and the run-level failure is exactly the live defect:

```
panicked at packages/execution/engine/tests/unit_run.rs:3449:9:
assertion `left == right` failed
  left: String("member-one")
 right: "member-three"
```

With the fix:

```
test result: ok. 66 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

`cargo fmt --all --check` is clean.

## Test commands and the state of the crate

- `cargo test -p fgos-execution-engine --test unit_run` → **66 passed, 0 failed**.
- `cargo fmt --all --check` → clean.

The rest of `cargo test -p fgos-execution-engine` is **not** green on this machine, and the four failing targets fail
identically with my change reverted, so they are not caused by this fix:

| target | before and after |
| --- | --- |
| `assignment_runner` | 24 passed, 5 failed |
| `confinement_cleanup` | 11 passed, 3 failed |
| `planning` | 21 passed, 1 failed |
| `transport_round` | 40 passed, 1 failed |

Two named causes for the ones I traced: the `assignment_runner` end-to-end stubs parse `sys.argv[4]` as the envelope
path and die with `FileNotFoundError: '--protocol'` (`supervisor.log`), and `confinement_cleanup` asserts a live-seat
home list while the dead session's `/tmp` home survives the sweep in this container. Both read as environment-bound,
not behaviour of the walk.

One caveat on the environment rather than the code: this sandbox mounts
`/home/vantt/projects/forgent/.fgos/runtime/land/cargo-target` read-only, so I ran cargo with
`CARGO_TARGET_DIR=/tmp/fgos-p17b-target`. The repo's `.cargo/config.toml` still points at the shared land target; that
is the release lane's business, not this fix's.

## Footprint

```
 packages/execution/engine/src/unit_run/provider_limit.rs |  16 +-
 packages/execution/engine/tests/unit_run.rs             | 171 +++++++++++++++++++++
 2 files changed, 184 insertions(+), 3 deletions(-)
```

Both files are inside the phase's footprint; nothing outside it changed, and `run.rs` did not need an edit.
