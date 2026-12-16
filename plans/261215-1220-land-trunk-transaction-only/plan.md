---
title: "Land becomes a trunk transaction only"
description: "Strip gates, regenerate and every work-item job out of the land door, split land into its own platform component, and guard the trunk with a path-overlap check against the branch's base."
status: draft
priority: P1
effort: 16h
branch: plan/land-trunk-transaction-only
tags: [refactor, infra, critical]
blockedBy: [261124-1026-harden-next-round]
blocks: []
supersedes: [p-d6wynl7pgu]
created: 2026-12-15
---

# Land becomes a trunk transaction only

Source of decisions: `plans/reports/brainstorm-261215-1137-core-domain-responsibility-land.md` (owner, 2026-12-15) plus
the orchestrator's settled list. Plan 2 (coding pack, `fgos coding` namespace, component-authority move) is out of scope.

## Outcome

`fgos land` does one thing: commit an accepted change to the trunk safely, in seconds, whatever the change's size. It
(a) checks the branch merges cleanly onto current main, (b) refuses when commits that entered main since the branch's
base changed a path the branch changed to different bytes (`land-base-overlap`: rebase, re-verify, land again),
(c) under the merge slot pushes, publishes, recovers. It runs no shell command, reads no plan, backlog, discussion or
rendered file, and writes no work-item record. Verification (tests, fmt, regenerate, plan contract) happens before
land in the branch's own worktree, by doctrine. Work-item is a plain client of land: it renders and lands its own files
with `fgos backlog checkpoint`.

Backlog row `p-d6wynl7pgu` (reverse load scoped to the diff) is **superseded**: land no longer runs any reverse load.

## Measured facts (verified 2026-12-15, with corrections to the brief)

- `TARGET_POOL_SLOTS = 2` (`packages/supervision/rust/src/land.rs:986`) is the **gate target pool** (concurrent gate
  runs, one Cargo target each), not the merge slot. The merge slot (`merge-slot` lock, one per target, rank 20) is taken
  in `prepare` (`land.rs:2579`). `take_target_slot` runs in `plan_outside_slot` (`land.rs:2905`) before the candidate
  checkout; it is released after the last gate (`land.rs:3204`). Regenerate (`land.rs:2989`, fn `:3515`) and
  `run_gates` (`land.rs:3017`, fn `:2166`) run under the pool slot, and under the merge slot only on the last attempt
  (`drive` `land.rs:3067`, check `retries >= MAX_RETRIES` at `:3085`). "Two heavy lands block everyone" is true through
  the pool; "2 lượt merge" is wrong in name, right in effect.
- `RETRY_BUDGET` is 15 min (`land.rs:36`).
- `land --paths` runs gates whose `when` matches (`paths_commit`, `land.rs:5022-5060`).
- `land.regenerate` has readers outside land: release check (`packages/run-supervisor/rust/src/head_request.rs:2511,2552`
  on the harden end state), `packages/session-host/rust/src/release.rs:880`, confinement `regenerateChain`
  (`packages/execution/engine/src/confinement/policy/regenerate.rs`), fast-lane rule
  (`scripts/plan-contract-check.mjs:695-737`, `apps/fgos/src/wiring/supervision.rs:5288` on the harden end state). It
  moves, it is not deleted. On the harden end state its `run` no longer calls `export-command-selectors.mjs` and its
  `files` no longer list the command manifest and route table (both are hand-edited data, harden `2a167d7ad7`).
- `docs/platform/work-state/spec.md:53` says a read that meets an unrendered sha imports; the code only **reports**
  (`apps/fgos/src/wiring/backlog_host.rs:303-345`: "Nothing is imported here: only a land loads a file's edits").
- The head land frame is Rust on the harden end state: `packages/run-supervisor/rust/src/head_relay.rs` fn `land`
  (`:267-363`), its ports filled by `apps/fgos/src/wiring/head_relay.rs`, its argument rules walked over
  `packages/run-supervisor/contracts/head-request-refusals.v1.json` by `packages/run-supervisor/rust/tests/head_relay.rs`
  (harden `e85454da6c`; `src/session-host/head-request.mjs` and its test are deleted there). It forwards `--test` and,
  for a lead's paths land, `--footprint` so that land runs the plan-file guards. Land runs the host and marker guards on
  every paths land and the marker guard on every branch candidate (`land.rs:3010,5114-5121`); footprint only when
  `--footprint` is passed.

## Rebased on harden-next-round (2026-12-15)

**Precondition.** Start only after plan `261124-1026-harden-next-round` has landed on main. At start, the lead re-runs
the collision check against main (not against the branches below) and updates the phase files before the first unit:

```
B=<this plan's branch point on main>
git diff --name-status b7c0fa4f77 "$B" > .fgos/runtime/tmp/harden-landed.txt
grep -ohE '[A-Za-z0-9_./-]+/[A-Za-z0-9_./-]+\.(rs|mjs|json|yaml|md|toml)' plans/261215-1220-land-trunk-transaction-only/*.md | sort -u | grep -Ff - .fgos/runtime/tmp/harden-landed.txt
```

Read (end state = union of both branches, base `b7c0fa4f77` = main `chore: prepare v0.2.0-rc.29`):
`plan/harden-next-round-side` at `09063f91f8` (49 commits) and `plan/harden-next-round` at `f46d942c4a` (`9322342ad6`
plus `workflow propose is native`). The harden plan's parked phases 3f-3k and 5d-5r were read from their phase files
(no code yet). Main itself moved 9 commits past `b7c0fa4f77` (`17e4e8ad28` git land collision check, `ff50fcb719` and
`4745976c30` `regenerateChain`); none of them touches a line this plan cites except the `regenerateChain` default.

