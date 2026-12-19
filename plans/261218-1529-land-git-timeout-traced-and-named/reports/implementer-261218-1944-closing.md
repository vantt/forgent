# Closing report: phases 1 and 3 (and the plan as a whole)

Branch `plan/gt13`, worktree `forgent-worktrees/gt13`, based on `origin/main`. Phases 2 and 4 were already on main.
Plan and phase status unchanged (`draft`); the closing gate (`fgos release check`) and the land are the lead's.

## Phase 1: a refusal names its land step and the Git command

- `packages/land/rust/src/land.rs`: `LandRefusal` gains `step` (the land step it arose in: `sync`, `prepare`,
  `commit`, `push`, `publish`), `at` (the sub-step of the Git call, set by `at(...)`) and `timed_out` (the Git
  command that ran out of time and its prepare, spawn and run times, read from the driver's `detail.command` and
  `detail.steps`). `from_git` appends the timed-out call to the detail, so `fgos backlog checkpoint` (`from_land`)
  answers it with no change of its own. One stamping helper (`in_step`) marks `sync_target` (both land kinds and
  the checkpoint's `sync_held`), the branch prepare, push and publish, and the paths commit and push.
- `apps/fgos/src/wiring/land.rs`: `run_land`'s out-parameter becomes `Reached { outside, refusal }`, so the land's
  own refusal reaches `refusal::record`; `apps/fgos/src/wiring/supervision.rs` (the other caller) moved with it.
- `apps/fgos/src/wiring/land/refusal.rs`: the recorded step is the land's; `step_of` (the code guess) stays only for
  a refusal outside every step. The friction detail names step, sub-step, code, time, branch and the timed-out Git
  command (never the refusal text).
- Observe kinds: `fgos.land.refusal.step` was declared in both `packages/supervision/rust/observe-kinds.json` and
  `packages/land/rust/observe-kinds.json`; once they differed every record was refused (found by the test). The
  `fgos.land.refusal` kind and its attributes now live in the land crate's declaration only (completing the
  hand-over `c614f30b4b` left pending), with the values `prepare, sync, fast-forward, commit, push, publish`.
- Proofs: `packages/land/rust/tests/land.rs`
  `a_git_call_out_of_time_in_the_sync_refuses_at_step_sync_naming_the_command_and_its_times` (a real 30 s plumbing
  deadline on the sync's `merge-base`, through the fixture's Git shim; about 34 s); `apps/fgos/src/wiring/land/refusal.rs`
  `a_refusal_inside_the_sync_is_recorded_at_sync_with_its_git_command_and_one_before_any_step_at_prepare` (renamed
  from the step-of-code test, now reads the metric attribute and the friction detail back).

## Phase 3: the catch-up's cost follows the move

- `refs.rs` `checkouts`: one `worktree list` per listing; each branch from its `branch` line, each topology from the
  admin directories (disk only). The per-worktree `symbolic-ref` and the per-worktree full resolution (`resolve_repo`
  plus `preflight`) are gone; `registered_checkout` resolves the one checkout a ref door runs Git in
  (`change_ref`'s fast-forward of a leased linked checkout).
- `land.rs` `catch_up_once`: lists the checkouts once before the CAS (that listing is also the CAS's `before`) and
  once after it (was three listings). The overlap status (`scan_main_checkout_overlap`) reads `git status` only for
  the move's paths and whatever stands in their way on disk (the `standing_in_the_way` rule the ignored-collision
  check already used), in one read per group of 256 pathspecs, never paged; a declared footprint still reads the whole
  status. The `pending` receipt (unrelated tracked dirt held the checkout back) is read at the tree update from the
  `update-index --refresh` it runs anyway plus an index-only `diff-index --cached <old>`; the same for the branch
  land's publish. Untracked bytes outside the move no longer make a receipt `pending` (they never affected the tree
  update); every refusal keeps its condition.
- `scoped_commit.rs`: `dirty_paths` reads under the literal prefix of each write entry (`fgos_write_scope::prefix`);
  `preflight_commit` takes `within: Option<&[String]>`. The land passes its named paths, `fgos backlog checkpoint` its
  index-feeder globs (prefix `plans`); the session-write publisher, the execution engine, the node addon and the tests
  pass `None` (unchanged). The scoped commit's selection and restore read under its writes.
