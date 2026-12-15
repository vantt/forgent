# Phase 7 — Land host wiring

<!-- Updated: Red Team Session 1 - owns mod.rs and apps/fgos/Cargo.toml alone; fills LandCommand.derived; LandProgress (phase, attempt); doctor-registry spec + registrations test; land target pool leftovers -->
<!-- Updated: Rebase on harden-next-round 2026-12-15 - cites from the harden end state; fills the head frame's plan_file_change port (head_relay.rs); --test refused through the route's retired_flags hint; registrations test no longer pins the row; consent port under Q8 -->

Wave 2. Depends on phases 1 (`fgos_land` API, `fgos_supervision::plan_guard`), 2 (git trims: `free_dead_gate_candidates`
gone) and 4 (the `RelayPorts::plan_file_change` signature, frozen in the contract). Starts only after harden-next-round
landed; cites below are its end state. The
`verify.regenerate` key name is frozen in the contract, so no dependency on phase 3. Coded in parallel with phase 6 on
disjoint files; compiled together in phase 8 step 1. Owner: one implementer.

## Context Links
- `apps/fgos/src/wiring/supervision.rs` (8266 lines): land verb parse `:348`, `land_command` `:641`,
  descriptor `LAND_OPERATION_ID` `:44`/`:107`, refusal categories `:211`, `sweep_candidates` `:2552-2563`,
  `land_gates_empty` `:3163`, `land_progress` `:4798` … `run_land` `:4827`, `land_plan` `:5017`, fast-lane widen
  regenerate read `:5288`, `effective_land_config` `:5589`
- `apps/fgos/src/wiring/supervision/land_refusal.rs`, `apps/fgos/src/main.rs` (land arms; `:295` head-relay, `:359`
  session write publisher), `apps/fgos/src/cli_projector.rs` (land projection), `apps/fgos/src/routing.rs` (land frame
  flags `:941`, `tests` arg `:1001-1002`, in-file tests from `:1182`)
- Head frame port: `apps/fgos/src/wiring/head_relay.rs` (`impl RelayPorts`, `:110-260`; git helpers `open_repo` `:370`,
  `trunk_tip` `:387`, `blob_at` `:426`), host test `apps/fgos/tests/head_relay.rs`
- `apps/fgos/src/wiring/doctor/supervision.rs:13,37,83-91`, `packages/distribution/contracts/doctor-registry.v1.json:46,527`
- `apps/fgos/src/wiring/observe_declarations.rs:16`, `apps/fgos/src/wiring/observe_query.rs`

## Overview
Give the `land` component its own composition root in the host: `apps/fgos/src/wiring/land.rs` (verb parse, ports,
run, answer) and `apps/fgos/src/wiring/land/refusal.rs`; remove the land verb from the supervision provider. Supervision
keeps deciding when to land and reading refusals; it calls nothing of land's internals.

## Requirements
- `fgos land` keeps its selector, operation id `land.run`, contracts `land.run.request/outcome` and `--catch-up`;
  `--test` is refused as an unknown flag by the host parser.
