# Phase 1 closing: app tests install executables through one door; the mailbox body cause

Plan `261218-1525-land-gate-failure-causes`, phase 1, branch `plan/lp1` rebased on `origin/main` `d01be050aa`.
Status stays `draft`; the lead lands it.

## What changed

- **ETXTBSY sites.** The mode inventory matched 49 files under `apps/fgos` and `apps/fgctl`. 26 sites in 13
  `apps/fgos` files wrote a file, set an executable mode and then ran it; each now goes through
  `fgos_process::test_support::install_script` (and `install_executable` for the one `fs::copy` in
  `workflow_verbs.rs`). Assertions are unchanged; no retry, sleep or skip was added. The other matches only make
  directories, set a mode they never run (`migrate_portfolio`'s mode-preservation file), or are stubs the code only
  looks up on `PATH` and never starts (`seat_binding`, `doctor/workflow.rs` `stub_clis`, `unit_run_host`
  `stub_runner`, the `dispatch explain` bins in `cli_tests`, the `doctor/git.rs` hook).
- **`mailbox_body` red.** The test's own directory was not the cause (see `phase-01-stress.md`): the mirror read
  opened its Git driver on `FGOS_STATE_ROOT`, which `doctor::identity`'s shared-directory test set for the whole
  process to a world it removes at its end. That test now publishes and runs its row in the child it already started,
  with the root pinned there, and `questions`' checkout-head test no longer re-points the process state root. No test
  of the `fgos` bin sets `FGOS_STATE_ROOT` for its process any more.
- **Census.** `packages/git/contracts/mutation-census.v1.json` regenerated on the rebased branch (it pins the
  digests of the changed test files).

## Proof

| Gate | Command | Exit | Result |
|---|---|---|---|
| format | `cargo fmt --all --check` | 0 | clean |
| lint | `cargo clippy -p fgos --tests -- -D warnings` | 0 | clean |
| own tests, rebased | `cargo test -p fgos --bin fgos` | 101 | 753 passed, 1 failed: `session_rotation_hook` (environment, below) |
| own tests, rebased | `cargo test -p fgos --test all -- cli_tests:: mailbox_routes:: pack_release:: workflow_verbs::` | 0 | 194 passed |
| own tests, rebased | `cargo test -p fgos --test backlog_door` / `questions_head` / `supervision_verbs` | 0 / 0 / 0 | 29, 14, 52 passed |
| affected | `fgos coding test run --base b5362f0939` | 1 | Node 858 cases, 7 red, 4 still red alone (environment, below); Rust stopped at the `fgos` bin red above |
| one door | `node scripts/git-one-door-scan.mjs --root . --write-census` | 0 | 0 undeclared sites |
| census | the three census tests | 0 | 15 of 15 |
| plan | `fgos coding plan check plans/261218-1525-land-gate-failure-causes` | 0 | ok |
| stress | `phase-01-stress.md` | | 3,958 test runs, 0 ETXTBSY, 0 `mailbox_body`; 2 failures classified there |

## Reds not caused by this phase

- `session_rotation_hook::a_session_opened_by_hand...` and the Node files `committed-config-render`,
  `verify-regenerate-formats-rust`, `instruction-projections` (2 cases): they read `.fgos/config.yaml`,
  `.fgos/project.json` or the projections from the checkout, which a provisioned linked worktree marks
  skip-worktree and does not write. Environment of the worktree; they read no file this phase changed.
- Load timing: `mailbox_routes::need_ack...` (detached child > 60 s, 3 of 3 alone pass), `backlog_add` lock-busy,
  `backlog_checkpoint` child timeout (each passed alone), and `supervision_verbs::a_full_tick...` (below).

## Left for others

1. **`apps/fgctl` (2 sites, `uninstall_surface.rs`, `git_wal_activation_gate.rs`).** fgctl's dev-dependency on
   `fgos-process` lacks the `test-support` feature, and `apps/fgctl/Cargo.toml` is outside both phase footprints.
   Needs one line in that manifest (no `Cargo.lock` change) and the two swaps; the lead decides where it goes.
2. **`supervision_verbs::a_full_tick_defaults_a_due_question_once...`** fails under load (a 5 s deadline before
   two `questions ask` children). Not a write-then-run site; friction recorded as `test-flake-under-load`. Needs
   its own row.
3. **Running a test binary outside cargo while cargo relinks `debug/fgos`** gives `NotFound` on spawn; it hit the
   stress harness once. It is a harness property, noted only so the phase 4 combined stress does not loop cargo in
   the same target dir as the binaries it runs.