- `inspect.rs`: `status` reads through `status_read` (pathspecs, whole answer), which the overlap scan uses.
- Test helper fold: `NEVER_A_PID` and `set_writer_process` live once in `packages/git/rust/tests/support/land.rs`
  (`#[allow(dead_code)]`: five other files include the fixture and do not use them); the copies in `incidents.rs`,
  `land.rs` and `land_push_catch_up.rs` are gone.
- Proof: `packages/git/rust/tests/land_push_catch_up.rs`
  `catch_up_starts_as_many_git_children_beside_linked_worktrees_and_untracked_files_as_without` (six linked
  worktrees, 300 untracked files and a tracked edit outside the move against a lone checkout; red before the change:
  64 against 34 children; equal after) and `catch_up_refuses_a_dirty_path_the_move_changes`, extended with an
  untracked file standing where the move needs a directory (still `main-checkout-dirty-overlap`, naming it).
- Docs: `docs/platform/git/spec.md` (catch-up row, ScopedCommit row, decision history 2026-12-18),
  `docs/platform/land/spec.md` (`LandRefusal` row, the refusal record, decision history),
  `changelog.d/261218-1529-land-git-timeout-traced-and-named.md`.

## Spawn count before and after (criterion 4)

Probe: a scratch binary outside the repository calling `fgos_land::land::land` with the driver's Git program set to a
counting wrapper (each Git child appends one line), built `--release` once against `origin/main` (`66e6a0e080`,
exported with `git archive`) and once against this branch. Fixture per run: bare origin, a main clone two commits
behind with 40 tracked files, N linked worktrees, 300 untracked files, one edited file for the paths land and a topic
branch for the branch land. Phase 2's strace count on its fixture was 86 / 196 (paths, 0 / 28 worktrees) and 257 / 733
(branch); the wrapper counts the same Git children.

