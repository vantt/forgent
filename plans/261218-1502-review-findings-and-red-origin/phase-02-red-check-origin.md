# Phase 2: Red check origin

Parked: owner question q-qmfoj45uwe decides how the branch point is measured; lifts: q-qmfoj45uwe

Capability: `code:implement`.

## Inputs

- `plan.md` here: Facts (D-ADR0086 computes no baseline), D4, criterion 4, and the answer to q-qmfoj45uwe.
- `packages/session-host/rust/src/release.rs:820-1131` (`CheckPorts`, `CheckResult`, `CheckReport::to_value`,
  `run_checks_in`, `CheckoutGuard`, `red_evidence`).
- `packages/session-host/rust/tests/release.rs:780-900` (`CheckFixture` and the checks-only tests; the owning proofs).
- `packages/run-supervisor/rust/src/head_request.rs` (the real `CheckPorts` adapter; how it resolves `head_tip` and
  makes a check checkout).
- `packages/land/rust/src/land.rs:1708` (`merge_base`) and the `fgos_git` door: reuse an existing merge-base
  function, never shell out to git by hand.

## Footprint

- packages/session-host/rust/src/release.rs
- packages/session-host/rust/tests/release.rs
- packages/run-supervisor/rust/src/head_request.rs

## Steps

Written for option A (the recommendation and the default). Under B, drop step 3's run and fill the base side only
from `recorded_green`. Under C, withdraw this phase and record criterion 4 as named debt on row p-fitrhijwu5.

1. Write the failing cases first in `release.rs` tests, one per origin. Cases: a check that cannot run on the tip
   (`exit` absent) is `environment`; a red check that is green at the base is `introduced`; a red check that is red at
   the base with the same failing names is `inherited`; a red check whose tip failing names are not all red at the
   base is `introduced`; a base that cannot be resolved or checked out is `incomplete` on every red check. Also:
   `noNewRed` is true only when every check is green or inherited; `green` and the green-reuse record do not change.
   Record the red line.
2. Add to `CheckPorts` one method that answers the branch point of the worktree tip against the project trunk
   (default `None`, so a port that cannot answer yields `incomplete`). Implement it in the run-supervisor adapter
   through the existing merge-base function.
3. In `run_checks_in`, when at least one check is red: a recorded green of the base for the same checks and
   environment marks every red `introduced` with no run. Otherwise, make a second check checkout at the base (same
   `CheckoutGuard`, removed on every path) and run only the red checks there, inside the same gate slot. Compare exits
   and failing names, and set `origin`. Green checks never rerun.
4. `CheckResult` gains `origin: Option<Origin>` (set on red checks only), `CheckReport` gains `no_new_red: bool`; and
   `to_value` writes `origin` and `noNewRed`. The ticket's `exit` rule (first red check) is unchanged.
5. Record the green line.

## Verify

```bash
cargo test -p fgos-session-host --test all release::
cargo test -p fgos-run-supervisor --test all head_request
fgos coding test run --base <branch point>
```

Pass: every command exits 0, the `release::` filter runs more than 0 tests including the five origin cases, and the
affected run shows no new red against the branch point. Before relying on `fgos-run-supervisor --test all`, check
that crate's `Cargo.toml` for its test targets and use the one that holds the head-request tests.

## Rollback

Revert the phase commit on the plan branch; the report keeps its old shape and nothing outside these files changes.
