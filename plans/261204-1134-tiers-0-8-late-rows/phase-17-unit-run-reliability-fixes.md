# Phase 17: The fixes phase 16 names, so a slow or limited route gives the unit up fast

Parked: code landed (b94181da91, 29358a48b5) and main is green at 7bff86c655; steps 3-5 need a release carrying it activated; lifts: supervisor (release run and activation)

Capability: `code:implement`. Wave 2, after phases 13, 14 and 16. Rows: `p-ufhofv22m3`, and `p-atqxw6gly4` and
`p-xfydaawll4` where the fix list says the fix closes them.

## What it does

Applies exactly the **in** rows of `reports/phase-16-run-reliability.md`'s fix list, each with its owning proof, and no
other change. The shape the owner asked for, which every in row is judged against:

- A route that is slow, stalled or limited gives the unit up within a bounded time, and the next route in the walk gets
  it; failover reaches claude when the earlier routes fail.
- The lane pool does not refuse a wave because seats are held by units that already gave up or stalled.
- A provider-limited or quarantined account that works again is bound again (with phase 13).
- `blocked` counts only real blockers; a misclassified outcome is classified by the rule the report names.
- The live bind and `dispatch explain` walk the same routes.

## Files it may write

Only the files the in rows name, inside this footprint:

- `packages/execution/engine/src/unit_run/**`, `packages/execution/engine/tests/unit_run.rs`
- `packages/execution/engine/src/accounts/rotation.rs`, `packages/execution/engine/src/accounts/state.rs`,
  `packages/execution/engine/tests/accounts.rs` (after phase 13)
- `packages/execution/engine/src/assignment/**`, `packages/execution/engine/tests/assignment.rs`
- `packages/execution/rust/src/outcome/mod.rs`, `packages/run-result/rust/src/lib.rs`,
  `packages/run-result/rust/tests/**`
- `packages/run-supervisor/rust/src/lanes.rs`, `packages/run-supervisor/rust/src/controller/launch.rs`,
  `packages/run-supervisor/rust/tests/lanes.rs`, `packages/run-supervisor/rust/tests/controller_launch.rs`
- `apps/fgos/src/wiring/execution_routes.rs`
- `.fgos/config.yaml`, only under `runner.modelPolicies` and `runner.roles` (after phase 14), through `fgos config
  patch <file> --reason <text>`, each changed row with an `@fgos:why` naming the run evidence
- `core/config-standard/workerSlots.yaml` only for a default the report shows wrong (`core/config-schema/` is tier 8's
  while it runs; a fix that needs it is an out row)

A fix needing any other file, a `protectedConfigPaths` key (`runner.executors`, `runner.confinement`, `land`,
`release`), a new grant or a new component is an **out** row: it is not done here (phase 16 Exit).

## Steps

1. For each in row, extend the owning test first (design principle 8: find the behaviour's owning proof and extend
   it), then change the code.
2. Run `cargo test -p fgos-execution-engine`, `cargo test -p fgos-run-supervisor --test lanes`, and the crate tests
   of every other crate touched.
3. One real unit per changed route, from a scratch directory: `fgos run "<one-line brief>" --capability code:implement`
   with the route forced by `--provider <id>`, plus one long-brief unit on the deepseek route if p-atqxw6gly4 is an in
   row. Record the unit run ids.
4. Route order: claude first for `code:implement` (`ce8a0f00dc`) was set until the deepseek route finishes long
   briefs. When step 3 shows that (p-atqxw6gly4 fixed), restore the earlier order through `fgos config patch` with an
   `@fgos:why` naming the unit id; otherwise leave it and name why in the report.
5. Rerun `fgos metrics runs --since <phase start>` after the live units and record the counts per route.

## Verify

- Each in row has a test that fails before its fix and passes after, named in the phase report.
- The report lists, per row, the commit, the test and the live unit id; per closed backlog row, its done-when met.
- No file outside the footprint changed (`git diff --stat` in the report).

## Risks and rollback

A shorter give-up time could drop a unit that was slow but working. The bound comes from the phase-16 evidence (the
slowest successful run on that route), never a guess, and the report names it. Rollback: revert the phase commit; a
config row is restored by the reverse `fgos config patch`.
