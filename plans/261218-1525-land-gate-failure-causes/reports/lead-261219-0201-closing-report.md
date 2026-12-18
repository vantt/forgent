# Closing report: land gate failures grouped by cause, the surviving load-flake causes fixed

Plan `261218-1525-land-gate-failure-causes`, phase 4 (integrate, re-measure). Branch `plan/li13`, worktree
`forgent-worktrees/li13`, rebased on `origin/main` `550a5d068d`. Rows `p-ein2j3mkf7` (source), `p-egzfva5zkx` and
`p-v3lldourz3` close with this plan. Plan and phase status stay `draft`; the lead runs the closing gate and lands.

## What the plan changed

| Phase | On main | Change |
|---|---|---|
| 1 | `1fc2d84113` | 26 write-then-run sites in 13 `apps/fgos` files go through `fgos_process::test_support::install_script` / `install_executable`; no test of the `fgos` bin re-points the process `FGOS_STATE_ROOT` (the `mailbox_body` cause) |
| 2 | `07266be846`, `9ed6de2209` | 47 sites in 22 package and domain files go through the same door, `controller_launch.rs` (record #2) among them; five crates take the `test-support` dev-dependency; no crate was refused |
| 3 | `ad62ba4457` | The dev launcher publishes through the one stage door (`publishGitAddon`) and never writes into a published addon directory |
| 4 | this branch | Phase 1's two `apps/fgctl` sites (`uninstall_surface.rs`, `git_wal_activation_gate.rs`): fgctl's `fgos-process` dev-dependency takes feature `test-support` (no `Cargo.lock` change) and both go through `install_script`; census regenerated; `apps/fgctl/Cargo.toml` added to the footprint with the reason in `plan.md` |

After phase 4 no Rust test under `apps/`, `packages/` or `domains/` writes a file and runs it outside
`fgos_process::test_support`. The remaining `0o7xx` mode lines are directories, files that are only given a mode and
never run, stubs that are only looked up on `PATH`, or production writers (phase 1 and phase 2 closing reports list
each one).

Phase 4 commits on `plan/li13`: `90c20c1c6e` test(fgctl), `ab4d797bf9` census, and this report.

## The four groups and who owns them now

| Group | Records | Owner now |
|---|---|---|
| A. Machine load from concurrent heavy gates | #1, #3, #4, #5, #6, #8, #22 | **Retired by the land split** (2026-12-16: land runs no build) and `443f93c6f9` (60 s hang guard for the architecture test). The remainder (pre-commit plan check reading the authority model with a 5 s timeout) went with plan `261217-2109-plan-contract-node-check-retired`, landed `9b9bd75fe5` |
| B. Tests that fail under load and pass alone | #2, #9, #16, #17, #18, #19, #25 | **Fixed here** for the surviving causes: the ETXTBSY class (phases 1, 2 and 4, record #2 included), the `mailbox_body` state-root race (phase 1), the addon digest race (phase 3, row `p-v3lldourz3`). #9, #16, #17, #18, #19, #25 were fixed test by test before this plan (`443f93c6f9`, `ca923530ac`, `41f82483a9`, `c2f53aece8`, `c11f4f9c1c`, `4a69316784`). **Remainder:** `store_lock_multiprocess` in `fgos-observe` stays on row `p-754tnyv3e3` (lock timing, its test spawns its own binary, not a write-then-run site) |
| C. Red the branch did not cause | #7, #13, #14, #15, #20, #21, #23 | **Rows** `p-ch3ylgdvwj` (trunk verifier) and `p-4k7nx6y7yu` (trunk red), and plan `261218-1502-review-findings-and-red-origin` (red-check origin). The pending-row path is retired: land renders no work-item file |
| D. A real defect in the branch, caught as designed | #10, #11, #12, #24 | **None needed**: refusals working as designed. #24 cannot recur (`verify.regenerate.run` runs `cargo fmt --all` first) |

## Combined stress (criterion 4, phase 4 step 1)

Combined tree `cb81f527bf` (phases 1 to 3 on main plus the fgctl change; the same content was rebased as `90c20c1c6e`), 2026-12-19 02:01 to 04:21 (Asia/Saigon),
private `CARGO_TARGET_DIR`. Three streams ran at the same time:

- **Phase 1 stream:** the test binaries `cargo test --no-run` built for `fgos` and `fgctl`, 20 iterations, each set
  run straight from its binary with `--test-threads=8` and the environment cargo gives a test (`CARGO_MANIFEST_DIR`,
  `CARGO_BIN_EXE_fgos`, `CARGO_BIN_EXE_fgctl`).
- **Phase 2 stream:** the same for the nine package and domain crates plus `fgos-mailbox`.
- **Phase 3 reproduction:** `phase-03-cause.md`'s `repro.sh` loop with its own `CARGO_TARGET_DIR` (so its launcher
  builds never relink the binaries under stress): the dev launcher stages before the six Node files and again 25 s into
  the run.

