# Phase 1: move the two misplaced pieces and correct the model

## Inputs

- `plan.md` of this plan: Facts and Choices.
- `docs/platform/component-authority/spec.md` sections 2.1, 3.2 and 7; `docs/platform/process/spec.md` section 4.
- The rows `land`, `supervision` and `agent-confinement` in `packages/component-authority/model/components.yaml`; the
  rows `CTR003`, `CTR006` and `human-gate/human-gate-event-payloads.v1` in `contracts.yaml` beside it.

## Files this phase may write

The footprint of phase 1 in `plan.md`. The census and the five platform views are generated: run the regenerate
command, never edit them by hand.

## Steps

1. Run `fgos coding authority check --all` and keep the output. If it names an edge that `plan.md` does not list, fix it
   here only when it belongs to one of the same files; otherwise report it to the lead.
2. The proof comes first, as its own commit. In `packages/execution/engine/tests/transport.rs` add one Linux-only test,
   `a_directory_sweep_stops_what_runs_inside_and_spares_what_runs_outside`, against today's
   `worker_home::ProcSweeper`: a child whose working directory is inside a temporary directory is stopped, a child
   outside it keeps running, and the answer lists no survivor. Commit that file alone, before any other edit, with the
   test green. This commit is E1 and E2 of the plan's Land gates. No existing test proves this: the engine tests use
   doubles, or a home with no process in it.
3. Supervision types. Move the `PendingWiden` struct, with its doc comment and derives, from `pending.rs` to
   `portfolio.rs`, and import it in `pending.rs`. Do not re-export it from `pending`. Change every import:
   `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/wiring/backlog_checkpoint.rs`,
   `apps/fgos/tests/backlog_checkpoint.rs` and `packages/supervision/rust/tests/portfolio.rs`. `PendingPlan`,
   `PendingStore` and `PendingFile` stay where they are. The JSON on disk does not change. Then move `admissible` from `portfolio.rs` to `pull_order.rs`, beside `commitment_hold`. Update `supervisor.rs` and the
   helper in `packages/supervision/rust/tests/portfolio.rs`.
4. The sweeper. Create `packages/process/rust/src/sweep.rs` and declare it in `lib.rs`. Move `HomeSweeper`,
   `ProcSweeper`, `processes_inside` and `without_deleted_suffix` there from `worker_home.rs`, bodies unchanged. Rename
   the trait to `DirSweeper`, because this crate knows no worker home, and word its comment for any directory. Keep in
   `remove_worker_home` the note on why an agent CLI leaves a server behind. Update `round.rs`, `cleanup/host.rs`, the
   comment in `cleanup/mod.rs`, `unit_run_host/terminal.rs` and the two engine test files.
5. Move the test of step 2 into `packages/process/rust/tests/sweep.rs`, declared in `tests/all.rs`, Linux only like
   `signal_identity.rs`, and point it at `DirSweeper`. Remove it from the engine test file. Its assertions do not
   change.
6. The model. Read each row fresh, then run `fgos coding authority declare --kind component --update --row <file>` once
   per component. `--update` needs no `--approved-by`. Write the two crate-root exceptions only when `q-s74xar5r3e`
   is answered A; on any other answer stop and report to the lead. A field you send replaces the whole field, so `exceptions` and `paths` carry every current line you
   keep.
   - `land`: drop `apps/fgos/src/wiring/land.rs` and `apps/fgos/src/wiring/land/` from `paths`. Add the exception
     `packages/land/rust/src/lib.rs`, `hexagon: infra`.
   - `supervision`: add `packages/supervision/rust/src/lib.rs`, `hexagon: entry`, and
     `packages/supervision/rust/src/portfolio_verdict.rs`, `hexagon: domain`.
   - `agent-confinement`: add `packages/execution/engine/src/confinement/request/`, `orchestration-ring: dispatcher`.

   Each `reason` says what the file does. The reason for the supervision root also says that it holds no logic and that
   only the composition root depends on the crate. `declare` has no update for a contract row, so edit those three in
   `contracts.yaml`: `CTR003` gets `provider: execution-core`; `CTR006` gets the one consumer `execution-core`;
   `human-gate/human-gate-event-payloads.v1` gets `consumers: []`.
7. The documents. In `docs/platform/component-authority/spec.md` section 7 add a dated entry at the top, in Vietnamese
   like its neighbours: the crate-root rule from Choices, why the checker was not changed, what the `entry` label stops
   judging, and the row that covers it (`p-y6kt3hpykj`). In `docs/platform/process/spec.md` section 4 add one bullet for
   the directory sweep.
8. Run `verify.regenerate.run` from `.fgos/config.yaml`, then the checks below, and commit.

## Verify

| Command | Passes when |
|---|---|
| `fgos coding authority check --all` | `ok; 0 violation(s)` and `0 problem(s)` |
| `fgos coding authority render --check` | no drift |
| `cargo test -p fgos-process --test all sweep` | green |
| `cargo test -p fgos-supervision` | green, no expected value changed |
| `cargo test -p fgos-execution-engine --test all --test transport_round --test confinement_cleanup` | green |
| `cargo test -p fgos-coding --test all authority_model_checks` | green: the real model obeys its schema. Linking needs `ORT_LIB_LOCATION`, the directory `archiveDirectory()` of `scripts/ort-static.mjs` names. |
| `fgos coding test run --base <branch point>` | no red that the branch point does not have |
| `fgos coding verify --base main` | green on the committed tree |

Then check criteria 2, 3, 4 and 7 of `plan.md` by command or by reading the diff, and run E1 to E3 of the plan's Land
gates. Do not squash or rewrite the commit of step 2: E1 and E2 read it.

## Rollback

Revert the phase commit. Nothing outside the branch changes before the land.
