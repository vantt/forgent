# Phase 6 report: a unit resumed over inherited edits commits them or names them

Status: done (integration release check not run here).

## Change
- `settlement/pipeline.rs` `pre_existing_dirt_of`: when the baseline recorded no before-state, inherited files inside the
  declared writes are no longer dropped (and so silently excluded from the commit beside the unit's own work). They are
  judged as unrecorded and refused by name (`pre-existing-dirt-unrecorded`), which the run record carries. A run with no
  claim and no changed files still judges nothing (lost-path warning unchanged). The `inherited_is_only_work` flag is
  replaced by `round_did_nothing`; files outside the writes are named whether or not a before-state was recorded (see
  Review fixes).
- `tests/unit_run.rs`: helper `settle_inherited_round` (own files, optional before-state); two new tests:
  inherited plus own file commit together; inherited edits with no recorded before-state refuse by name, commit nothing.

## Verify
- `cargo test -p fgos-execution-engine --test unit_run --test settlement`: 66 and 36 passed.
- Other engine binaries fail in this sandbox (`assignment_runner` lock/fd lending, `confinement_cleanup`, `planning`
  attempt directory); none touch the changed code. Not re-run on a clean base.
- Release check on a release carrying `51da293ce3`: not run (host step).

## Review fixes

- `tests/unit_run.rs`: the no-before-state refusal test asserts the precise shape instead of a substring — settled
  `policy-refusal` on both the run and the round, policy code `pre-existing-dirt-unrecorded`, the exact
  `preExistingDirt` entry for `b.txt` (null before hash, `sha256("b\n")` after, `refused`/`pre-existing-dirt-unrecorded`),
  no `commit` on the round, unchanged HEAD, and `b.txt` plus the unit's own `c.txt` both left uncommitted.
- `tests/settlement.rs`: the owning proof now sits at the settlement layer it describes — `settle_dirt_with_own_writes`
  (allowing `own_writes` files to be dirty only after the run) drives the new case in
  `a_baseline_with_no_dirty_snapshots_refuses_inherited_work_unrecorded_even_for_...`: a round that wrote `src/own.rs`
  refuses the inherited `src/a.rs` as unrecorded, commits nothing, and neither the inherited file nor the file it wrote
  itself is counted as committed dirt. `settle_dirt_with_claim` keeps its signature by delegating.
- `settlement/pipeline.rs` + `tests/settlement.rs`: outside-writes dirt is named whether or not a before-state was
  recorded — the `snapshots.is_none()` `retain` that dropped it is gone, so the evidence shape no longer turns on the
  baseline, and `contracts/settlement/settle.json` now carries `old.txt` as `outside-writes` with its
  `pre-existing-dirt-outside-writes` warning.
- `settlement/pipeline.rs`: `round_did_nothing` (replacing `inherited_is_only_work`) also requires no edited sync
  conflicts, so a no-claim round whose only work was resolving conflicts is judged like any round instead of skipping
  the judgement.
- `tests/unit_run.rs`: the helper's unit `writes` are built from the files the round wrote itself (`b.txt` plus `own`)
  instead of a fixed list, so the fixture keeps covering own writes as the case grows.

Verified by the lead, not re-run by this reporting unit: `cargo test -p fgos-execution-engine --test unit_run --test
settlement` (66 and 36 pass) and `cargo fmt --check` clean.

## Known behaviour change

A no-claim run that changed files and hit a provider limit, with unrecorded in-scope inherited dirt, now settles as a
`pre-existing-dirt-unrecorded` refusal before the provider-limit check — `settlement/evidence.rs` orders the attribution
refusal ahead of it — which is what the recorded-before-state path already did. Not changed here.

## Follow-up

Backlog row `p-pkznweczr4` (a retried unit commit with no settled run result silently excludes every inherited in-scope
file): the other half of this gap, outside this phase.
