---
contract: plan-v1
title: "A land's git-timeout names its land step and Git command, and the main-checkout catch-up costs what the move costs"
status: draft
priority: P1
blockedBy: []
base: a4d1318c5567ca0a62dc206f4a17aa0c28960054
footprint:
  - plans/261218-1529-land-git-timeout-traced-and-named/**
  - packages/land/rust/src/land.rs
  - packages/land/rust/tests/land.rs
  - apps/fgos/src/wiring/land.rs
  - apps/fgos/src/wiring/land/refusal.rs
  - packages/supervision/rust/observe-kinds.json
  - packages/git/rust/src/land.rs
  - packages/git/rust/src/refs.rs
  - packages/git/rust/src/inspect.rs
  - packages/git/rust/src/driver.rs
  - packages/git/rust/tests/land_push_catch_up.rs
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

## Outcome

A land that runs out of Git time says which land step it was in (`sync`, `push` and the rest of the land's own step
trail) and which Git command ran out of time, with that command's prepare, spawn and run times. The step is no longer
the catch-all `prepare`. A trace taken on a loaded machine names the Git command that runs out of time in the
fast-forward of the main checkout (the `sync` step's catch-up) and in the refusals that were labelled `prepare`. That
command's cost then follows the size of the move (the paths it changes), not the size of the checkout, the number of
untracked entries or the number of linked worktrees.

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
| Prior art: `17e4e8ad28` already made the ignored-file collision check follow the move; `9d453978a7` made `land_gate` scan the main checkout once. Both are kept; this plan extends the same rule to the remaining whole-checkout reads. | `git log -- packages/git/rust/src/land.rs` |

## Acceptance criteria

1. [core] A land refused by a Git deadline answers the Git command that ran out of time and its prepare, spawn and run
   times in its detail. Proof: the land crate's test of a timed-out Git call
   (`cargo test -p fgos-land`, test in `packages/land/rust/tests/land.rs`).
2. [core] A refused land records the land step where it arose: a refusal inside the `sync` step's fast-forward is
   recorded at `sync` (friction detail and the `fgos.land.refusal.step` attribute), never `prepare`; `prepare` remains
   only for a refusal before the first step. The observe-kinds value list holds every step name the land records.
   Proof: the extended test in `apps/fgos/src/wiring/land/refusal.rs` (`cargo test -p fgos refusal`).
3. [core] A trace report in `plans/261218-1529-land-git-timeout-traced-and-named/reports/` names, for a paths land
   that catches up a behind main checkout and for a branch land, every Git argv with its wall time at a recorded
   load average of at least 15, which argv grows with linked worktrees, untracked entries or tracked files, and which
   one passed its deadline (or, if none did at that load, which ones come closest).
4. [core] The Git command(s) the trace names no longer cost in proportion to the checkout: the catch-up's number of
   Git spawns does not grow with the number of linked worktrees, and its dirty check reads only the paths the move
   writes (plus the declared footprint). Proof: the owning test in `packages/git/rust/tests/land_push_catch_up.rs`
   (`cargo test -p fgos-git --test land_push_catch_up`), extended, not a new file.
5. [core] `docs/platform/git/spec.md` (the catch-up row) and `docs/platform/land/spec.md` (the refusal record) state
   the new facts; `changelog.d/261218-1529-land-git-timeout-traced-and-named.md` records the user-visible change.
6. [core] The closing gate shows no new red against the branch point (`fgos release check --worktree <plan-branch
   worktree>`).
7. [core][live-proof: supervisor] On the activated release, during the first week, every land git-timeout friction
   names a land step other than `prepare` and a Git command (`fgos friction list`, class `git-timeout`, producer
   `land`).

## Non-goals

- Raising any Git deadline. A longer deadline hides the cost; the plan removes it.
- The `fetch` cost (network) and the merge-slot wait, unless the trace names them. They are separate rows if it does.
- The `git-timeout` of `fgos worktree create`, `fgos run` and `fgos supervisor widen` (other friction records); the
  trace report lists them as follow-up rows only if the same command is the cause.
- Changing the catch-up's semantics: the same refusals (`main-checkout-dirty-overlap`, `foreign-target-checkout`,
  `main-head-changed`, ...) under the same conditions.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| A land refusal carries the land step it arose in and the Git command that ran out of time | land | survivor: `LandRefusal` and `refusal::record`; retired: the code-to-step guess `step_of` in apps/fgos/src/wiring/land/refusal.rs (kept only as the fallback before the first step) |
| The catch-up's worktree and dirty checks read only what the move touches | git | survivor: `catch_up_once`, `land_gate`, `checkouts`; retired: the repeated whole-checkout reads the trace names (no new door) |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Refusal names step and command](phase-01-refusal-names-step-and-command.md) | - | packages/land/rust/src/land.rs, packages/land/rust/tests/land.rs, apps/fgos/src/wiring/land.rs, apps/fgos/src/wiring/land/refusal.rs, packages/supervision/rust/observe-kinds.json | 1 | draft |
| 2 | [Trace on a loaded machine](phase-02-trace-on-a-loaded-machine.md) | - | plans/261218-1529-land-git-timeout-traced-and-named/reports/trace-land-git-timeout.md | 1 | draft |
| 3 | [Catch-up cost follows the move, and integration](phase-03-catch-up-cost-and-integration.md) | 1, 2 | packages/git/rust/src/land.rs, packages/git/rust/src/refs.rs, packages/git/rust/src/inspect.rs, packages/git/rust/src/driver.rs, packages/git/rust/tests/land_push_catch_up.rs, docs/platform/git/spec.md, docs/platform/land/spec.md, changelog.d/261218-1529-land-git-timeout-traced-and-named.md | 2 | draft |

Phases 1 and 2 share no file: phase 1 writes the land crate and its host wiring, phase 2 writes one report. Phase 3
needs the trace to know which reads to change, and it is the integration phase: it runs on the plan branch with
phase 1 merged and re-runs the closing gate on the combined tree. Generated files (`docs/decisions/index.md`,
`packages/git/contracts/mutation-census.v1.json`) are rebuilt by `verify.regenerate` at land if they move, never by
hand.

Overlap with other plans (advice from `fgos resource-check --portfolio`, met at land): plan
`261218-1525-land-gate-failure-causes` declares `apps/fgos/src/**` and `packages/*/rust/**` because it changes how
every crate's tests install executables; it may touch the same test files (`packages/git/rust/tests/`,
`packages/land/rust/tests/`), not the land refusal or the catch-up logic. A shared test file is a text merge at land,
not an order, so no `blockedBy` is set.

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
Two parallel phases by kind (naming the refusal in the land crate; measuring with a trace), then one serial phase
that changes the Git reads the trace names and integrates; the naming fix ships whatever the trace finds.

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
- **Rollback:** the plan lands as one merge of the plan branch; revert that merge commit. No state outside the tree is
  touched (the observe-kinds list only widens; records written with the new step names stay readable).