No stream ran `cargo` in the build directory of the binaries it stressed (phase 1's lesson). Load average 6 to 23
for the whole window (other heads were building on the same machine).

| Stream | Set (binary / filter) | Tests per run | Runs | Test runs | Failed |
|---|---|---|---|---|---|
| 1 | `fgos` bin: `doctor::identity`, `doctor::packaging`, `doctor::run_supervisor`, `gateway_control`, `wiring::supervision`, `unit_run_host`, `wire_agents`, `mailbox_body`, `questions` | 189 | 20 | 3,780 | 0 |
| 1 | `fgos` all: `cli_tests`, `git_recover_confirm_dead`, `human_gate_verb`, `mailbox_routes`, `pack_release`, `workflow_verbs` | 200 | 20 | 4,000 | 0 |
| 1 | `backlog_door` | 29 | 20 | 580 | 0 |
| 1 | `questions_head` | 14 | 20 | 280 | 0 |
| 1 | `supervision_verbs` | 52 | 20 | 1,040 | 6 (load, below) |
| 1 | `fgctl` all: `uninstall_surface` | 7 | 20 | 140 | 0 |
| 1 | `fgctl` `git_wal_activation_gate` | 4 | 20 | 80 | 0 |
| 2 | `fgos-coding` all: `authority_verb`, `plan_check` | 51 | 20 | 1,020 | 0 |
| 2 | `fgos-distribution` lib: `agent_config`, `agent_hooks`, `init::tests::preflight`, `holder_lock_gate_drains...`, `launcher`, `shim` | 67 | 20 | 1,340 | 0 |
| 2 | `fgos-distribution` `pin_drift` | 4 | 20 | 80 | 0 |
| 2 | `fgos-event-store` `git_children`, `read_head_children`, `sync_unchanged_mirror`, all `seal_publication` | 1 + 7 + 1 + 18 | 20 each | 540 | 0 |
| 2 | `fgos-execution-engine` all: `assignment_runner`, `confinement_driver` | 64 | 20 | 1,280 | 0 |
| 2 | `fgos-execution-engine` `unit_run` | 78 | 20 | 1,560 | 2 (load, below) |
| 2 | `fgos-execution-engine` `transport_round` | 41 | 20 | 820 | 0 |
| 2 | `fgos-git` lib `driver`; all: `head_in_listing`, `head_switch`, `land_push_catch_up`, `publication_children`, `scoped_commit_sync`, `sequence`, `ssh_transport`; `non_repository_spawns_no_git` | 45 + 92 + 2 | 20 each | 2,780 | 0 |
| 2 | `fgos-git` `publication` (whole binary in runs 1 to 3, the two hook tests after) | 46 / 2 | 20 | 172 | 0 |
| 2 | `fgos-holder-lock` `borrow_git`; `fgos-identity` `signing_fingerprint_once` | 8 + 1 | 20 each | 180 | 0 |
| 2 | `fgos-land` `land` (whole binary in runs 1 to 3, the three hook tests after) | 70 / 3 | 20 | 261 | 0 |
| 2 | `fgos-run-supervisor` `controller_launch` (record #2) | 13 | 20 | 260 | 0 |
| 2 | `fgos-run-supervisor` `head_request` | 123 | 20 | 2,460 | 6 (load, below) |
| 2 | `fgos-mailbox` all: `nudge`, `nudge_typed`, `verbs` | 28 | 20 | 560 | 0 |
| 3 | addon reproduction: six Node files (87 tests), launcher stage before and 25 s into each run | 87 | 67 | 5,829 | 0 |

Totals: 23,213 Rust test runs with 14 failures, 0 of them "text file busy" and 0 in `mailbox_body`; 67 reproduction
runs, 66 of which recompiled `fgos-node-addon` mid-run, with 0 failures, 0 `digest mismatch` lines, and the published
`fgos.node` digest (`42ee44a2ef7d`) unchanged across every run.

### The 14 failures, classified

None is a write-then-run site, none says "text file busy", and each passed when run alone afterwards.

| Test | Failed | Cause | Alone |
|---|---|---|---|
| `supervision_verbs::a_full_tick_defaults_a_due_question_once_and_a_key_of_zero_defaults_none` | 5 of 20 | `deadline: must be later than now`: a 5 s deadline set before two `questions ask` children (phase 1 follow-up; friction `test-flake-under-load` 2026-12-18 17:04) | phase 1: fails alone at load 100 too; not rerun |
| `supervision_verbs::wake_with_no_live_supervisor_and_an_unhandled_event_starts_one_through_session_start` | 1 of 20 | The served head start had not happened when the wake returned (timing) | 5 of 5 pass |
| `head_request::a_forwarded_raise_uses_the_project_store...`, `a_real_git_status_ticket_read...` | 2, 1 of 20 | `a REPLY frame: Closed`: the client's 15 s read timeout ran out while the served host ran | 8 of 8 pass (one took 20.9 s) |
| `head_request::with_wait_sec_unset...`, `a_queued_check_names_the_seat_holder...`, `a_red_check_names_its_log...` | 1 each | `the release run did not settle`: the 20 s `settled_ticket` deadline | 6 of 6 pass |
| `unit_run::run_loop::a_batch_throws_the_failure_that_came_first_in_time_not_first_in_order` | 2 of 20 | Time order of two failures inverts under load (phase 2 saw it too) | 3 of 3 pass |

## Re-measure against the baseline (criterion 6, today's reading)

Same query as `planner-261218-1525-land-gate-failed-causes.md` §"Baseline for the re-measure": the records in
`.fgos/runtime/coding/verify/*/*.json` of the main checkout since 2026-12-16, and `fgos friction list --json` counted
by `errorClass` since 2026-12-16.

| Signal | Baseline (2026-12-18 15:25) | Now (2026-12-19 04:30) |
|---|---|---|
| `fgos coding verify` records | 8: 2 green, 5 red at `tests`, 1 red at `authority` | 12: 2 green, 8 red at `tests`, 1 red at `authority`, 1 red at `citations` |
| friction `test-flake-under-load` | 2 | 5 |
| friction `verify-addon-digest-race` | 1 | 1 |

The rise is not a regression: no verify record is newer than 2026-12-18 16:57, and the fixes landed after that
(phase 3 at 22:17, phase 1 at 00:56, phase 2 at 01:33). The three new `test-flake-under-load` records are a git
timeout under load (plan `261218-1529-land-git-timeout-traced-and-named`), phase 3's own note that
`test/distribution/native-addon.test.mjs` takes 13 to 17 minutes on this machine, and phase 1's 5 s deadline test;
none is an ETXTBSY, `mailbox_body` or digest-mismatch record. So the signal that proves the outcome on real gates can
only be read after verify runs on the fixed trunk: that is the follow-up below.

## Gates (phase 4 change, on the rebased branch)

| Gate | Command | Exit | Result |
|---|---|---|---|
| format | `cargo fmt --all --check` | 0 | clean |
| lint | `cargo clippy -p fgctl --tests -- -D warnings` | 0 | clean |
| own tests | `cargo test -p fgctl` | 0 | 1 + 18 + 4 passed |
| affected | `fgos coding test run --base origin/main --dir <worktree>` | 1 | Node: 106 files run (24 heavy deferred), 858 cases, 6 red in 5 files on the first pass, 3 files still red on the door's rerun (environment, below). Rust: `fgctl` 23 of 23 passed; cargo stopped at the `fgos` bin, 753 passed, 1 red (environment, below) |
| one door | `node scripts/git-one-door-scan.mjs --root . --write-census` | 0 | 0 undeclared sites; census regenerated on the rebased tree |
| census | `test/setup/git-mutation-census`, `test/git/e3-census`, `test/githooks/census-drift` | 0 | 15 of 15 |
| plan | `fgos coding plan check <plan dir> --dir <worktree>` | 0 | ok |
| stress | the three streams above | | 0 ETXTBSY, 0 `mailbox_body`, 0 `digest mismatch`; 14 load reds classified |
| closing gate | `fgos release check --worktree <path>` | not run | the lead runs it before land |

### Reds not caused by this change

- **Worktree environment (red alone too, same as phases 1 and 2):** `session_rotation_hook::a_session_opened_by_hand...`
  (`fgos` bin) reads the checkout's `.fgos/project.json`; `test/config/committed-config-render.test.mjs` and
  `test/config/verify-regenerate-formats-rust.test.mjs` read `.fgos/config.yaml`; the two
  `test/setup/instruction-projections.test.mjs` cases find the tracked projections stale against a fresh render. A
  provisioned linked worktree keeps every tracked `.fgos/` path skip-worktree and absent. This change touches no
  `.fgos/`, `AGENTS.md`, `CLAUDE.md`, `core/`, `scripts/` or `test/` file.
- **Load (passed on the door's rerun):** `test/docs/run-doors-doctrine.test.mjs` and
  `test/scripts/project-agents.test.mjs` each failed once with `start-rule-set-invalid: rule-set-malformed: ... EOF
  while parsing` (a rule-set file read while another file of the same run wrote it), at load average 199 to 277 from
  other heads. Neither reads a file this change touches.
- Because cargo stopped at the `fgos` bin, the door ran no other Rust crate; the combined stress above ran every
  touched test of those crates 20 times on the same tree.

## Follow-ups

1. **Live re-measure (criterion 6, `[debt-ok]`, the plan's one named follow-up).** Owner: the lead of this plan, who
   asks the secretary to open the row. Seven days after the land, rerun the query above (verify records since the
   land, and friction `test-flake-under-load` and `verify-addon-digest-race` since the land) and count the red
   `fgos coding verify` records whose failing tests pass alone. Done when that count and both friction classes fall
   below the baseline (5 red at `tests` of 8; 2; 1), or the report names what is left and its owner.
2. **`supervision_verbs::a_full_tick_defaults_a_due_question_once...`** fails 5 of 20 under load (5 s deadline before
   two child processes). Needs its own row (phase 1 named it; not opened yet).
3. **`head_request` fixed deadlines under load** (15 s reply read, 20 s settle): 6 failures in 3 of 20 runs, all pass
   alone. New candidate row; not a write-then-run site.
4. **`unit_run::run_loop::a_batch_throws_the_failure_that_came_first_in_time...`** inverts under load (2 of 20; phase 2
   saw it too). Candidate row.
5. **Production writers a test runs right after** (`holder-lock` `borrow_vectors::write_hook`, `run-supervisor`
   `supervise/terminal.rs`'s launcher script) keep the ETXTBSY window; their tests use `retry_on_busy`. From phase 2;
   outside this plan's frame (test sites only).
6. **Group B remainder** `store_lock_multiprocess` stays on `p-754tnyv3e3`; git timeouts under load stay with plan
   `261218-1529-land-git-timeout-traced-and-named`.
7. **Ideas for the owner, not built (RUL104):** a guard that keeps Rust tests on `install_script`, and a free-disk
   floor for `fgos coding verify` (measure report, "Ideas for the owner").
