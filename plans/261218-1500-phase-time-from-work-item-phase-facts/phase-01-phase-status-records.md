# Phase 1: Phase status records and the phase-time definition

Capability: `code:implement`.

## Inputs

- `plan.md` of this directory: Facts 2 to 4, Outcome, acceptance criteria 1 to 5 and 7, Risks.
- `docs/platform/observe/spec.md` (record model, subjects and refs; the definitions paragraph near line 154) and
  `domains/coding/observe/README.md`.
- The pattern to copy: `apps/fgos/src/wiring/observe_sources/plan_history.rs` (a record source that projects state
  owned elsewhere; `status_transitions` builds `fgos.plan.status` records) and its registration in
  `apps/fgos/src/wiring/metrics_sources.rs` (`build_host_record_sources`).
- The stream read to reuse, not copy: `apps/fgos/src/wiring/backlog_door.rs`, which reads and folds the work-item
  stream (around line 114). The event shape is in `packages/work-item/rust/src/model/event.rs` (`Envelope.at`).
- The definition shape to copy: `domains/coding/observe/definitions/plan-lead-time.query.json` (`span`,
  `minSample`).

## Footprint

`apps/fgos/src/wiring/observe_sources/phase_status.rs` (new), `apps/fgos/src/wiring/observe_sources/mod.rs`,
`apps/fgos/src/wiring/observe_sources/tests/mod.rs`, `apps/fgos/src/wiring/metrics_sources.rs`,
`apps/fgos/observe-kinds.json`, `apps/fgos/tests/driving_definitions.rs`,
`domains/coding/observe/definitions/phase-time.query.json`,
`domains/coding/observe/definitions/m2-owner-wait.query.json`,
`domains/coding/observe/definitions/m2-worker-time.query.json`, `domains/coding/observe/README.md`,
`docs/platform/observe/spec.md`, `changelog.d/261218-1500-phase-time-from-work-item-phase-facts.md`.

## Steps

1. Run impact analysis on `build_host_record_sources` and on the backlog door's stream read before editing (GitNexus
   gate in `AGENTS.md`). If the read is private to `backlog_door.rs`, widen it to `pub(crate)` instead of copying it.
2. Write `phase_status.rs`: a `RecordSource` that reads the work-item stream once per query. For each status event
   whose address is `plan:<dir>#phase-<id>`, it emits one `fgos.plan.status` record with subject `plan` `plans/<dir>`,
   refs `plan` `plans/<dir>` and `phase` `<id>`, attrs `fgos.plan.change: phase-status` and `fgos.plan.to: <status>`,
   `ts` set to the event's `at`, and a stable id built from the address, status and `at`. Events on plan addresses,
   discussions and items emit nothing. Keep only records inside the query window. Outside a repository, or with no
   stream, the source returns nothing, as the other host sources do.
3. Register it in `build_host_record_sources` and in the `observe_sources` module, and extend the doc line that lists
   the sources.
4. In `apps/fgos/observe-kinds.json`, add `phase-status` to the values of `fgos.plan.change` and `phase` to the refs
   of `fgos.plan.status`, if refs are declared per kind. Add nothing else.
5. Proofs, with test names that carry `phase_status`: in `observe_sources/tests/mod.rs`, a stream holding a phase
   `running` then `done`, a plan status event and an item event yields exactly the two phase records, with the fields
   of step 2. In `apps/fgos/tests/driving_definitions.rs`, replace the run-duration phase-time proof with one where
   phase 1 goes `running` 09:00 to `done` 09:40 (span 2400 s) and phase 2 has only `done` (`insufficient`). Its
   behaviour is now owned there; the run-duration-per-phase reading it retires is still covered by the `plan-tokens`
   and `m2-worker-time` proofs in the same test.
6. Rewrite `phase-time.query.json`: kind `fgos.plan.status`, where `fgos.plan.change` eq `phase-status` and
   `fgos.plan.to` in `[running, done]`, by `ref:plan, ref:phase`, agg `span, count`, `minSample: 2`. Add a `row`
   whose reason states wall span from the first `running` to the last `done`, with the lead recording both (fgos-lead
   step 6).
7. Correct the `row.reason` of `m2-owner-wait` (the per-question span; wait per plan is `plan-owner-wait`) and add or
   correct the `row.reason` of `m2-worker-time` (unit run time per plan; a plan whose phases ran inline has no row
   here, see `phase-time`). Do not change their queries.
8. Update `docs/platform/observe/spec.md`: list the new projected records beside `fgos.plan.status`, say where
   phase time comes from, and drop the claim that owner wait is unmeasured. Update `domains/coding/observe/README.md`
   the same way. Find the units with `fgos doc locate` first (documentation write door). Write the changelog
   fragment per `changelog.d/README.md`.

## Verify

```bash
cargo test -p fgos --lib phase_status
cargo test -p fgos --test driving_definitions
cargo test -p fgos-supervision --test definitions
fgos coding test run --base <branch point>
```

Pass: each command reports more than 0 tests passed and none failed. Then
`npm run fgos:dev -- metrics query --def domains/coding/observe/definitions/phase-time.query.json --json` on this
checkout returns a `phase-time` row for `plans/261217-2007-macos-git-wal-port` (insufficient is fine: it has only
`done` facts) and no error.

## Rollback

Revert the phase's commit on the plan branch. Nothing is stored: the records are projected on read.
