---
contract: plan-v1
title: "A land's git-timeout names its land step and Git command, and the main-checkout catch-up costs what the move costs"
status: draft
priority: P1
blockedBy: []
base: f6e4ea18314350459bfdd3961609d34698c3dbc6
footprint:
  - plans/261218-1529-land-git-timeout-traced-and-named/**
  - packages/land/rust/src/land.rs
  - packages/land/rust/tests/land.rs
  - apps/fgos/src/wiring/land.rs
  - apps/fgos/src/wiring/land/refusal.rs
  - packages/supervision/rust/observe-kinds.json
  - packages/land/rust/observe-kinds.json
  - apps/fgos/src/wiring/supervision.rs
  - packages/git/rust/src/land.rs
  - packages/git/rust/src/refs.rs
  - packages/git/rust/src/inspect.rs
  - packages/git/rust/src/driver.rs
  - packages/git/rust/tests/land_push_catch_up.rs
  - packages/git/rust/src/scoped_commit.rs
  - packages/git/rust/tests/support/land.rs
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/src/wiring/session_write_publish.rs
  - apps/fgos/tests/git_recover_confirm_dead.rs
  - apps/fgos/tests/windows_git_custody.rs
  - packages/execution/engine/src/unit_run/git_port.rs
  - packages/execution/node-addon/src/git/scoped_commit.rs
  - packages/git/rust/tests/incidents.rs
  - packages/git/rust/tests/land.rs
  - packages/git/rust/tests/recovery_matrix.rs
  - packages/git/rust/tests/scoped_commit_sync.rs
  - docs/platform/git/spec.md
  - docs/platform/land/spec.md
  - changelog.d/261218-1529-land-git-timeout-traced-and-named.md
source:
  - p-6zzm6c3fxc
created: 2026-12-18
---

# A land's git-timeout names its land step and Git command, and the catch-up costs what the move costs

Mode: standard (two existing doors changed, no new verb, flag, record kind or component; one measurement phase that
decides where the cost fix goes).

Scope covers `fgos backlog checkpoint` as well as `fgos land`: the checkpoint lands its rendered files through the
same land door (`land_paths_held`), so it meets the same Git deadlines in the same catch-up, and on 2026-12-18 it hit
`git-timeout` (`borrow-deadline: terminated`) twice under load and left a pending chain that only `fgos git recover`
cleared (friction class `checkpoint-git-timeout-leaves-pending-chain`). Refreshed on `f6e4ea1831`: no footprint file
changed since `a4d1318c55`; the checkpoint facts, criterion 5 and phase 4 were added.

## Outcome

A land that runs out of Git time says which land step it was in (`sync`, `push` and the rest of the land's own step
trail) and which Git command ran out of time, with that command's prepare, spawn and run times. The step is no longer
the catch-all `prepare`. A trace taken on a loaded machine names the Git command that runs out of time in the
fast-forward of the main checkout (the `sync` step's catch-up) and in the refusals that were labelled `prepare`. That
command's cost then follows the size of the move (the paths it changes), not the size of the checkout, the number of
untracked entries or the number of linked worktrees.

The same holds for `fgos backlog checkpoint`, which lands through the same door: its refusal names the Git command
and its times, and when a checkpoint or a land of a session dies with a pending chain (killed, or ended by a Git
deadline in a step whose effect is unknown), the next checkpoint or land of the same writer settles that chain itself
once the process that wrote it is gone, instead of refusing `resource-recovery-required` until someone runs
`fgos git recover`.

## Facts this plan rests on

Read at `a4d1318c55` (main) on 2026-12-18, load average 22 to 29.

| Fact | Evidence |
|---|---|
| The recorded land step is guessed from the refusal code: every code except a few fast-forward and push codes is `prepare`. A `git-timeout` therefore always reads `prepare`, wherever it happened. | `apps/fgos/src/wiring/land/refusal.rs:41-51` (`step_of`); 9 friction records "land refused at step prepare with git-timeout after 160021..2207023 ms" (2026-12-13..18, `fgos friction list`) |
| The Git driver already records which command timed out and where its time went (`detail.command`, `detail.steps` with prepare, spawn and run ms), but the land drops it: `from_git` keeps only `cause`, `diagnostic` and stderr. | `packages/git/rust/src/driver.rs:299-325` (`StepTimes::stamp`); `packages/land/rust/src/land.rs:180-200` (`at`, `from_git`) |
| The land already knows its step: `at("fetch")`, `at("fast-forward main")`, `at("push")` prefix the detail, and `outside_step` records the step trail (`sync`, ...) that the refusal prints as "steps reached". | `packages/land/rust/src/land.rs:615-623`, `:807`, `:851`, `:1469-1471`; `apps/fgos/src/wiring/land.rs:337-343` |
| The observed step values are a closed list `prepare, fast-forward, push`. | `packages/supervision/rust/observe-kinds.json:15` |
| The catch-up (`catch_up_once`) lists every registered worktree three times (`land_target_checkout`, `before`, after the CAS); each listing resolves each worktree and spawns `symbolic-ref` per worktree with a 30 s deadline. The main checkout here has 28 worktrees. | `packages/git/rust/src/land.rs:1762-2030`; `packages/git/rust/src/refs.rs:722-790` (`checkouts`); `git worktree list` |
| The catch-up's dirty check runs a full `git status --untracked-files=all` of the main checkout, re-run once per 4096-entry page, plus `update-index --refresh` over every tracked file. Warm, status takes 0.86 s at load 22 (34 entries, 15,247 tracked files); cold under load it measured 10-15 s at load 50 and more above. | `packages/git/rust/src/land.rs:361-369`, `:443-490` (`scan_main_checkout_dirty`); `packages/git/rust/src/inspect.rs:348-405`; `packages/git/rust/src/driver.rs:16-29` |
| Which of these commands ran out of time has not been measured. The method that found the worktree-create cause (8483a13386) was `strace -f -tt -e trace=execve` on the verb, then timing the killed argv by hand. | backlog row p-6zzm6c3fxc Notes |
| `fgos backlog checkpoint` lands through the land door: `land_and_settle` builds a paths `LandCommand` and calls `fgos_land::land::land_paths_held`, and maps a refusal with `from_land` (`detail_with_note`). So it runs the same catch-up and deadlines, and a richer land refusal detail reaches its answer with no change of its own. It records no friction itself: only the land wiring calls `refusal::record`. | `apps/fgos/src/wiring/backlog_checkpoint.rs:276-278`, `:878-910`; `apps/fgos/src/wiring/land.rs:616` |
| `borrow-deadline: terminated` is the holder-lock deadline of a borrowed Git run. Every Git call of the land and its catch-up (`land_call`) is borrowed under the caller's lock with the 120 s tree-walk deadline, and its `git-timeout` is already stamped with the command and its run time. | `packages/git/rust/src/land.rs:343-357`; `packages/git/rust/src/driver.rs:841-880`, `:1595-1606`; `packages/holder-lock/contracts/holder-lock.port.v1.json:85` |
| A same-writer retry cannot pass its own interrupted chain. The catch-up settles a pending Land chain on its ref only when `chain_writer != writer` and the writer is proven dead; a chain of the caller's own writer is refused even when the process that wrote it is gone. `fgos git recover` settles the caller's own chain directly, with no proof at all. So after a checkpoint died on a Git deadline, every later checkpoint of the same session refused `resource-recovery-required` until `fgos git recover` ran (2026-12-18, twice). | `packages/git/rust/src/land.rs:1736-1745`; `packages/git/rust/src/incidents.rs:948-973` (`settle_pending_chain`: own chain settled direct); friction class `checkpoint-git-timeout-leaves-pending-chain` (2026-12-18) |
| Prior art: `17e4e8ad28` already made the ignored-file collision check follow the move; `9d453978a7` made `land_gate` scan the main checkout once. Both are kept; this plan extends the same rule to the remaining whole-checkout reads. | `git log -- packages/git/rust/src/land.rs` |

## Acceptance criteria

1. [core] A land refused by a Git deadline answers the Git command that ran out of time and its prepare, spawn and run
   times in its detail. Proof: the land crate's test of a timed-out Git call
   (`cargo test -p fgos-land`, test in `packages/land/rust/tests/land.rs`). `fgos backlog checkpoint` forwards the
   same detail (`from_land`), so this one proof covers it; no checkpoint test is added.
2. [core] A refused land records the land step where it arose: a refusal inside the `sync` step's fast-forward is
   recorded at `sync` (friction detail and the `fgos.land.refusal.step` attribute), never `prepare`; `prepare` remains
   only for a refusal before the first step. The observe-kinds value list holds every step name the land records.
   Proof: the extended test in `apps/fgos/src/wiring/land/refusal.rs` (`cargo test -p fgos refusal`).
3. [core] A trace report in `plans/261218-1529-land-git-timeout-traced-and-named/reports/` names, for a paths land
   that catches up a behind main checkout (the path `fgos backlog checkpoint` takes) and for a branch land, every Git argv with its wall time at a recorded
   load average of at least 15, which argv grows with linked worktrees, untracked entries or tracked files, and which
   one passed its deadline (or, if none did at that load, which ones come closest).
4. [core] The Git command(s) the trace names no longer cost in proportion to the checkout: the catch-up's number of
   Git spawns does not grow with the number of linked worktrees, and its dirty check reads only the paths the move
   writes (plus the declared footprint). Proof: the owning test in `packages/git/rust/tests/land_push_catch_up.rs`
   (`cargo test -p fgos-git --test land_push_catch_up`), extended, not a new file.
5. [core] A land or checkpoint that meets a pending Land chain of its own writer on its target ref, whose recorded
   process is judged dead, settles it through `settle_pending_chain` and goes on, with no `fgos git recover`; a chain
   of its own writer whose recorded process is alive or cannot be judged still refuses as today. Proof: the owning
   test `catch_up_settles_a_pending_land_of_a_writer_proven_dead_and_lands` in
   `packages/git/rust/tests/land_push_catch_up.rs`, extended with both cases (`cargo test -p fgos-git --test
   land_push_catch_up`).
6. [core] `docs/platform/git/spec.md` (the catch-up row and the dead-writer rule) and `docs/platform/land/spec.md` (the refusal record) state
   the new facts; `changelog.d/261218-1529-land-git-timeout-traced-and-named.md` records the user-visible change (land
   and checkpoint).
7. [core] The closing gate shows no new red against the branch point (`fgos release check --worktree <plan-branch
   worktree>`).
8. [core][live-proof: supervisor] On the activated release, during the first week, every land git-timeout friction
   names a land step other than `prepare` and a Git command (`fgos friction list`, class `git-timeout`, producer
   `land`), and no new `checkpoint-git-timeout-leaves-pending-chain` record appears.

## Non-goals

- Raising any Git deadline. A longer deadline hides the cost; the plan removes it.
- The `fetch` cost (network) and the merge-slot wait, unless the trace names them. They are separate rows if it does.
- The `git-timeout` of `fgos worktree create`, `fgos run` and `fgos supervisor widen` (other friction records); the
  trace report lists them as follow-up rows only if the same command is the cause.
- Changing the catch-up's semantics: the same refusals (`main-checkout-dirty-overlap`, `foreign-target-checkout`,
  `main-head-changed`, ...) under the same conditions. The one change is criterion 5: the caller's own pending Land
  chain is settled on the same proof (recorded process judged dead) that already settles another writer's.
- Own-writer chains of other kinds (ref update, scoped commit, sync) at ref admission (`refs.rs`, the due list skips
  the caller's writer). No record shows them stuck; the trace report names them as a follow-up row if it does.
- A checkpoint friction record of its own. The checkpoint answers the land's refusal detail; recording it is a
  separate change if the live proof shows it is needed.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| A land refusal carries the land step it arose in and the Git command that ran out of time | land | survivor: `LandRefusal` and `refusal::record`; retired: the code-to-step guess `step_of` in apps/fgos/src/wiring/land/refusal.rs (kept only as the fallback before the first step) |
| A land's catch-up settles its own writer's pending Land chain once the recorded process is judged dead | git | survivor: `settle_pending_chain` and `writer_proven_dead` in packages/git/rust/src/incidents.rs; retired: the own-writer exclusion (`chain_writer == writer`) in the catch-up of packages/git/rust/src/land.rs |
| The catch-up's worktree and dirty checks read only what the move touches | git | survivor: `catch_up_once`, `land_gate`, `checkouts` (its per-checkout resolution moves into `registered_checkout`, called only by the one ref door that runs Git in a linked checkout), `dirty_paths` and `preflight_commit` (scoped to the write entries); retired: the repeated whole-checkout reads the trace names, the per-worktree `symbolic-ref` and the paged whole-status re-reads of the overlap scan (no new door) |

Footprint widened during the run (2026-12-18): `packages/land/rust/observe-kinds.json` and
`packages/supervision/rust/observe-kinds.json` declared `fgos.land.refusal.step` twice and every record fails when
the two differ, so phase 1 moves the `fgos.land.refusal` kind and its attributes to the land crate's declaration (the
hand-over `c614f30b4b` left pending); `apps/fgos/src/wiring/supervision.rs` is the second caller of `run_land`, whose
out-parameter now carries the land's refusal. Phase 3 adds `packages/git/rust/src/scoped_commit.rs` (its
`dirty_paths` is the slowest whole-checkout read the trace names) and `packages/git/rust/tests/support/land.rs` (the
dead-process helper phase 4 copied into `land_push_catch_up.rs` folds into it). The copies of the same helper in `incidents.rs` and `land.rs` fold with it. `preflight_commit` gains the write entries it may read under (`within`), so every caller moves in the same change (L10): the land and `fgos backlog checkpoint` name theirs; the session-write publisher, the execution engine, the node addon and the tests pass `None` (the whole-checkout read, unchanged).

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Refusal names step and command](phase-01-refusal-names-step-and-command.md) | - | packages/land/rust/src/land.rs, packages/land/rust/tests/land.rs, apps/fgos/src/wiring/land.rs, apps/fgos/src/wiring/land/refusal.rs, packages/supervision/rust/observe-kinds.json, packages/land/rust/observe-kinds.json, apps/fgos/src/wiring/supervision.rs | 1 | draft |
| 2 | [Trace on a loaded machine](phase-02-trace-on-a-loaded-machine.md) | - | plans/261218-1529-land-git-timeout-traced-and-named/reports/trace-land-git-timeout.md | 1 | draft |
| 4 | [A retry settles its own dead run's chain](phase-04-retry-settles-own-dead-chain.md) | - | packages/git/rust/src/land.rs, packages/git/rust/tests/land_push_catch_up.rs, docs/platform/git/spec.md | 1 | draft |
| 3 | [Catch-up cost follows the move, and integration](phase-03-catch-up-cost-and-integration.md) | 1, 2, 4 | packages/git/rust/src/land.rs, packages/git/rust/src/refs.rs, packages/git/rust/src/scoped_commit.rs, packages/git/rust/tests/support/land.rs, apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/tests/git_recover_confirm_dead.rs, apps/fgos/tests/windows_git_custody.rs, packages/execution/engine/src/unit_run/git_port.rs, packages/execution/node-addon/src/git/scoped_commit.rs, packages/git/rust/tests/incidents.rs, packages/git/rust/tests/land.rs, packages/git/rust/tests/recovery_matrix.rs, packages/git/rust/tests/scoped_commit_sync.rs, packages/git/rust/src/inspect.rs, packages/git/rust/src/driver.rs, packages/git/rust/tests/land_push_catch_up.rs, docs/platform/git/spec.md, docs/platform/land/spec.md, changelog.d/261218-1529-land-git-timeout-traced-and-named.md | 2 | draft |

Phases 1, 2 and 4 share no file: phase 1 writes the land crate and its host wiring, phase 2 writes one report, phase 4
writes the Git crate's catch-up settle condition, its owning test and the Git spec's dead-writer rule. Phase 3
needs the trace to know which reads to change, writes the same Git files as phase 4 after it, and it is the
integration phase: it runs on the plan branch with phases 1 and 4 merged and re-runs the closing gate on the combined
tree. Generated files (`docs/decisions/index.md`,
`packages/git/contracts/mutation-census.v1.json`) are rebuilt by `verify.regenerate` at land if they move, never by
hand.

Overlap with other plans (advice from `fgos resource-check --portfolio`, met at land; refreshed on `f6e4ea1831`):

- `261218-1525-land-gate-failure-causes` declares `apps/fgos/src/**` and `packages/*/rust/**` because it changes how
  every crate's tests install executables. Of this plan's files its write-then-run sites include
  `packages/land/rust/tests/land.rs` (phase 1 here); `packages/git/rust/tests/support/land.rs` is a site but not this
  plan's. A shared test file is a text merge at land, not an order.
- `261218-1217-iron-law-refusal-from-facts` (in flight) removes the Iron Law verdict and flag from the land: it writes
  `packages/land/rust/src/land.rs`, `packages/land/rust/tests/land.rs`, `apps/fgos/src/wiring/land.rs` and
  `docs/platform/land/spec.md`, all in phase 1 or 3 here.
- `261218-1049-merge-consent-plan-footprint` (in flight) writes `apps/fgos/src/wiring/land.rs` and
  `docs/platform/land/spec.md`.
- `261217-2007-macos-git-wal-port` (running) writes `docs/platform/git/spec.md` (phases 3 and 4 here): a doc text merge.

Phase 1 here is small and textual in those files (the refusal's step and detail), so it rebases onto them rather than
waiting: start phases 2 and 4 now, and run phase 1 once both in-flight plans have landed, or rebase it if they land
first. No `blockedBy` is set; the order is advice.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <plan-branch worktree> | lead |
| land the plan branch | fgos land <plan slug>/plan | lead |

### Cleanup
Standing rule. Phase 2's scratch fixture lives under `${TMPDIR:-/tmp}/fgos-work/` (never under the repository) and
phase 2 removes it itself; it is a throwaway clone with its own bare origin, so removing it touches no registered
worktree of this repository.

### Beyond the rule
None.

### Split
Three parallel phases by kind (naming the refusal in the land crate; measuring with a trace; letting a retry settle
its own dead run's chain), then one serial phase that changes the Git reads the trace names and integrates; the naming
fix and the retry fix ship whatever the trace finds.

## Owner questions

None.

## Risks and rollback

- **The trace names a command that is already proportional** (for example `fetch`, or a single plumbing read that
  only CPU starvation slows). Then criterion 4 cannot be met as written: phase 3 stops, the lead records the finding
  and takes it to the run-time ask rule as a core deviation. Criteria 1 and 2 still land.
- **Narrowing the dirty check changes what the catch-up refuses.** The existing catch-up tests (dirty overlap,
  tracked store path, non-fast-forward, busy) stay green unchanged; they are the guard. The `dirty` flag that picks
  `Checkout::Pending` must still be true whenever a tracked file differs from the index after the move.
- **Fewer worktree listings miss a branch change between the CAS and the read-back.** `classify_ref_attempt` compares
  `before` and after; phase 3 keeps one listing on each side of the CAS if the comparison needs it, and removes only
  the redundant one.
- **Settling the caller's own chain too early.** A second process of the same session (two checkpoints at once) has
  the same writer. The settle runs only when the chain's recorded process is judged dead (pid gone, start time
  changed, other boot) and its operation lock is not held; an alive or unknown process keeps the refusal. Phase 4's
  test proves the alive case.
- **Rollback:** the plan lands as one merge of the plan branch; revert that merge commit. No state outside the tree is
  touched (the observe-kinds list only widens; records written with the new step names stay readable).
