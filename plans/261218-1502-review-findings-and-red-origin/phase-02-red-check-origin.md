# Phase 2: Red check origin, its specs, and integration

Parked: owner question q-qmfoj45uwe decides how the branch point is measured; lifts: q-qmfoj45uwe

Capability: `code:implement`.

## Inputs

- `plan.md` here: Facts (D-ADR0086 computes no baseline), D4, D5, criterion 4, and the answer to q-qmfoj45uwe.
- The decision id phase 3 minted (its phase result), and the plan branch after the first land point, refreshed on
  the target.
- `docs/platform/run-supervisor/spec.md:411-425` (decision history, D-ADR0086 entry and the release check entry).
- `core/instructions/ready-plan-runs-unattended.md` "Done means others can rely on it" (2).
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
- docs/platform/run-supervisor/spec.md
- core/instructions/ready-plan-runs-unattended.md
- docs/decisions/index.md
- changelog.d/261218-1502-review-findings-and-red-origin.md
- Regenerated at land, never by hand: AGENTS.md, .fgos/instructions/effective/rules.json,
  packages/git/contracts/mutation-census.v1.json.

## Steps

Written for option A (the recommendation and the default). Under B, drop step 3's run and fill the base side only
from `recorded_green`. Under C, withdraw this phase and record criterion 4 (with the sentence correction of step 7) as named debt on row
p-fitrhijwu5; the plan then ends at the first land point.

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
6. `fgos doc locate "release check red origin"`; grow the unit it returns. Run-supervisor spec: add `origin` and
   `noNewRed` to the release check entry, plus a decision-history entry for D4 under the id phase 3 minted, with the
   answer to q-qmfoj45uwe.
7. `ready-plan-runs-unattended.md` (2): replace "which measures against the base it is given" with what the gate now
   does ("its report labels each red check's origin, and `noNewRed` is the closing answer"). The meaning of D-ADR0086
   stays unchanged.
8. Append to the changelog fragment: the release check names where a red check came from. Run `fgos decision-index`.

## Verify

```bash
cargo test -p fgos-session-host --test all release::
cargo test -p fgos-run-supervisor --test all head_request
fgos decision-index && git diff --exit-code docs/decisions/index.md
fgos coding test run --base <branch point>
fgos release check --worktree <plan-branch worktree>
```

Pass: every command exits 0, the `release::` filter runs more than 0 tests including the five origin cases, the
affected run shows no new red against the branch point, and the closing gate (second land point) reports `noNewRed`
true or a red whose origin is `inherited`. Before relying on `fgos-run-supervisor --test all`, check
that crate's `Cargo.toml` for its test targets and use the one that holds the head-request tests.

## Rollback

Revert the phase commit on the plan branch; the report keeps its old shape and nothing outside these files changes.
