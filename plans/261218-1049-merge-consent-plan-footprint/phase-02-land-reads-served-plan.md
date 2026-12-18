# Phase 2: The land hands the served plan's admitted footprint to the door

Capability: `code:implement`

## Inputs

- `plans/261218-1049-merge-consent-plan-footprint/plan.md`: Outcome, Decisions D1 and D3, criteria 3 and 4.
- Phase 1's commit on the plan branch (the new `Hint` field and the rule).
- `apps/fgos/src/wiring/land.rs` (`land_plan`, the consent closure in `run_land`, the test
  `a_land_serves_the_plan_its_paths_or_branch_name_and_none_for_other_plans_directories`).
- `apps/fgos/src/wiring/human_gate.rs` (`land_subject`, `land_consent`).
- The plan claim reader the work-item door uses for `fgos backlog show plan:<dir>` (`apps/fgos/src/wiring/backlog_door.rs`,
  read only: it is an Iron Law path and this phase does not change it).
- `packages/git/rust/src/lib.rs` (`Inspect::read_paths_at`) and `packages/supervision/rust/src/portfolio.rs`
  (`read_plan`).
- `apps/fgos/tests/supervision_verbs.rs`, the land consent wiring proof (the comment block that says it owns the host
  wiring of the land's consent port).
- `docs/platform/land/spec.md`, the consent section.

## Footprint

- `apps/fgos/src/wiring/human_gate.rs`
- `apps/fgos/src/wiring/land.rs`
- `apps/fgos/tests/supervision_verbs.rs`
- `docs/platform/land/spec.md`
- `changelog.d/261218-1049-merge-consent-plan-footprint.md`

## Steps

1. Run impact analysis on `land_plan`, `land_subject` and `land_consent` (upstream) and note the blast radius in the
   phase commit message body.
2. Extend `land_plan` (D3): besides a `plans/<dir>/` path or a plan directory name inside the branch, a branch whose
   first segment is a plan slug resolves to the one running plan whose directory is `<YYMMDD-HHMM>-<slug>`. Zero or
   several matches resolve nothing. Keep it the one resolver: the Observe record and the consent read the same
   answer. Extend the existing unit test in `land.rs` with the `<slug>/plan` case and the ambiguous case.
3. In the consent closure of `run_land`, for the resolved plan: read its claim (status `running`, `base`) through the
   work-item door's reader; read `plans/<dir>/plan.md` at `base` through `Inspect::read_paths_at`; parse its
   footprint with `portfolio::read_plan`. No pending widens (D1). Any missing or unreadable piece gives no hint, and
   the land asks as today.
4. Give `land_subject` the approved scope (the footprint entries, source `plan:<dir>@<base>`) and set it on the
   subject's hint. `land_consent` and the Iron Law call stay
   as they are.
5. Extend the land consent wiring test in `apps/fgos/tests/supervision_verbs.rs` with criterion 3: a running plan
   with a claim base whose admitted footprint names the high class lands `<slug>/plan` with no ask; one high path
   outside it is refused `merge-consent-missing` with a `q-` id; a branch serving no plan still asks.
6. Update `docs/platform/land/spec.md` (the consent reads the served plan's admitted footprint; how the plan is
   resolved) and add `changelog.d/261218-1049-merge-consent-plan-footprint.md` per `changelog.d/README.md`.

## Verify

```bash
cargo test -p fgos --test supervision_verbs
cargo test -p fgos --bin fgos land
fgos coding test run --base <branch point>
```

Pass: all green; the new wiring case fails on the branch point.

## Rollback

Revert the phase commit; phase 1's rule stays inert because nothing sets the hint.
