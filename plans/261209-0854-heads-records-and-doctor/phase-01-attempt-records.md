# Phase 1: Attempt records say why they failed, what they re-ran, and which workflow they belong to

Parked: land door refuses the branch (E0463 crate not found in the gate's cargo test, ticket c-1151-1796808069055); branch heads-records-and-doctor/p01 tip 02fcbd84f0 is reviewed and ready; lifts: plans/261209-0854-land-and-disk-reliability

Rows: p-eyasteoo6w, p-dy7wrhz5vr, p-pjg5arkr7q. Criteria 1 to 4. Wave 1, no dependency.
Capability: `code:implement`.

## Inputs

- `plans/261208-1153-p1-stability-and-ci-group2/reports/council-instability.md` (what the store could not say).
- The one writer of the attempt object: the `project` closure inside `build_unit_summary`,
  `packages/execution/rust/src/unit_record/mod.rs` (about lines 240 to 345), and `workflow_link_of` (line 84) that
  builds `{caseId, activity, reservationId}`.
- The one reader: `packages/run-result/rust/src/projection/mod.rs` (`project_summary`, `attempt_record`), the kind
  declaration `packages/run-result/rust/observe-kinds.json`, the read contract
  `packages/run-result/contracts/unit-summary.read.v3.json` (its `workflow` and `attempt` definitions).
- `derive_outcome` and `Outcome { category, reason }` in `packages/run-result/rust/src/lib.rs` (the one derivation of
  a run's category and reason; `fgos.run.settled` already carries `fgos.run.category` and `fgos.run.reason`).
- `supersedesRunId` / `predecessorRunId` in `packages/execution/engine/src/assignment_runner/execute.rs:655`, and
  `fallbackFrom` on the attempt (already projected as `fgos.fallback`).
- `core/observe/definitions/council-*.query.json` and the `where` / `exists` operators of
  `packages/observe/rust/src/metrics_cli/query.rs`.
- `docs/platform/observe/spec.md` (the `fgos.run.attempt` paragraph and the definitions line).
- Before designing anything: `git log -S'fgos.run.reason'` and `git log -S'workflow_link_of'` to see why the writer's
  keys and the contract's keys differ (prior art, `before-touching-code`).

## Footprint

`packages/execution/rust/src/unit_record/mod.rs`, `packages/execution/rust/tests/core_loops.rs`,
`packages/run-result/contracts/unit-summary.read.v3.json`, `packages/run-result/rust/src/projection/mod.rs`,
`packages/run-result/rust/observe-kinds.json`, `packages/run-result/rust/tests/projection_records.rs`,
`core/observe/definitions/council-attempts-by-outcome.query.json`,
`core/observe/definitions/council-retry-share.query.json`, `docs/platform/observe/spec.md`,
`changelog.d/261209-0854-heads-records-doctor-records.md`. A golden under
`packages/execution/contracts/corpus/**` changes only if a stored golden summary gains a field; if so add it to the
plan's footprint with `fgos supervisor widen` before editing it.

## Steps

1. Pin the contract in one place. Decide and write in the read contract (additive, optional, no version change; the
   contract text already allows additive fields) these fields on the `attempt` definition:
   - `category` and `reason`: the run result's `derive_outcome` output, copied verbatim. The closed set a query can
     group by is the category (`ok`, `verdict`, `blocked`, `provider`, `infra`, `policy`, `corrupt`); `reason` is the
     finer name from the same function. List every reason `derive_outcome` can return in the contract text; where a
     reason embeds an open code (`policy-<code>`, `verdict-<verdict>`, `infra-exec-<status>`), say which vocabulary
     the suffix comes from. An attempt that passed carries category `ok` and the reason `completed-pass`.
   - `rerunOf` (a run id) and `rerunKind` (`resume`, `reopen` or `retry`): present only when the attempt re-runs
     earlier work. Find the real path for each kind first: `resume` is `predecessorRunId` set by a `--resume` launch;
     for `reopen` and `retry` search `packages/execution/engine/src` and `src/workflow/` for a code path that starts
     an attempt over an earlier one. Record only the kinds that have a path; write the others as a named non-goal in
     the phase result, never invent a path. A fallback keeps `fallbackFrom` and is not also marked a re-run.
   - Fix the `workflow` definition to the keys the writer writes (`caseId`, `activity`, `reservationId`), because the
     writer already stores summaries in that shape and corrupting stored files is not an option. Update the contract
     text and its `required` list; both the reader and the contract move in this change (L10: one shape).
2. Writer. In the `project` closure, call `fgos_run_result::derive_outcome` on the result's classification (reuse,
   no second classifier) and `put` `category`, `reason`; copy the predecessor run id and kind when present. No new
   function unless the closure cannot hold it.
3. Reader. In `attempt_record`: set `fgos.run.category`, `fgos.run.reason` from the attempt object, `fgos.rerun.kind`
   and `fgos.rerun.of`, and copy `fgos.workflow` (the case id) and `fgos.pattern` from the unit onto each attempt
   (the unit is already in hand in `project_summary`; pass the two strings in). In `project_summary`, read
   `workflow.caseId` instead of `workflow.runId`. Declare `fgos.rerun.kind` (values `resume`, `reopen`, `retry`,
   only the real ones) and `fgos.rerun.of` in `observe-kinds.json` and list `fgos.run.category`, `fgos.run.reason`,
   `fgos.workflow`, `fgos.pattern`, `fgos.rerun.kind`, `fgos.rerun.of` under `fgos.run.attempt`'s attrs.
4. Definitions. `council-attempts-by-outcome` and `council-retry-share` gain `where: [{field: fgos.workflow, op:
   exists}]` (confirm the operator's JSON spelling in `query.rs`) so they count workflow-run attempts only;
   `council-attempts-by-outcome` additionally groups by `fgos.run.category`; `council-retry-share` groups by
   `fgos.rerun.kind` as well as `fgos.fallback`. Update the spec line that says they cover every run attempt.
5. Backfill is not planned: records are projected from summaries on read, so existing summaries gain the new attrs
   only if the writer is re-run; old attempts keep reading as "no reason" and the coverage counter says so. State this
   in the observe spec paragraph. (`scripts/backfill-unit-summaries.mjs --regenerate` is a read-contract mention only;
   it does not exist in the tree, so there is no second writer to migrate. Confirm with
   `rg 'unit-summary.json' src scripts apps packages -g '!test*'` that `build_unit_summary` is the only writer and
   that `apps/fgos/src/wiring/unit_run_host/records.rs` and `packages/execution/engine/src/unit_run/run.rs` only call
   it; if another writer builds attempt objects, move it onto the same closure in this change.)
6. Changelog fragment `changelog.d/261209-0854-heads-records-doctor-records.md`: one `- Added:` bullet naming the
   new attempt attrs and the council filter, and one `- Fixed:` bullet for `fgos.workflow` that was empty on every
   unit record.

## Owning proofs (design principle 8)

- Writer: `packages/execution/rust/tests/core_loops.rs`, test "a unit summary attempt carries the failure category
  and reason of its run result, and the re-run mark and predecessor when it re-ran an earlier attempt". Why no
  existing test proves it: that file builds summaries but asserts no attempt field beyond outcome and fallback.
- Reader: `packages/run-result/rust/tests/projection_records.rs`, test "a summary with the writer's own workflow keys
  projects the workflow and pattern on the unit and every attempt, with the failure category, reason and re-run
  mark". Extend the existing fixture helpers `summary` and `attempt` rather than adding new ones; the existing
  fixture uses `runId`, which is the bug, so it changes in the same commit.
- Council definitions: same file, test "the council definitions count only attempts that belong to a workflow run".
  Why here: it is the lowest layer that runs a definition over projected records. No CLI or e2e test is added.

## Verify

`cargo test -p fgos-run-result` and `cargo test -p fgos-execution --test core_loops` exit 0; with the activated or dev
host, `fgos metrics query --def core/observe/definitions --json` still parses both definitions (the existing
`test/convention/definition-files.test.mjs` and `apps/fgos/tests/attention_definitions.rs` stay green). Pass: the
three tests above fail on the old code and pass on the new.

## Rollback

`git revert` the phase commit. Summaries already written keep the extra optional fields; the old reader ignores them.