| Collision (harden end state) | What changed in this plan |
|---|---|
| `src/session-host/head-request.mjs` and `test/session-host/head-request.test.mjs` deleted (`e85454da6c`); the land frame is `packages/run-supervisor/rust/src/head_relay.rs::land`, ports in `apps/fgos/src/wiring/head_relay.rs`, vectors `head-request-refusals.v1.json`. (`head_request.rs` +343 is the native request route, not the land frame.) | The frame edit leaves phase 3. Phase 4 edits the Rust frame, its vectors and its contract; phase 7 fills the new port; the guard rules move from land into `fgos_supervision::plan_guard` in phase 1 (pure functions, already Rust, so no Node `planFileChangeRefusal`, no `plan-contract-check --base`). AC10, work-item row 4 and Q2 retargeted. |
| `command-manifest.json`/`command-routes.json` are hand-edited data; `export-command-selectors.mjs`, its `--check` and its regenerate step are deleted; `command-registry.mjs` is a loader (`2a167d7ad7`) | Phase 4 edits the two JSON files by hand (land `test` → `retired_flags`, backlog `checkpoint`), drops `command-registry.mjs` and the regenerate step; the invariants are tests in `apps/fgos/src/routing.rs`. Phase 3's new `release.checks` entry `export-command-selectors --check` is dropped (only `cargo fmt --all --check` is added). Phase 1/3 test-owner text and phase 8 drop the script. |
| `.fgos/config.yaml`: `land.gates` loses the selectors gate and the mailbox test; `land.regenerate.run`/`files` lose the selectors and the two manifests | Step-B patch is cut from the post-harden file (phase 3). |
| `src/setup/instruction-projections.mjs` → `scripts/lib/instruction-projections.mjs` (`39e0dc3db9`) | Phase 3 path. |
| `scripts/plan-contract-check.mjs` +80 lines (plan sections inlined, `d0c1a19512`); `LAND_CONFIG` at `:695-737` | Phase 3 cite; only the key rename stays there. |
| Doctrine rewritten onto `fgos land <branch> --test` by harden 5a: `core/skills/fgos-routing/SKILL.md:95`, `domains/coding/skills/fgos-coding-implement/SKILL.md:124`, `.../references/return-mechanics.md:10,15`, `domains/coding/task-specs/approve-merge.md:10` | Added to phase 5's doctrine list and sweep. |
| `test/setup/registrations.test.mjs` no longer pins `land-gates-configured` (gutted) | Dropped from phase 7. |
| Line shifts: `apps/fgos/src/wiring/supervision.rs` (land code shifted +124 to +147 lines), `routing.rs` (land frame flags `:941`, `:1001`), `components.yaml` (`supervision` `:671-722`, `work-item` `:558`, `coding-domain` `:1567`), `head_request.rs` (`:1188`, `:2511`, `:2552`, `:4096-4102`) | Cites updated in phases 4, 5, 7. |
| Mechanical only (rebase, no plan change): `main.rs`, `mod.rs`, `cli_projector.rs`, root and `apps/fgos` `Cargo.toml`, `wake.rs`, `git/rust/src/lib.rs`, `wal.rs` (`:594-660` unchanged), lock registry (`land-target` still at `:119`), doctor registry (row `:527`), `footprint-write-scope-overlap-rule.yaml`, `scripts/git-one-door-scan.mjs`, `docs/platform/*` specs, secretary/supervisor skills, `test/cli/*`, `test/rust-host/command-routes.test.mjs`, `test/live/head-grant-probe.live.mjs` | none |
| Confirmed untouched by harden: `packages/supervision/rust/src/land.rs` and `tests/land.rs`, `packages/git/rust/src/land.rs` (main changed it, `17e4e8ad28`), `session_write_publish.rs`, `backlog_host.rs`, `portfolio.rs` (both), `backlog_door.rs`, `backlog-door.v1.json`, config crate (but `golden_standard.rs`), confinement `regenerate.rs`, `head-permissions.v1.json` (`protectedConfigPaths` still `land`, `release`). No new caller of the land API; `LandRequest`, `RefusedItem`, the backlog index and the portfolio keep their homes and names. | none |
| **Still to come in harden (parked phases, footprints only):** 5f edits `packages/supervision/rust/src/land.rs`+tests (consent through the human gate on land); 5m edits the lock registry, `components.yaml`, scripts; 5i/5n/5p edit doctor rows and `doctor/supervision.rs`; 5o makes `scripts/*.mjs` read through the host (`src/config/facade.mjs` goes); 5p deletes all of `src/` and `bin/` (incl. `command-registry.mjs`, `src/setup/registrations.mjs`) and prunes `test/`; 5q moves `apps/fgos`, `packages/run-supervisor`, `Cargo.toml` for a Node-free release | Q8 (consent). Every file this plan names under `src/`, `bin/` or `test/` is conditional: if gone at start, drop it from the phase (no replacement); `plan-contract-check.mjs` reads `verify.regenerate.files` through whatever config door 5o left. The precondition re-check catches the rest. |

**Cross-plan.** Plan 2 (`261215-1236`) phase 5 (wave 1, may run beside this plan) owns `packages/supervision/rust/src/fast_lane.rs`
and its tests (`check`, `:59-110`); this plan's phase 5 edits the generator text in the same files (`:164-224`). Different
functions: whoever lands second rebases. Plan 3 phase 5 extends this plan's `verify` section and the renamed
trusted-root test (`verify_regenerate_comes_whole_from_the_trusted_root_so_a_worktree_without_it_still_reads`).

## Interface contract (frozen; every phase codes against it)