- Answer JSON drops `gatesRun`, `gatesReused`, `gateMs`, `gateReports`, `widensSettled`, `widensDropped`,
  `checkpointWarning`; keeps `mainSha`, `landedPaths`, `retries`, `outsideSteps`, `slotHeldMs`, `slotWaitMs`,
  `worktreesRemoved`, `worktreesKept`, `tailSteps`, `tailMs`, warnings, branch fields. `clear-widens` tail step goes
  (widens are the checkpoint's now). A refusal still appends `steps reached: ...`.
- `run_land` no longer reads pending widens, composes no backlog port, reads no `land` config. It fills
  `LandCommand.derived` from `verify.regenerate.files` through the config door (trusted main root), so the land crate
  stays config-free and generated files both sides regenerated do not count as base overlap.
- `land_progress` takes `(phase, attempt)` (the gate slot is gone).
- `sweep_candidates` frees only retained land chains (gate candidates no longer exist).
- Fast-lane widen (`:5164`) reads `verify.regenerate.files` through the config door.
- `apps/fgos/src/wiring/worktree.rs:341,457-458` (land target listing and trim): the `pool/<k>` children of the land
  target are listed as leftovers and trimmed once; the root stays (release check builds there).
- Doctor: delete the `land.gates`-not-empty check (`land_gates`, `doctor/supervision.rs:83-91`, arm `:37`, id `:13`)
  and its registry row (behaviour removed: land has no gates). Harden 5i (parked) also edits this file for the
  worker-slot row: different rows.
- Observe: register `packages/land/rust/observe-kinds.json` beside supervision's.
- Refusal categorisation (`land_refusal.rs` → `land/refusal.rs`): map `land-base-overlap` (category: conflict,
  step `prepare`); delete mappings of retired codes; keep `land-conflict-aborted` etc.
- `routing.rs`: the land frame's list flags (`:941`) lose `--test`; the client stops sending `tests` (`:1001-1002`).
- `--test` on `fgos land` is refused by the land handler with the `retired_flags` hint (phase 4 lists it in the route):
  "fgos land no longer runs tests; verification runs before land (coding doctrine, `fgos release check --worktree`)".
- Head frame port: `impl RelayPorts::plan_file_change` in `apps/fgos/src/wiring/head_relay.rs`. Paths: the changed
  `plans/<dir>/plan.md` files the paths land would commit (the named paths, directories and globs expanded against the
  main checkout's changes, as the scoped commit selects them), each with its trunk-tip bytes and working-tree bytes;
  branch: the plan files the branch changed since its merge base with the trunk (`changed_paths(merge_base, branch tip)`),
  trunk-tip bytes vs branch-tip bytes, so a marker the trunk added after the branch's base never refuses a branch that
  did not touch that plan (red-team R30). Each goes to
  `fgos_supervision::plan_guard::plan_file_change` with the rules the contract names; the first refusal becomes a
  `Refusal` with its code.
- Under Q8 only: fill the `LandPorts` consent port from the human gate (`fgos-human-gate` `require`).

## Related Code Files (owned by this phase, exclusively)
- Create: `apps/fgos/src/wiring/land.rs`, `apps/fgos/src/wiring/land/refusal.rs` (`git mv` from `supervision/land_refusal.rs`)
- Modify: `apps/fgos/src/wiring/head_relay.rs` (the port), `apps/fgos/tests/head_relay.rs` (its wiring proof)
- Modify: `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/wiring/mod.rs` (whole file, incl. `mod land;` and
  phase 6's `mod backlog_checkpoint;`), `apps/fgos/src/main.rs`, `apps/fgos/src/wiring/worktree.rs`, `apps/fgos/src/cli_projector.rs`, `apps/fgos/src/routing.rs`,
  `apps/fgos/Cargo.toml` (dep `fgos-land`), `apps/fgos/src/wiring/doctor/supervision.rs`,
  `apps/fgos/src/wiring/observe_declarations.rs`, `apps/fgos/src/wiring/observe_query.rs`,
  `apps/fgos/src/wiring/unit_run_host/tests/mod.rs` (fixture YAML `land:` → `verify:`)
- Modify: `packages/distribution/contracts/doctor-registry.v1.json` (`:46`, `:527`), `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md:189`
  (the row `land-gates-configured` is gone from both; `test/setup/registrations.test.mjs` no longer pins it on main or harden)
- Modify: `apps/fgos/tests/supervision_verbs.rs` (land verb tests: the ones that pin gate fields drop those
  assertions only where the field is gone; parse tests for `--test` retire, behaviour removed)

## Tests
- Extend the existing land-verb answer test in `supervision_verbs.rs` (or the in-file tests of the moved refusal module)
  to assert the answer has no `gatesRun` and a refusal `land-base-overlap` maps to its category (one proof each; the
  behaviour itself is owned by `packages/land/rust/tests/land.rs`).
- `routing.rs` in-file tests that send `--test` to the land frame: retire (behaviour removed) and keep one asserting
  `--test` is not forwarded.
- `apps/fgos/tests/head_relay.rs`: one new test (the file's scratch projects hold no git repository, so no existing test
  reaches the port; it is the port's one wiring proof): in a scratch repo with a trunk, a lead's paths land of
  its plan directory whose working-tree `plan.md` changes the footprint, named through the directory path, is refused
  `footprint-change-refused` and writes no ticket. It owns the port wiring (path expansion, trunk read); the rules are
  owned by `packages/supervision/rust/tests/plan_guard.rs`, the frame by the phase 4 vectors.

## Success Criteria / Verify (on the merged 6+7 tree, phase 8 step 1)
```
cargo test -p fgos --test supervision_verbs --test head_relay
cargo test -p fgos --lib -- routing wiring::land wiring::supervision unit_run_host
cargo clippy -p fgos -- -D warnings
```
