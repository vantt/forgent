# Phase 1 stress: app tests that run a file they wrote, under a parallel `cargo test -p fgos`

Plan `261218-1525-land-gate-failure-causes`, phase 1. Measured 2026-12-19 00:27 to 00:55 (Asia/Saigon) in the linked
worktree `forgent-worktrees/lp1` (branch `plan/lp1`), private `CARGO_TARGET_DIR`, machine load average 18 to 140
(other heads were building).

## Method

Twenty iterations. Each iteration ran every test that reaches a converted site, through the test binaries that
`cargo test -p fgos` built, with the environment cargo gives a test process (`CARGO_BIN_EXE_fgos`,
`CARGO_MANIFEST_DIR`, `TMPDIR`). For the whole time a second loop ran `cargo test -p fgos --no-fail-fast` in the same
worktree (six full runs plus a seventh cut off at the end).

| Set | Tests per run | Runs | Passed | Failed |
|---|---|---|---|---|
| `fgos` bin unit tests: `doctor::run_supervisor`, `doctor::identity`, `unit_run_host`, `mailbox_body`, `questions`, the keeper and shell-pin tests | 91 | 20 | 1820 | 0 |
| `all`: the 17 `cli_tests`, 4 `mailbox_routes` and 3 `pack_release` tests that reach a converted helper (`init_on_macos_...`, a 24th, builds only on macOS) | 23 | 20 | 460 | 0 |
| `all`: `workflow_verbs::` | 26 | 20 | 520 | 0 |
| `backlog_door`: the two tests that install a git wrapper | 2 | 20 | 40 | 0 |
| `questions_head`: the four tests that install the host forwarder | 4 | 20 | 80 | 0 |
| `supervision_verbs`: the whole target (every scene installs the stub pack) | 52 | 20 | 1038 | 2 |

No run failed with "text file busy", and `mailbox_body` failed 0 times in 20 runs while the parallel full runs
also ran it.

## The two failures, classified

1. `a_full_tick_defaults_a_due_question_once_and_a_key_of_zero_defaults_none` (iteration 1): `deadline: must be later
   than now`. The test sets a deadline 5 s ahead and then runs two `fgos questions ask` children; under load the
   second ask arrives after it. Not a write-then-run site: the 5 s window is the cause. It also failed in a full
   target run and 2 of 3 times alone at load 100 before the stress started. Recorded as friction
   (`test-flake-under-load`); follow-up below.
2. `fast_lane_lands_one_plan_commit_and_starts_one_lead_and_at_the_cap_writes_the_plan_ready` (iteration 3):
   `session-start-unavailable: No such file or directory`, the spawn of `host_binary()` (the built `fgos`), which no
   test writes. The parallel loop's second `cargo test` started at 00:31:55 and re-linked `debug/fgos` (its ctime
   is 00:31:57) while iteration 3's `supervision_verbs` run was spawning it. A harness collision (a test binary run
   outside cargo while cargo relinks the binary it spawns), not a phase 1 site. Five reruns alone: 5 passed.

The parallel full runs failed only on tests outside phase 1: `session_rotation_hook::a_session_opened_by_hand...`
in every run (it reads the checkout's `.fgos/project.json`, which a linked worktree does not materialize: environment,
not code), and in run 1 `backlog_add::two_adds_of_one_idea_at_once...` (`lock-busy` after 10 s) and
`backlog_checkpoint::verb::lead_role_caller_with_no_agent_ancestor...` (child did not finish); both passed alone.

## mailbox_body: the cause, reproduced before the fix

Two concurrent `fgos --bin` runs of `wiring::` on the branch point failed both, with `git-driver-io: No such file or
directory` at the first mirror read. A temporary probe in the test (a 20 s loop of `BodyMirror::resolve`, run in two
concurrent full `wiring::` runs) printed:

```
state_root="/var/tmp/lp1/fgos-doctor-identity-shared-world-205393/state" exists=false err=... git-driver-io: No such file or directory
```

So the driver was opened on `FGOS_STATE_ROOT`, which `doctor::identity`'s shared-directory test had set for the
whole process to a world it removes at its end. The test's own directory (`fgos-body-mirror-<pid>`) was never the
cause. Run alone, or beside only that test, the window is too narrow to hit (0 of 15 pairs, 0 of 1339 looped reads).