| land | linked worktrees | before (spawns, wall, load) | after (spawns, wall, load) |
|---|---|---|---|
| paths (the checkpoint's path) | 0 | 84, 45.9 s, 23.9 → 26.1 | 81, 4.0 s, 13.4 → 13.4 |
| paths | 28 | 224, 144.5 s, 22.0 → 19.8 | 81, 3.2 s, 11.9 → 11.9 |
| branch | 0 | 252, 119.3 s, 24.2 → 22.5 | 228, 8.5 s, 13.0 → 12.4 |
| branch | 28 | 756, 65.2 s, 19.2 → 13.8 | 228, 7.0 s, 11.9 → 11.0 |

The spawn count no longer grows with linked worktrees (5.1 per worktree for a paths land and 18 for a branch land
before, 0 after). The wall times were taken at different loads (the machine eased from 24 to 12 during the runs), so
they show direction only, not a measured speed-up.

## Gates

Run on the plan branch (load 6 to 24 during the runs; the machine is shared). Main moved after the runs only by
`plans/backlog/` rows (`b29cf3b06f..9b8053e9bc`); the branch is rebased on `9b8053e9bc`, and fmt, plan check,
authority check and the drift script were re-run after the rebase.

| Gate | Exit | Result |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | clean |
| `cargo clippy -p fgos-git -p fgos-land -p fgos -p fgos-execution-engine -p fgos-node-addon -p fgos-supervision --all-targets -- -D warnings` | 0 | clean |
| `cargo test -p fgos-git` lib (skipping `wal::tests::ten_thousand_terminal_operations_have_no_record_directories`) | 0 | 138 passed |
| `cargo test -p fgos-git --test all` | 101 | 252 passed, 1 failed (`refs_remote::worktree_add_queued_on_admin_cannot_attach_after_delete`, load; see below), 8 ignored |
| `cargo test -p fgos-git --test all -- refs_remote::` (re-run twice) | 0 | 30 passed, twice |
| `cargo test -p fgos-git --test all -- land_push_catch_up::` (the plan's proof; the file is a module of `all`) | 0 | 30 passed |
| `cargo test -p fgos-git --test borrow_deadline --test land --test non_repository_spawns_no_git --test publication --test worktree` | 0 | 1 + 35 + 2 + 46 + 21 passed |
| `cargo test -p fgos-land` | 0 | 70 passed |
| `cargo test -p fgos --bin fgos -- wiring::land wiring::backlog_checkpoint wiring::session_write` | 0 | 9 passed |
| `cargo test -p fgos --test backlog_checkpoint` | 101 | 84 passed, 1 failed (`verb::lead_role_caller_with_no_agent_ancestor_refuses_person_only_transition`, load; see below) |
| the same test alone | 0 | passed |
| `cargo test -p fgos-supervision` (after the observe-kinds move) | 0 | all passed |
| `fgos coding authority check --diff origin/main --dir <worktree>` | 0 | 0 violations |
| `fgos coding plan check <plan dir>` | 0 | ok |
| `node scripts/git-one-door-scan.mjs --root <worktree>` | 0 | 0 undeclared sites; census unchanged (nothing to regenerate) |
| `node --test test/setup/git-mutation-census.test.mjs test/git/e3-census.test.mjs test/githooks/census-drift.test.mjs` | 0 | 15 passed |
| `node scripts/check-decision-citation-drift.mjs` | 1 | 2 findings, both in `plans/backlog/` rows this branch does not touch |

The closing gate `fgos release check --worktree <worktree>` is the lead's (host step of the plan); it was not run.

## Red classification

- `refs_remote::worktree_add_queued_on_admin_cannot_attach_after_delete` (fgos-git `all`): its child waits a fixed
  5000 ms for the worktree-admin lock the parent holds through `change_ref`; under the full suite at load 12 to 24
  the child timed out (`Timeout { waited_ms: 5000 }`). It passed alone and with its module twice. Not caused by this
  change: the change only removes Git children from that hold. Load-sensitive; recorded as friction
  `test-flake-under-load`.
- `verb::lead_role_caller_with_no_agent_ancestor_refuses_person_only_transition` (fgos `backlog_checkpoint`): a
  reparented child test with a 60 s finish bound, run beside 84 other tests at load 18; it passed alone in 4 s.
  Load-sensitive, not this change.
- `check-decision-citation-drift`: pre-existing trunk red in `plans/backlog/p-cxqcfeuzog-...md` and
  `plans/backlog/p-a35yslgjvu-...md`; the trunk-red row `p-a35yslgjvu` already owns it.

## Decisions made inside the frame

- The land stamps its step on the refusal (`LandRefusal.step`) instead of the host reading the last `outside_steps`
  entry: a paths land records no `sync` outside step (its sync runs under the slot), and the trail would have named
  `sync` for refusals raised after the sync (for example `land-base-overlap`).
- Phase 1's test drives a real Git deadline (the 30 s plumbing deadline, through the fixture's Git shim) rather than a
  fake port: `GitDriver` is concrete, and no test-only deadline switch may be added.
- The duplicate `fgos.land.refusal` declaration is resolved by moving the kind to the land crate, not by editing both
  copies.
- `checkouts` drops the per-worktree `symbolic-ref` cross-check (`worktree-head-uncertain`, no test or caller named
  it): the listing reads the same admin `HEAD`, and the before/after comparison around each CAS still catches a
  switch. The per-worktree config preflight of linked checkouts a door runs nothing in is dropped with it.
- The catch-up's `pending` flag follows tracked dirt only (refresh plus index compare); untracked-only dirt now
  answers `reconciled`, which is what the tree update did.
- `preflight_commit` gets an explicit `within` argument rather than a second method (L10: one door, every caller
  moved); callers that do not know their writes pass `None`.

## Follow-ups (not this plan's work)

- The session-write publisher (`apps/fgos/src/wiring/session_write_publish.rs`) and the execution engine's preflight
  still read the whole checkout (`within: None`); both know their write scope, so each could name it.
- The host-side durable-write cost the trace names (about 230 fsyncs per paths land) and a branch land's
  `reset --hard` candidate build stay as phase 2 listed them.
- Criterion 8 (live proof, supervisor): on the activated release, every land `git-timeout` friction names a step
  other than `prepare` and a Git command, and no new `checkpoint-git-timeout-leaves-pending-chain` record appears.
