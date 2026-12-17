# Phase 1: Unsettled friction source and coach-due trigger

Capability: `code:implement`. Wave 1. Depends on nothing. Serves the settled decisions "one generic loop" (the coach
never knows a producer) and "the coach starts through the watcher, never two".

## Inputs

- `plans/discussions/ds-abplbwphmm-coach-agent-and-observe-views/DISCUSSION.md`, section 3 row "When the supervisor
  starts the coach" and section 4.
- `packages/observe/rust/src/friction.rs`: `unsettled` (the settle rule), `UnsettledSource` (line ~1309, private to
  `rank`), `read_events` (reads the record store and the legacy shard `.fgos/observe/friction/` as one), `CLASS_ATTR`.
- `packages/observe/rust/friction-kinds.json` (kind declarations next to their owner).
- `apps/fgos/src/wiring/observe_query.rs` (`record_sources`) and `apps/fgos/src/wiring/observe_declarations.rs`
  (embedded declarations).
- `core/watcher/README.md` (row to event: subject, `ts`, id from `kind|subject|ts`; `"window": "own"`);
  `core/watcher/definitions/supervisor-stuck.query.json` (`having` against a `param`, `without ... anchor: after`);
  `core/attention/definitions/head-gone.query.json` (`fgos.head.state`, `fgos.head.role` prefix filters);
  `core/attention/definitions/plan-no-progress.query.json` (`within: {param, unit}`).
- `packages/observe/rust/src/query/model.rs` (`Without.on` takes a subject kind only, so settle-by-signature cannot
  be written in a definition).
- `core/config-standard/watcher.yaml`, `core/config-schema/watcher.schema.yaml` (key and `@fgos:doc` shape),
  `packages/config/rust/src/bundle.rs` and `packages/config/contracts/fixtures/repo-differences.v1.json` (how a new
  standard file is registered: commit `8ade321211` added `startContext` the same way).
- `packages/supervision/rust/tests/definitions.rs` (`RAISED`, fixture pairs under `tests/fixtures/definitions/`).

## Files it may write (footprint)

`packages/observe/rust/src/friction.rs`, `packages/observe/rust/friction-kinds.json`,
`apps/fgos/src/wiring/observe_query.rs`, `apps/fgos/src/wiring/observe_declarations.rs`,
`core/watcher/definitions/coach-due.query.json` (new), `core/watcher/definitions/coach-due-floor.query.json` (new),
`core/config-standard/coach.yaml` (new), `core/config-schema/coach.schema.yaml` (new),
`packages/config/rust/src/bundle.rs`, `packages/config/contracts/fixtures/repo-differences.v1.json`,
`packages/supervision/rust/tests/definitions.rs`, `packages/supervision/rust/tests/fixtures/definitions/coach-due/**`
(new), `packages/supervision/rust/tests/fixtures/definitions/coach-due-floor/**` (new).

## Steps

1. **Serve the settle projection.** Make the existing unsettled projection a public record source: one constructor in
   `friction.rs` that reads the events once and returns a `RecordSource` of the derived kind
   `fgos.friction.unsettled` (the same records as `fgos.friction.recorded`, minus every one a resolve settles, legacy
   shard included). `rank` keeps using the same projection, so there is one settle rule. Declare the kind in
   `friction-kinds.json` with the attributes of `fgos.friction.recorded`, and register the source in
   `observe_query.rs` (and its declaration in `observe_declarations.rs` if the embedded list needs it). Extend the
   existing `rank` tests in `friction.rs` with one case: a definition over `fgos.friction.unsettled` and `rank` agree
   on the same store.
2. **Config keys.** `core/config-standard/coach.yaml` and `core/config-schema/coach.schema.yaml` (owner `observe`):
   `coach.signatureThreshold` (3), `coach.floorDays` (7), `coach.minGapHours` (24), `coach.maxSignatures` (3),
   `coach.maxProposals` (3), `coach.transcriptScanMaxBytes` (52428800, used by phase 5) and
   `coach.maxTranscriptsPerRun` (20, phase 5). Each has an `@fgos:doc` line with unit, bounds and default. Register
   the file in `bundle.rs` and the repo-differences fixture.
3. **`coach-due`.** Over `fgos.friction.unsettled`, `by` `fgos.friction.class`, `agg` `count` and `min:ts`, `having`
   `count >= param signatureThreshold`, `"window": "own"`, `since` `-30d`. A `without` on `fgos.head.state` with
   `fgos.head.role` prefix `head:coach-` and `within` `{param: minGapHours, unit: h}` drops every row while a coach
   started recently. Row: `kind: coach-due`, a reason naming the count (`{count}`), `nextCommand: fgos supervisor
   queue --json`.
4. **`coach-due-floor`.** Over `fgos.friction.unsettled` with no grouping by class (one row), `agg` `count` and
   `min:ts`, and a `without` on `fgos.head.state` with role prefix `head:coach-` within `{param: floorDays, unit: d}`.
   Same row kind `coach-due`. If `fgos.head.state` does not keep an ended coach head for `floorDays`, record that in
   this phase's report and fall back to `within` the source's horizon, naming the gap; do not add a source here.
5. **Tests.** Add `coach-due` and `coach-due-floor` to `RAISED` in `definitions.rs`, each with a matching and a
   non-matching fixture store. Matching: one signature at 3 unsettled records. Non-matching for `coach-due`: the same
   three with one settled by subject (`resolve --subject`) and one by signature (`resolve --class`), and a second
   store with a `head:coach-` head state 2 hours old. Floor: one unsettled friction and the last coach head 8 days
   old matches; 2 days old does not.

## Verify

```bash
cargo test -p fgos-supervision --test all definitions
cargo test -p fgos-observe --lib friction
cargo test -p fgos-config
cargo test -p fgos observe_query
```

Pass: every command exits 0; each new definition answers one row on its matching store and none on its non-matching
stores.

## Rollback

`git revert` of this phase's commit. No definition raises and `rank` is unchanged.