| Name | Shape after the change | Owner phase |
|---|---|---|
| crate `fgos-land` at `packages/land/rust` | `land(&LandCommand, &LandPorts) -> Result<LandOutcome, LandRefusal>`, `land_with(.., LandHooks) -> LandRun`, `with_target_slot(&LandPorts, target, wait_ms, FnOnce(&HeldSlot) -> R)`, `land_paths_held(&LandCommand, &LandPorts, &HeldSlot)`, `sync_held`, `catch_up`, `delete_merged_branch`, `clean_landed_worktree`, `TailStep` | 1 |
| `LandCommand` | `{ branch, paths, footprint, derived, target, message, squash }` (removed `tests`, `pending_widens`; `derived`: globs of generated files, filled by the host from `verify.regenerate.files`) | 1 |
| `LandPorts` | `{ git, repo, remote, writer, operation_id, writer_is_dead, wait_ms, slot_wait_ms, worktree_removal, load_1m, capacity }` (removed `runner`, `log_dir`, `backlog_index`) | 1 |
| `LandRefusal` | `{ code, detail, cleanup_note, retryable }` (removed `gate_log`, `items`, `row_invalid`) | 1 |
| `LandProgress` | `dyn Fn(&str /*phase*/, u32 /*attempt*/)` (gate slot removed) | 1 |
| `LandOutcome` | removed `gates_run`, `gates_reused`, `gate_reports`, `gate_ms`, `widens_settled`, `widens_dropped`, `files_settled`, `checkpoint_rendered`, `checkpoint_deferred`, `checkpoint_warning` | 1 |
| deleted from land | `LandConfig`, `Gate`, `Regenerate`, `CommandRunner`, `ShellRunner`, `BacklogPort`, `CheckpointPort`; checkpoint types (`RenderedBlob`, `CheckpointFile`, `Checkpoint`, `CheckpointCaller`, `CheckpointRefusal`, `Settlement`) and `DoorWrites` move to `apps/fgos/src/wiring/backlog_checkpoint.rs`; `RefusedItem`, `IndexError`, `BacklogRef` move to `fgos_supervision::portfolio` | 1 / 6 |
| new refusal | `land-base-overlap` (detail: paths, up to 20 main commits that touched them, "rebase onto `<target>`, re-verify, land again") | 1 |
| retired refusals (land) | `land-gate-missing`, `land-regenerate-failed`, `land-test-unknown`, `land-test-unrunnable`, `land-target-busy`, `land-target-unavailable`, every `land-backlog-*`/`land-checkpoint-*`. `footprint-change-refused`, `host-change-refused`, `plan-contract-marker-removed` move to the head land frame; `land-question-ref-missing`, `pending-widen-unreadable` become `backlog checkpoint` per-file findings | 1 / 3 / 6 |
| `fgos land` flags | `[<branch>|--branch] [--paths] [--message] [--footprint] [--target] [--squash] [--catch-up]`; `--test` deleted | 4 / 7 |
| head land frame (`fgos_run_supervisor::head_relay::land`) | args `branch`/`paths`/`message`; `tests` is `bad-args`; no `--test`, no `--footprint` on paths lands (branch lands keep it); before any ticket it calls the new port `RelayPorts::plan_file_change(&PlanFileLand) -> Result<(), Refusal>` with `PlanFileLand::Paths { paths, footprint: bool /* lead */ }` or `PlanFileLand::Branch { branch }` | 4 (frame, vectors, contract) / 7 (port impl in `apps/fgos/src/wiring/head_relay.rs`) |
| plan-file guard (`fgos_supervision::plan_guard`) | `plan_file_change(file, trunk: Option<&[u8]>, new: Option<&[u8]>, rules: PlanRules { footprint, host, marker }) -> Result<(), PlanFileRefusal { code, detail }>`; codes `footprint-change-refused`, `host-change-refused`, `plan-contract-marker-removed`; also `pub` `is_plan_file`, `frontmatter_entries`, `string_key_in` for the checkpoint (phase 6). Paths: footprint (lead only), host, marker; branch: marker only, on plan files the branch changed since its merge base (today's parity, R30) | 1 |
| verb `fgos backlog checkpoint [--json]` | under the merge slot then `work-item-record`: reverse load (per file), render, land paths (held slot), settle; answer `{landed, mainSha?, paths, closed, widens, skipped, warnings}`; granted to secretary and supervisor | 4 (registry, grants) / 6 (code) |
| config | `verify.regenerate` (`run`, `files`, `when`) replaces `land.regenerate`; `land.gates` retired; section `land` retired in the config door (`migration.v1.json`); `protectedConfigPaths`: `land` → `verify` (owning proof `every_command_sensitive_config_key_is_a_protected_config_path`, `packages/session-host/rust/tests/permissions.rs:549`) | 3 / 4 |
| verb data | `command-manifest.json` and `command-routes.json` are hand-edited data (harden `2a167d7ad7`; `src/cli/command-registry.mjs` is a loader, `export-command-selectors.mjs` is gone): land drops parameter `test` and lists it under `retired_flags` (the host refuses it with a hint); backlog gains sub-verb `checkpoint` | 4 |
| git crate | `gate_candidate`, `GateCandidate`, `free_dead_gate_candidates` deleted; `LandRequest.files` kept, land passes it empty (WAL compatibility) | 2 |
| lock | `land-target` entry deleted | 2 |

## Work-item side (each job land does today for work-item)

Work-item stays its own component (`work-item`, T8, launcher ring), owned neither by `land` nor by `supervision`; it
becomes a plain client of land.

| # | Job today (where) | After the change | Triggered by | Deleted from land | Tests |
|---|---|---|---|---|---|
| 1 | Reverse load of hand edits in rendered files (`checkpoint_load*`, `apps/fgos/src/wiring/session_write_publish.rs`, called from land's checkpoint) | Inside work-item's own `fgos backlog checkpoint` (import before render, so a render never overwrites a hand edit), per file: an invalid edit skips that file and is reported; plus the existing `fgos backlog import <path>`. A read still only reports `unrenderedSha` (Q1). The land-time trigger is deleted. | the checkpoint verb | `BacklogPort.checkpoint`, `write_checkpoint`, `candidate_door_files`, `DoorWrites`, `judge_unwritten_index` | checkpoint tests in `apps/fgos/tests/session_write_publish.rs` → `apps/fgos/tests/backlog_checkpoint.rs` (phase 6); new `one_invalid_hand_edit_on_main_skips_that_file_and_the_checkpoint_lands_the_rest` |
| 2 | Index and frontmatter render (`write_index`, `checkpoint_index`, pending row files) | `fgos backlog checkpoint` renders frontmatter, `plans/backlog.md`, archive moves and pending row files, lands them through `fgos_land::land_paths_held` and settles, all under the merge slot (as today) | secretary after a batch of `backlog add/set`; supervisor once per wake that saw a fact written (Q6) | `write_index`, `INDEX_FEEDERS`, `may_feed_index`, `concrete_paths*`, `BACKLOG_*` | index tests in `packages/supervision/rust/tests/land.rs` re-expressed against the verb (names in phase 6); branch-land variants retire (a branch land never writes the index) |
| 3 | Closing items cited by a plan turning done (`close_cited_items_in`, `CheckpointPort.close_items`) | Inside the checkpoint: when the render turns a plan `done` (store fact from `fgos backlog set plan:<dir> --status done`), it closes the items the plan cites in the same commit. Chosen over a `landed`-event reactor: the logic exists and runs where the render runs; a reactor would be a new subscription (RUL104). | lead `backlog set ... done`, then the next checkpoint | `close_cited_items*`, `with_status_done`, `BacklogRef` (moved) | close-item tests → `backlog_checkpoint.rs` |
| 4 | Plan-file guards on `plan.md` (footprint unchanged, host unchanged while running, `contract: plan-v1` kept); pending widens written into `plan.md` | Guards: the three land guards move whole into `fgos_supervision::plan_guard` (pure over bytes, phase 1), enforced by the Rust head land frame through the port `plan_file_change` before any ticket, on every head's paths land (footprint for a lead, host and marker for all) and the marker on a head's branch land (code, so a confined lead cannot bypass it). Widens: written into `plan.md` by the checkpoint (moved `write_pending_widens`). | head land frame | `require_footprint_unchanged`, `require_host_unchanged`, `require_plan_marker_kept`, `modified_plan_files`, `write_pending_widens`, `candidate_widen_files`, `WidenLedger` | guard tests → `packages/supervision/rust/tests/plan_guard.rs` (phase 1); frame vectors in `head-request-refusals.v1.json` (phase 4); one port wiring proof in `apps/fgos/tests/head_relay.rs` (phase 7); widen tests → `backlog_checkpoint.rs` |

The new `land` component's `mustNotOwn` lists: work item records and their renders; plan, backlog and discussion
files; verification (tests, gates, regenerate, plan contract); git mutation primitives and the merge-slot lock.

## Phases and waves

| Phase | Name | Wave | Files owned (summary) | Depends on |
|---|---|---|---|---|
| 1 | [Land crate: transaction only](./phase-01-land-crate-transaction-only.md) | 1 | `packages/land/**` (git mv from supervision), supervision `lib.rs`/`Cargo.toml`/`observe-kinds.json`/`portfolio.rs`/`wake.rs`/`plan_guard.rs`(new)+`tests/plan_guard.rs`(new), root `Cargo.toml`, `scripts/lib/git-one-door-declarations.v1.json` | - |
| 2 | [Git and runtime trims](./phase-02-git-runtime-trims.md) | 1 | `packages/git/rust/src/land.rs`+tests, lock registry, `packages/distribution/rust/src/targets.rs`+tests, git spec | - |
| 3 | [Config and the plan contract reader](./phase-03-config-plan-checks-head-frame.md) | 1 | config-standard/schema `land`→`verify`, runner schema, config crate, migration contract, confinement regenerate, `plan-contract-check.mjs` (key rename only)+test, `scripts/lib/instruction-projections.mjs` comment, project config (`release.checks` only), `step-b-config.patch` | - |
| 4 | [Verb data, head land frame, release check, head permissions](./phase-04-cli-run-supervisor-session-host.md) | 1 | `command-manifest.json`/`command-routes.json` (hand-edited), run-supervisor `head_relay.rs`+`tests/head_relay.rs`+`head-request-refusals.v1.json`, `head-request.v1.json`, `head_request.rs`+tests, session-host `release.rs`, `head-permissions.v1.json`, run-supervisor/session-host specs | - |
| 5 | [Component model, specs, doctrine, fast-lane generator](./phase-05-component-model-specs-doctrine.md) | 1 | `components.yaml`, overlap door, `docs/platform/land/spec.md`, specs, doctrine sources + rendered copies, `fast_lane.rs`+tests+fixtures, changelog | - |
| 6 | [Work-item checkpoint verb](./phase-06-work-item-checkpoint-verb.md) | 2 | `apps/fgos/src/wiring/backlog_checkpoint.rs`, `session_write_publish.rs`, `backlog_host.rs`, `portfolio.rs`, `backlog_door.rs`, backlog-door contract, their tests, work-state spec | 1 |
| 7 | [Land host wiring](./phase-07-land-host-wiring.md) | 2 | `apps/fgos/src/wiring/land.rs` + `land/`, `supervision.rs`, `mod.rs`, `main.rs`, `worktree.rs`, `routing.rs`, `cli_projector.rs`, `head_relay.rs` (port impl) + `apps/fgos/tests/head_relay.rs`, `apps/fgos/Cargo.toml`, doctor rows, observe wiring | 1, 2, 4 (port signature, frozen) |
| 8 | [Integration and two-step rollout](./phase-08-integration.md) | 3 | `Cargo.lock`, regenerated census and views, merge resolution | 1-7 |

Wave 1 phases touch disjoint files and each verifies alone. Phases 6 and 7 both edit `apps/fgos`, one compile unit:
they are coded in parallel on disjoint files against the interface contract and compile together in phase 8 step 1.
No file appears in two phases. Generated files belong to the phase whose sources change them; phase 8 re-runs the
whole chain and owns `Cargo.lock`.

**Rollout (red-team FM1).** Step A lands the code with the repo config unchanged (the activated old binary still needs
`land.gates`). After the new release is activated, step B lands the config move and the doctrine that names
`backlog checkpoint`. Each step reverts with one revert (phase 8).

## Acceptance criteria

- [core] AC1: a branch land's outcome names only transaction steps: `outsideSteps` ⊆ {`sync`, `slot-wait`} and
  `tailSteps` hold no gate, regenerate, door-files, candidate or target-wait step; no `gatesRun`/`gateMs` field exists.
  Proof: `packages/land/rust/tests/land.rs` `a_branch_land_runs_no_command_and_names_only_transaction_steps`.
- [core][live-proof: lead of this plan] AC1-live: on the activated release, `slotHeldMs` of a Rust-touching branch land
  is under 10 s (land answer / `fgos.land.attempt` record); recorded as one follow-up row.
- [core] AC2: a docs-only `fgos land --paths` spawns no process: `LandPorts` has no command runner (structural), and
  `a_paths_land_of_a_doc_commits_it_and_runs_nothing` proves the commit.
- [core] AC3: a branch land is never refused by another plan's or item's rendered file: `fgos-land` depends on neither
  `fgos-work-item` nor `fgos-supervision` (`cargo tree`, `fgos authority check`), and
  `a_branch_land_lands_while_main_holds_an_invalid_plan_and_an_unknown_item_status` passes.
- [core] AC4: `components.yaml` has component `land` (T8-delivery, launcher ring, paths `packages/land/`,
  `docs/platform/land/`, `apps/fgos/src/wiring/land.rs`, `apps/fgos/src/wiring/land/`, mustNotOwn as above);
  `supervision` no longer owns the land door; `fgos authority check --all` is green.
- [core] AC5: overlap: main moved disjoint paths → lands; main changed a path the branch changed to different bytes →
  `land-base-overlap`, nothing pushed; main holds the branch's own bytes (stacked/squashed parent) → lands; a derived
  path both sides changed that merges cleanly → lands; textual conflict → `land-conflict-aborted`. Proofs in
  `packages/land/rust/tests/land.rs`.
- [core] AC6: `fgos backlog checkpoint` renders, lands and settles under the merge slot; a pending row file and
  `plans/backlog.md` reach main in one commit; a plan the store holds `done` closes the items it cites; a `backlog set`
  between two checkpoints is never reverted; one invalid hand edit skips only its file. Proofs in
  `apps/fgos/tests/backlog_checkpoint.rs`.
- [core] AC7: no old path remains (L10): the two sweeps of phase 8 step 4 return nothing outside history docs and
  `CHANGELOG.md`; after step B, `git grep -nE "land\.regenerate|land\.gates" -- core domains docs .fgos/config.yaml` is empty too.
- [core] AC8: `node scripts/test-affected.mjs run --base origin/main` and `fgos release check --worktree <integration
  worktree>` show no new red against the branch point.
- [core] AC10: a head's paths land that changes its plan's footprint (lead), a running plan's host, or drops the
  contract marker, and a head's branch land that drops the marker, is refused by the Rust head land frame before any
  ticket: rules owned by `packages/supervision/rust/tests/plan_guard.rs`, frame vectors in
  `packages/run-supervisor/contracts/head-request-refusals.v1.json` (walked by `tests/head_relay.rs`), port wiring by
  one case in `apps/fgos/tests/head_relay.rs`.
- [core] AC11: the doctrine describes one plan branch per plan: sequential phases share its worktree, parallel phases
  merge back into it and lose their worktree, and the plan lands at a land point (default: last wave), never phase by
  phase; core texts (`fgos-lead`, `plan-contract.md`) name no rebase/regenerate/test command, which stay in
  `domains/coding/`. Proof: phase 5 item 3c and the three `git grep` lines of its Verify block (text only, no code).
- [debt-ok] AC9: evidence-hash check at land (verified tree == landed tree) is deferred; follow-up row named in Q4.

## Open questions (defaulted; the plan runs on the defaults, nothing waits on them)

- **Q1 Reverse load home.** The owner asked to keep only the read-time import, but the read path only *reports* an
  unrendered sha (`backlog_host.rs:303-345`); rendering without importing first would overwrite a hand edit. Default:
  the import stays inside work-item's own `fgos backlog checkpoint` (work-item reading its own files, per file, never
  inside someone else's land) plus `fgos backlog import`; reads keep reporting; the spec line is corrected.
  Alternative: make the read path import (a write on a read verb; larger).
- **Q2 Plan-file guards.** Default (rebased 2026-12-15: the frame is Rust now): the land guards move whole into
  `fgos_supervision::plan_guard` and the Rust head land frame enforces them through a port before any ticket, for paths
  and branch lands of every head; no Node twin and no `plan-contract-check --base` mode. Remaining gaps: an unconfined
  `fgos land` typed by a person is not guarded, and a head that rewrites `plan.md` between the frame check and the
  ticket's commit is not caught (closed by the AC9 follow-up, a land that refuses a tree other than the checked one).
  Alternative: keep the guards in land as a byte check of the committed paths (keeps a plan-file rule inside land,
  against the decision).
- **Q3 Other projects' `land:` config.** Default: section `land` retired in `migration.v1.json`; `land.regenerate`
  moves to `verify.regenerate` through `migrate.rs`; `land.gates` dropped with a finding. If the migrate path does not
  run on upgrade, the confinement reader must also read the retired key for one release. Alternative: keep a deprecated
  `land` schema one release (twin path; L10 says no).
- **Q4 Evidence hash at land.** Deferred (AC9). The fastest safe option is the overlap check; an evidence check needs a
  record format and a writer that land would read (new mechanism). Follow-up row: "land refuses a tree that differs
  from the tip the closing gate checked", paired with `p-ch3ylgdvwj` (trunk verifier).
- **Q5 Fast-lane rule text.** `core/instructions/ready-plan-runs-unattended.md` says fast-lane plans close at
  `fgos land <branch> --test` "with the land gates on the diff". Default: edit to "after the pre-land verification of
  the coding doctrine" (process wording, not a locked law; follows the owner's decision). Alternative: ask first.
- **Q6 Who runs the checkpoint.** Default: secretary after backlog writes, supervisor once per wake that saw a fact
  written; leads only `backlog set`. Risk: renders lag. Alternative: the watcher tick runs it (follow-up if lag is seen).
- **Q7 Regenerate executor for confined seats.** `runner.confinement.regenerateChain` defaulted to false when this was written, so a confined
  write seat cannot run `verify.regenerate.run`. Default: the unit that implements the phase regenerates when the
  project turned `regenerateChain` on; otherwise the lead (unconfined head) runs it in the worktree before the closing
  gate, and the release check's routing invariants (`routing.rs` tests) and census tests catch a miss.
  **Settled 2026-12-15:** owner question q-t4msjydzwk (option A, 2026-12-13) already allowed it; this project sets
  `runner.confinement.regenerateChain: true` and `planFootprintWrites: true` (`ff50fcb719`), and the standard default of
  `regenerateChain` is true for every project since `4745976c30` (owner 2026-12-15), so the unit regenerates. Phase 3
  repoints the key's doc text from `land.regenerate.run` to `verify.regenerate.run`; the step-B patch does the same for
  the project file's copy of that doc line.
- **Q8 Human merge consent on land (harden phase 5f).** The harden plan's parked phase 5f (owner answer Q-D (a),
  `q-wvjqtaxbze`) makes `fgos land` call the human gate's `require` in-process for a guarded change, editing
  `packages/supervision/rust/src/land.rs`. Default: if 5f is on main when this plan starts, phase 1 keeps that call as a
  transaction precondition behind a `LandPorts` consent port filled by phase 7 (it runs no command and reads no plan,
  so it fits "transaction only"; `fgos-land` may depend on `fgos-human-gate`, never on work-item or supervision); its
  test ports into `packages/land/rust/tests/land.rs`. If 5f is not on main, nothing here changes and 5f retargets to
  `packages/land/rust` after this plan. **Settled 2026-12-15: owner chose the default (A)**; consent stays in land behind
  the port, not in the head frame.
- **Q9 Plan branch and land points (owner, 2026-12-16; phase 5 item 3c, AC11).** A plan integrates on one plan branch
  and lands at land points instead of each phase landing alone. Open sub-question: land only at the end of the last
  wave, or also at the end of any wave whose combined tree is coherent? Default: last wave only; a lead may choose an
  earlier wave end and states why in its report. Not settled by the owner yet. Cost of the default being wrong:
  one larger land and a longer-lived branch (more `land-base-overlap` risk); reverse path: a one-line doctrine edit.
  Evidence still missing (not measured): time per phase spent in land, and any plan saved by an already-landed phase
  after a lead died (the plan branch is pushed after each phase for that case).

## Validation Log

### Session 1 (2026-12-15, `ak-plan validate`, owner unreachable: answered from settled decisions and code)

| # | Question | Answer | Source |
|---|---|---|---|
| V1 | Does land check verification evidence? | No, deferred (Q4) | orchestrator: "your call, fastest safe" |
| V2 | Overlap by path or by crate? | Path (literal prefix via `fgos_write_scope::overlaps`); crate-level is Rust knowledge for the trunk verifier `p-ch3ylgdvwj` | decision "binary is hardware" |
| V3 | Delete `land.gates` / `land.regenerate`? | `land.gates` deleted (cheap checks fold into `release.checks` + doctrine); `land.regenerate` moves to `verify.regenerate` (4 other readers) | code readers in Measured facts |
| V4 | Reverse load | Open, defaulted (Q1) | code contradicts spec |
| V5 | Plan-file guards | Open, defaulted (Q2) | owner addition item 4 |
| V6 | Other projects' config | Open, defaulted (Q3) | `doctor.rs:449` |
| V7 | Fast-lane rule wording | Open, defaulted (Q5) | `ready-plan-runs-unattended.md` |
| V8 | Who triggers the checkpoint | Open, defaulted (Q6) | skills relied on "next portfolio land" |
| V9 | A conflict in a generated file used to be settled by land's regenerate; now? | Refused as a conflict; doctrine: take the target's copy, regenerate, commit | decision: regenerate leaves land |
| V10 | Should the release check still regenerate before checks? | No: it would hide a stale generated file; `restore_regenerated` stays (red-team) | `head_request.rs:2513-2552` |
| V11 | Can the checkpoint hold `work-item-record` across its land? | **Corrected by red team**: yes, in rank order: take `merge-slot` (20) first, then `work-item-record` (57), lend the slot to the paths land, settle, release. The first answer (release the lock before land) let concurrent checkpoints revert facts. | `lock-registry.v1.json`; `land.rs:3266-3279` |
| V12 | Closing cited items: landed-event reactor or doctrine? | Neither new: existing `close_items` logic moves into the checkpoint verb | owner addition item 3 |

### Verification Results
- Claims checked: about 25, inline with `git grep`/`sed` (Full tier by phase count; not by separate role agents).
- Verified: about 21 | Failed: 4, fixed:
  - `scripts/git-one-door-scan.mjs` has no `--check`; the census is regenerated and tested in phase 8.
  - `cargo test` takes one positional filter; phase 7 passes filters after `--`; `apps/fgos/tests/cli_tests.rs` has no land test.
  - `scopes_overlap` parses globs; phase 1 uses `overlaps` on literal paths (`write-scope/src/lib.rs:208`) and
    `Inspect::commits_between` (`git/rust/src/inspect.rs:1669`); renames are delete+add (`DiffScope` default, `inspect.rs:87-91`).
  - Config sections are bundled (`packages/config/rust/src/bundle.rs:17`) and `land.regenerate` is read from the
    trusted root (`golden_snapshot.rs:509`); phase 3 keeps that rule for `verify.regenerate`.

### Whole-Plan Consistency Sweep (after red team)
- Phases renumbered 1-8 (git trims split out as phase 2); every cross-reference, the table and the contract owner
  column re-checked with `grep -n "phase [0-9]"`.
- Stale terms searched (`forwarder.rs`, `lead` checkpoint grant, `mod.rs` in two phases, `release work-item-record
  before land`, `regenerate_in` kept): none left except in the red-team record below.

### Session 2 (2026-12-15, rebase on harden-next-round; owner unreachable: answered from code and settled decisions)

| # | Question | Answer | Source |
|---|---|---|---|
| V13 | Where do the plan-file guards live now that the head frame is Rust? | `fgos_supervision::plan_guard` (moved whole from land, pure over bytes), called by the frame's port; no Node twin, no `plan-contract-check --base` | harden `e85454da6c`; design principles 1, 7 |
| V14 | How does `fgos land --test` fail after the change? | Route `retired_flags: ["test"]`, the handler refuses with a hint | `command-route-descriptor.md:48` |
| V15 | Which test owns "`verify` is protected"? | Existing `every_command_sensitive_config_key_is_a_protected_config_path` (`permissions.rs:549`); no new test | code |
| V16 | Does `release.checks` still gain `export-command-selectors --check`? | No: the script is deleted; its invariants are `routing.rs` tests, run by `test-affected --only rust` | harden `2a167d7ad7` |
| V17 | `regenerateChain` default? | true for every project (`4745976c30`); Q7 text corrected | main |
| V18 | Human consent on land (harden 5f) | Open, defaulted (Q8) | harden plan Q-D (a) |

### Verification Results (Session 2)
- Claims checked: 34 (every new or changed cite), against `plan/harden-next-round-side` `09063f91f8`,
  `plan/harden-next-round` `f46d942c4a` and `origin/main` `4745976c30`. Tier: Full (8 phases), inline with `git show`/`grep`.
- Verified: 33 | Failed: 1, fixed: phase 7 said "extend the existing head_relay test's scratch repository"; its scratch
  projects hold no git repository, so the port proof is one new test (it is the only proof of that boundary).
- Unverified, left to the implementer at start (parked harden phases, no code yet): which `src/`, `bin/`, `test/` files
  still exist; the config door `plan-contract-check.mjs` reads through after harden 5o; whether 5f landed (Q8).

### Whole-Plan Consistency Sweep (Session 2)
- Searched all plan files for `head-request.mjs`, `head-request.test.mjs`, `planFileChangeRefusal`, `--base`,
  `export-command-selectors`, `command-registry.mjs`, `src/setup/instruction-projections`, `scripts/git-mutation-census`,
  `registrations.test.mjs`, `defaults to false`: remaining hits are only in history text (Session 1 logs, red-team
  table R8/R14/R19, the Rebased section) and the conditional notes.
- Phase ownership re-checked: phase 3 lost the frame; phase 4 owns run-supervisor `head_relay.rs`, its tests and both
  head-request contracts; phase 7 owns `apps/fgos/src/wiring/head_relay.rs` and its test; phase 1 owns `plan_guard.rs`.
  No file is in two phases. Waves unchanged (phase 7 also waits on phase 4's frozen port signature, wave 1).

## Red Team Review

### Session 1 (2026-12-15): four reviewers (scope, failure modes, security, assumptions), 32 raw findings, 16 after dedupe

| # | Finding | Severity | Disposition | Applied to |
|---|---|---|---|---|
| R1 | Rollout: once the config drops `land.gates`, the activated old binary refuses every land `land-gate-missing` (`land.rs:842-846`), also blocking rollback | Critical | Accept | two-step rollout: phases 3, 5, 8; plan Rollout |
| R2 | Checkpoint rendered and settled outside the merge slot, so two checkpoints revert each other's facts; V11 premise wrong (20 → 57 is legal order) | Critical | Accept | phase 6 architecture; V11; AC6 |
| R3 | `protectedConfigPaths` holds `land`; moving the command to `verify` lets a head patch the command a confined seat runs | Critical | Accept | phase 4; contract |
| R4 | Plan-file guards moved to doctrine run by the agent they constrain (bypass) | High | Accept (modified): enforced in the head land frame, rules in one function | phase 3; work-item row 4; Q2; AC10 |
| R5 | Overlap on generated files, lockfiles and identical bytes (stacked/squash) starves lands | High | Accept: content compare + `derived` globs; conflicts still refuse | phase 1; phase 7 fills `derived`; AC5 |
| R6 | A branch that merged main moves the merge base and skips main's earlier commits | High | Accept in doctrine (rebase-first); semantic breaks across disjoint paths stay accepted risk for `p-ch3ylgdvwj` | phase 5 step 1 |
| R7 | One invalid file on main wedges every checkpoint | High | Accept: per-file skip and report | phase 6; AC6 |
| R8 | Head land frame is Node `src/session-host/head-request.mjs` (+ tests, live probe), unowned | High | Accept | phase 3 |
| R9 | `RefusedItem`/`IndexError`/`BacklogRef` used by `wake.rs`, portfolio check; `LandRefusal`/`LandProgress` shape not frozen | High | Accept | phase 1; contract |
| R10 | Removing `LandRequest.files` breaks WAL intent parsing (`wal.rs:766-782`, `deny_unknown_fields`) | High | Accept: kept, passed empty; removal is a follow-up | phase 2; phase 8 follow-ups |
| R11 | Fast-lane generator `fast_lane.rs:164-224` + fixtures hard-code `--test` and "land closes the row", unowned | Medium | Accept | phase 5 |
| R12 | Release check: deleting `restore_regenerated` breaks check-checkout cleanup | Medium | Accept: only `regenerate_in` goes | phase 4; V10 |
| R13 | Lead has `writes: []`; a portfolio-wide checkpoint grant widens its cage | Medium | Accept: secretary and supervisor only | phase 4; phase 5; Q6 |
| R14 | Unowned pins: `registrations.test.mjs`, setup-doctor-registry doc, `backlog_add.rs`, `repo-differences.v1.json`, `writes-to-main.md`, `backlog_door.rs` comment, distribution targets, `worktree.rs` | Medium | Accept | phases 2, 3, 5, 6, 7 |
| R15 | `mod.rs` in two phases; `Cargo.lock` shared; routes test needs phase 7 | Medium | Accept | phase 7 owns `mod.rs`; phase 8 owns `Cargo.lock` and runs the routes test |
| R16 | Phase 1 too big for the critical path | Medium | Accept (partial): git/lock/distribution trims split out as phase 2; the crate port stays one phase (one file moved and trimmed) | phases 1, 2 |
| R17 | Generic retired-key rows in `migration.v1.json` exist; custom doctor code unneeded | Low | Accept | phase 3 |
| R18 | Citation errors (`drive` 3067, `overlaps` 208, `DiffScope` 87-91, `release.rs:880`, registry 1725) | Low | Accept | plan facts; phases |
| R19 | `plan-contract-check --base` and larger `release.checks` are scope additions (RUL104) | Low | Partial: `release.checks` grows by two cheap checks only; `--base` kept because the guard needs one function both the frame and doctrine call | phase 3 |
| R20 | No enforced substitute for the gates; fast-lane unchecked | High | Reject | settled owner decision: verification leaves land; doctrine + closing gate own it; evidence check is follow-up AC9 |
| R21 | Delete the land Cargo target root | Low | Reject | the release check still builds there (`LAND_CARGO_TARGET`); only the pool children are reaped |
| R22 | Crash between render and land leaves dirty rendered bytes | Medium | Reject as new risk | today's paths land holds the same in-memory restore; rendered bytes are store renders the next checkpoint reproduces |
| R23 | Checkpoint as a ticketed head frame | Low | Reject | a paths land is now seconds; follow-up only if measured above 30 s |

### Session 2 (2026-12-15): light pass on the rebase changes only (assumptions, failure modes, security)

| # | Finding | Severity | Disposition | Applied to |
|---|---|---|---|---|
| R24 | The frame checks `plan.md` bytes before the ticket; a head whose plan directory is bound writable can rewrite `plan.md` before the ticket's land commits it (time-of-check gap the in-land guard did not have) | Medium | Accept as residual risk, named: closed by the AC9 follow-up (land refuses a tree other than the checked one); the confined lead is the only writer of its plan directory | Q2; phase 8 follow-ups (AC9) |
| R25 | `RelayPorts` gains a method with no default, so `apps/fgos` does not compile in phase 4's worktree | Low | Accept: a default `Ok(())` would be a silent bypass; phase 8 step 2 runs the routing invariants and the port proof | phase 4 Verify |
| R26 | The port must pick the same plan files the scoped commit will commit (directory and glob paths) | Medium | Accept: phase 7 expands the paths against the main checkout's changes as the scoped commit selects them; its one wiring proof names a plan through a directory path | phase 7 |
| R27 | Harden 5f may land after this plan starts, re-adding consent to the old `land.rs` | Medium | Accept: precondition re-check at start (phase 8 step 0); if 5f lands mid-plan the lead rebases and phase 1 applies Q8 | plan Rebased section; Q8 |
| R30 | A branch land compared tip to tip would refuse `plan-contract-marker-removed` when the trunk added the marker after the branch's base and the branch never touched that plan | High | Accept: branch rule covers only plan files the branch changed since its merge base | contract; phase 7 |
| R31 | `verify` protected-path proof goes red in phase 4's worktree alone | Low | Accept: named as a phase-8 cross-phase proof | phases 3, 4, 8 |
