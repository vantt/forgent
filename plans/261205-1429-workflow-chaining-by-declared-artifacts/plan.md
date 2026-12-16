---
contract: plan-v1
title: "Chain an item's short workflows by declared artifacts through the workflowFor seam in the engine"
status: draft
priority: P1
blockedBy:
  - 261124-1026-harden-next-round
base: c9fcea9e4e8f52bed53023d069561ace220b063a
footprint:
  - plans/261205-1429-workflow-chaining-by-declared-artifacts/**
  - packages/workflow/rust/src/definition/**
  - packages/workflow/rust/src/records.rs
  - packages/workflow/rust/src/propose/mod.rs
  - packages/workflow/rust/tests/**
  - domains/coding/workflows/**
  - domains/coding/registry.yaml
  - domains/coding/compiled.json
  - domains/coding/skills/**
  - core/skills/fgos-cook/**
  - core/skills/fgos-supervisor/**
  - plugins/fgOS/skills/**
  - .agents/skills/**
  - .claude/skills/**
  - packages/supervision/rust/src/sources.rs
  - packages/supervision/rust/src/wake.rs
  - packages/supervision/rust/tests/**
  - apps/fgos/src/wiring/workflow.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/supervision_verbs.rs
  - apps/fgos/tests/workflow_verbs.rs
  - packages/work-item/rust/src/render/item.rs
  - packages/work-item/rust/tests/**
  - core/config-standard/watcher.yaml
  - packages/host-runtime/contracts/command-manifest.json
  - packages/git/contracts/mutation-census.v1.json
  - packages/component-authority/model/components.yaml
  - docs/platform/workflow/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/work-state/spec.md
  - docs/platform/runner/spec.md
  - docs/reading-map.md
  - docs/decisions/index.md
  - changelog.d/*
source:
  - plans/discussions/ds-mjoeii6rtx-workflow-chaining/DISCUSSION.md
  - p-xz3rns7o52
created: 2026-12-05
---

# Chain an item's short workflows by declared artifacts

Answers `ds-mjoeii6rtx` (set B of the split of `ds-3in4yb5thk`), settled 2026-12-05 with DB1-DB8. Every
choice below cites the D-ID it honors; none reopens one.

**Re-planned 2026-12-16 against the post-HNR tree** (`reports/replan-261216-post-hnr.md`). The first version
(base `ae5e7dea6e`, 11 phases) targeted the Node payload. The harden-next-round program (HNR,
`261124-1026-harden-next-round`) has since deleted that payload: Workflow is the Rust crate `packages/workflow/rust`
(phases 3a-3k), and Work's second engine, its pools, `step-fsm.mjs` and the Node domain registry are deleted, not
ported (D-ADR0093 in `docs/platform/work-state/spec.md`; phases 5d, 5g, 5h, 5m, 5n, 5p). D-ADR0093 absorbed this
plan's deletions: "a plan that finds it gone after this one lands shrinks". So cut 2 and cut 3 of DB6 are done, the
fan-out move is moot, and what remains is the new design: the declared in/out/runner, the six workflows, the route
table, the seam with its ceiling check, and cut 1. `base` is `a28dd8a668` (the tip of `plan/hnr-lp2`, which holds both
HNR land points); the final base is main once HNR land point 2 is there, which is why the plan is `blockedBy` HNR.

**Refreshed 2026-12-17 on main `c9fcea9e4e`.** HNR land point 2 is on main (`f751cc10c4` deleted the last `src/`
modules, `6843667507` closed the program), so the `blockedBy` is met. `git log a28dd8a668..c9fcea9e4e` touches no
footprint path except `packages/component-authority/model/components.yaml` (other rows; the `runner` row still carries
alias `work-driver`, l.686) and `domains/coding/slice-kinds.yaml` (outside the footprint). Every fact below was
re-checked: `DEFAULT_GUIDE = "coding/feature"` (`propose/mod.rs:27`), `sources::Discussions` (`sources.rs:122`,
registered at `wiring/supervision.rs:4144`), the keeper's `workflow_records` call (`wiring/supervision.rs:4103`),
`admit_ready`'s lead start (`wake.rs:669`), `workflowFor: {}` and `defaultWorkflow: feature` (`registry.yaml:107-108`).
Parallel plan `261216-2346-work-item-leftovers-after-harden` changes only the `fgos backlog query` read path; it shares
`packages/work-item/rust/tests/**` and `docs/platform/work-state/spec.md` with phases 5 and 7, touched here in small
separate hunks; whichever lands second rebases.

## Outcome

An item's short workflows chain by declared artifacts. Each workflow definition (existing format, validated by the
Rust kernel `packages/workflow/rust/src/definition/`) declares its input (an artifact type in a status), its output
and its runner (DB1). Coding runs as six short workflows, `discover`, `shape`, `plan`, `deliver`, `retro`, `cleanup`
(DB4); `feature.yaml` and `bugfix.yaml` are gone, and bugfix is route rows plus a `workType`-keyed variant of the
planning decision inside `plan.yaml` (DB4, refined by the supervisor relay below). `workflowFor` in
`domains/coding/registry.yaml` is the route table (DB3). The engine's scheduling projection
(`packages/workflow/rust/src/records.rs`) names the next workflow's runner for one item from set A's record and
that table, and never enters a stage past the item's `ceiling` (DB3, DB5). The supervisor only triggers the runner,
through the existing `workflow-cases` source. The two hard-coded hand-offs (the keeper's `discussions` source, now
`sources::Discussions` in `packages/supervision/rust/src/sources.rs`, and `admit_ready`'s lead start in `wake.rs`)
are deleted in the same change (DB6 cut 1). Work's second engine is already gone (HNR, D-ADR0093); this plan records
which of its behaviours the new workflows carry (DB8, harvest from history).

**Supervisor relay, help event `f51222431450d34f` (owner OK'd passing it on, 2026-12-05).** `feature.yaml` and
`bugfix.yaml` differ in more than route rows: the planning-step decision is `should: [shape-plan,
validate-plan]` for feature and `should: validate-plan`, `mayInstead: [scout-blast-radius, shape-plan]` for
bugfix, and bugfix's purpose adds "cause shown before the edit". The split `plan` workflow carries this as a
`workType`-keyed variant inside the existing definition format; a separate bugfix file never comes back. This
sharpens DB4's "only routes differ" without reopening it.

**Layering (planner's call, design principle 2).** `workflow` is stack T6 and `work-item` is T8, so the workflow
crate never imports `fgos-work-item`. The selector in `records.rs` is a pure function over plain item facts
(`workType`, latest artifact and status, `ceiling`, current root stage) that the host wiring reads through the
work-item door and passes in. The engine still decides; the wiring only reads (DB3 unchanged).

## Acceptance criteria

1. [core] Coding runs as six short workflows in `domains/coding/workflows/` (`discover.yaml`, `shape.yaml`,
   `plan.yaml`, `deliver.yaml`, `retro.yaml`, `cleanup.yaml`), each declaring `input`, `output` and `runner`;
   `feature.yaml` and `bugfix.yaml` are gone; bugfix differs only by route rows and the `workType` variant of
   `plan`'s planning decision; `fgos workflow propose` defaults to `coding/deliver`. Check:
   `cargo test -p fgos-workflow --test definition --test proposer`, `ls domains/coding/workflows/`, and
   `rg -n "coding/(feature|bugfix)" domains core packages/workflow/rust apps/fgos/src packages/host-runtime/contracts`
   returns nothing outside `packages/workflow/contracts/` recorded vectors (DB2, DB4).
2. [core] `workflowFor` in `domains/coding/registry.yaml` is filled, keyed by `workType` and input "artifact in
   status", in the guide vocabulary (`should`, `mayInstead`, `reason`, `listedRoutesOnly`), and a bad row is refused
   when the route table loads (no `reason` on `should`, a route to an undeclared workflow). Check:
   `cargo test -p fgos-workflow --test definition` route-table cases and `node scripts/build-domain-registry.mjs --check`
   (DB3).
3. [core] The settled discussion → planner and ready plan → lead hand-offs run through the seam: `sources::Discussions`
   and the `discussions` entry of `watcher.schedulingSources` are deleted, and `admit_ready` no longer calls
   `ports.start.start("lead", …)`; admission stays in `admit_ready`. `discussion_source.rs` stays: it is the
   `fgos.discussion.status` record source and the `settled()` reader the standing-orders source uses. Check:
   `cargo test -p fgos-supervision` and `cargo test -p fgos --test supervision_verbs`;
   `rg -n "struct Discussions|sources::Discussions|start\(\"lead\"" packages/supervision apps/fgos/src` returns
   nothing; `rg -n "discussions" core/config-standard/watcher.yaml` names no scheduling source (DB3, DB6; carried
   `[core]` from `ds-3in4yb5thk`).
4. [core] A stage past the item's `ceiling` is never entered: the selector makes no start record and the item shows
   "stopped at ceiling", with no error and no question. Check: the ceiling case in
   `packages/workflow/rust/tests/projection.rs` and the display case in `packages/work-item/rust/tests/` (DB5; carried
   `[core]` from `ds-3in4yb5thk`).
5. [core] Every behaviour of the deleted Work engine (`loop.mjs`, `operation-choice.mjs`, `work-dispatch.mjs`,
   `fanout-batch.mjs`, `anti-loop.mjs`, the four pools, the Work branches of `fgos step` and `fgos discover`) has one
   disposition in `reports/harvest-work-layer.md`: present (owning Rust code and test), carried by one of the six
   workflows (the file and key that carries it), or dropped (why, with D-ADR0093 as the ground where it applies).
   Check: every harvest row has a disposition and an evidence path, and each carry row is
   named in the phase that writes it (DB8 read against D-ADR0093; owner chose A, 2026-12-16).
6. [core] The plan's own change shows no new red against its branch point: its own tests plus the affected tests and
   `fgos release check --worktree <integration-worktree>` (D-ADR0086).

## Non-goals

- The item record, its store and status design (set A, `ds-3in4yb5thk`, plan `261125-2137-domain-agnostic-item-component`,
  done). This plan reads it through the work-item door only.
- Which items are pulled, how many, and who writes `ceiling` (set C, `ds-ipvis4jkpc`, plan
  `261205-2218-work-pull-one-order-for-preparation-and-admission`); pool ordering goes there (B9).
- Admission (footprint, budgets, capacity), which stays in `admit_ready`.
- The fast-lane door's own lead start (`fgos supervisor fast-lane`, `apps/fgos/src/wiring/supervision.rs`): it is an
  owner-invoked door that admits and starts in one call, added after DB6 by plan `261213-0816-fast-lane-and-unblocking`,
  not the keeper's "who comes next" hand-off DB6 names. Recorded in the re-plan report as a decision, not asked.
- Deleting Work's second engine and `step-fsm.mjs` (DB6 cuts 2 and 3): done by HNR (D-ADR0093).
- Porting any deleted Work behaviour as new code (RUL104): a harvest row that would need new code goes to the
  closing report's owner-ideas section.
- The gateway MCP surface. Any new engine, component or door (owner constraint, round 3).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Workflow definition head keys `input`, `output`, `runner` (with optional `maxRounds`, harvest row 14), and a `workType`-keyed decision and purpose variant | `workflow` | Extends the Rust kernel (`packages/workflow/rust/src/definition/validate.rs`, `guide.rs`); no side mechanism (DB1, DB2). |
| Six short coding workflow definitions | `workflow` | survivor: `domains/coding/workflows/{discover,shape,plan,deliver,retro,cleanup}.yaml`; retired: `domains/coding/workflows/feature.yaml`, `domains/coding/workflows/bugfix.yaml` (DB4). `propose`'s default guide moves to `coding/deliver` in the same change (L10). |
| `workflowFor` route rows keyed by `workType` and input artifact in status, read and validated by the workflow kernel | `domain-registry/definition-load` | Fills the existing empty table. No reader exists today (the Node `resolveWorkflow` went with `src/state/domain-registry.mjs`, HNR 5n), so nothing old moves. |
| Next-workflow selector with the ceiling check, in the scheduling projection | `workflow` | Extends `packages/workflow/rust/src/records.rs`; pure over item facts passed in by the wiring (T6 never imports T8). Record shape unchanged: `supervision/scheduling-record.v1` (`needs.kind: role` for one route, no `needs` for judgement) (DB3, DB5). |
| "Stopped at ceiling" on the item's display | `work-item` | Reuses set A's stage clamp (`packages/work-item/rust/src/model/stage.rs` `Derived.clamped`); rendered in `render/item.rs` if not shown today. |
| Planner and lead starts driven by projection records | `supervision` | survivor: `workflow-cases` source; retired: `sources::Discussions` (`packages/supervision/rust/src/sources.rs`), the `discussions` scheduling source name, the lead start inside `wake.rs` `admit_ready` (DB6 cut 1). |
| Work-engine claims left on the `runner` row | `runner` | retired: alias `work-driver` and the `owns` lines that name the deleted engine (ready-work selection, Stage Operation choice, anti-loop around Work execution); the row itself stays. |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Definition format declares input, output, runner and a workType variant](phase-01-definition-in-out-runner.md) | - | packages/workflow/rust/src/definition/validate.rs, packages/workflow/rust/src/definition/guide.rs, packages/workflow/rust/tests/definition.rs | 1 | draft |
| 2 | [Harvest the deleted Work layer from history](phase-02-harvest-work-layer.md) | - | plans/261205-1429-workflow-chaining-by-declared-artifacts/reports/harvest-work-layer.md | 1 | done |
| 3 | [Six short coding workflows; feature and bugfix retired](phase-03-six-short-coding-workflows.md) | 1, 2 | domains/coding/workflows/**, domains/coding/registry.yaml, domains/coding/compiled.json, packages/workflow/rust/tests/definition.rs, packages/workflow/rust/tests/proposer.rs, packages/workflow/rust/src/propose/mod.rs, apps/fgos/src/wiring/workflow.rs, apps/fgos/tests/workflow_verbs.rs, packages/host-runtime/contracts/command-manifest.json, domains/coding/skills/**, core/skills/fgos-cook/**, plugins/fgOS/skills/**, .agents/skills/**, .claude/skills/**, changelog.d/261216-coding-short-workflows.md | 2 | draft |
| 4 | [Route table in workflowFor](phase-04-route-table.md) | 3 | domains/coding/registry.yaml, domains/coding/compiled.json, packages/workflow/rust/src/definition/catalog.rs, packages/workflow/rust/tests/definition.rs | 3 | draft |
| 5 | [Seam in the scheduling projection](phase-05-seam-in-projection.md) | 4 | packages/workflow/rust/src/records.rs, packages/workflow/rust/tests/projection.rs, apps/fgos/src/wiring/workflow.rs, apps/fgos/tests/workflow_verbs.rs, apps/fgos/src/wiring/supervision.rs, packages/work-item/rust/src/render/item.rs, packages/work-item/rust/tests/** | 4 | draft |
| 6 | [Cut 1: hand-offs through the seam](phase-06-cut-1-handoffs.md) | 5 | packages/supervision/rust/src/sources.rs, packages/supervision/rust/src/wake.rs, packages/supervision/rust/tests/**, apps/fgos/src/wiring/supervision.rs, apps/fgos/tests/supervision_verbs.rs, core/config-standard/watcher.yaml, packages/git/contracts/mutation-census.v1.json, core/skills/fgos-supervisor/**, plugins/fgOS/skills/fgos-supervisor/**, .agents/skills/fgos-supervisor/**, .claude/skills/fgos-supervisor/**, changelog.d/261216-handoffs-through-workflow-seam.md | 5 | draft |
| 7 | [Docs, decision history and the runner row](phase-07-docs-and-decisions.md) | 3, 6 | docs/platform/workflow/spec.md, docs/platform/supervision/spec.md, docs/platform/work-state/spec.md, docs/platform/runner/spec.md, docs/reading-map.md, docs/decisions/index.md, packages/component-authority/model/components.yaml | 6 | draft |
| 8 | [Integration](phase-08-integration.md) | 7 | plans/261205-1429-workflow-chaining-by-declared-artifacts/reports/integration.md | 7 | draft |

No phase is parked: set A's read port is on main (`261125-2137` is `done`; the item record carries `workType`,
artifacts with statuses and `ceiling`, `packages/work-item/rust/src/model/item.rs`). The old phases 4 (fan-out),
8 (cut 2) and 9 (cut 3) are dropped: HNR deleted their targets (commits in the re-plan report). The parts of old
phase 8 that HNR did not do (delete `feature.yaml`/`bugfix.yaml`, `defaultWorkflow`, the `work-driver` alias) moved to
phases 3 and 7.

Overlap: every shared path is between phases in different waves (3×1 `tests/definition.rs`, 4×3
`registry.yaml`, `compiled.json` and `tests/definition.rs`, 5×3 `wiring/workflow.rs` and `workflow_verbs.rs`, 6×5 `wiring/supervision.rs`, 6×3 rendered skill
trees). `domains/coding/compiled.json` is regenerated with `npm run build:domains` (or `node
scripts/build-domain-registry.mjs`) by phases 3 and 4, never by hand. Rendered skill copies are rebuilt with
`npm run build:skills` by the phase that edits the source skill. The land door's `verify.regenerate`
(`.fgos/config.yaml`) also rewrites `packages/git/contracts/mutation-census.v1.json` (it hashes `sources.rs`, `wake.rs`,
`records.rs`, `wiring/supervision.rs`, `wiring/workflow.rs`), the rendered skills and the component views; those
writes belong to whichever phase lands, and no phase edits them by hand. `fgos resource-check --plan` must be re-run on the
final base before `ready`.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| overlap check before ready | fgos resource-check --plan plans/261205-1429-workflow-chaining-by-declared-artifacts | planner |
| closing gate of each phase branch before land | fgos release check --worktree <phase-worktree> | lead |
| closing gate on the integrated tree | fgos release check --worktree <integration-worktree> | lead |
| land each phase branch | fgos land <phase-branch> | lead |
| regenerate the decision index | fgos decision-index | lead |

### Cleanup
Standing rule.

### Beyond the rule
One item: DB8 settled "harvest before deleting", and D-ADR0093 (owner default (a), 2026-12-15) then deleted the
Work engine with "port none". Owner question 1 asked whether the harvest only records dispositions or also carries
behaviours into the six workflows. **The owner chose A, 2026-12-16 (in chat):** harvest from history, carry what
fits as data, and list anything that needs new code as an idea. No `q-` id: `fgos questions answer` is refused when
an agent CLI is among the caller's ancestors, so the question was not put in the store, where it would stay open.
The harvest is done (`reports/harvest-work-layer.md`). No new component, door, grant or
trust boundary; no locked law changes. The workType variant of the planning decision is an owner-OK'd relay
(help event `f51222431450d34f`), inside DB4's frame.

### Split
Smallest parallel pieces (phases 1/2, then 3, 4, 5) and cut 1 as one step with no shim, as DB6 settled: the seam's
records and the deletion of `sources::Discussions` and the `admit_ready` lead start land in one commit, whose revert is
the reverse path. Nothing outside the worktree changes before land (no event-store migration, no config default
beyond the shipped `watcher.yaml`).

## Owner questions

1. DB8 harvest after D-ADR0093: answered **A** by the owner, 2026-12-16 (in chat). There is no `q-` id; see
   Beyond the rule. The five-part text is in `reports/replan-261216-post-hnr.md` §6.

The harvest's 3 ideas for the owner (`reports/harvest-work-layer.md`) are RUL104 additions, not plan questions. The
closing report repeats them under owner ideas.

## Risks and rollback

| Risk | Proof point / mitigation |
|---|---|
| Removing `feature.yaml` breaks `fgos workflow propose` and `fgos-cook`, which default to the `coding/feature` guide | Phase 3 moves `DEFAULT_GUIDE`, the manifest text and the skill citations to `coding/deliver` in the same commit; `deliver.yaml` keeps every activity `propose` needs (`implement-item`, `review-item`, `fix-verify-red`, `integrate`); `cargo test -p fgos-workflow --test proposer` and `cargo test -p fgos --test workflow_verbs`. |
| The new head keys change the normalized JSON of definitions that do not use them, shifting `guideSha256` of running cases | Keys are optional and emitted only when present; the recorded vectors in `packages/workflow/contracts/definition/validate.v1.json` replay unchanged (`cargo test -p fgos-workflow --test definition`). |
| Two sources start one lead (the `plans` source already projects a `lead` need for every running plan) | Phase 6's keeper test drives a ready plan through admission and asserts exactly one lead start; an unadmitted ready plan yields none. |
| Cut 1 drops a planner start the old source made | Phase 6 moves the owning proofs of `sources::Discussions` (`packages/supervision/rust/tests/sources.rs`, `standing_order_source.rs` cap interplay) to a seam-driven keeper test, naming them in the commit. |
| Main gains commits after `c9fcea9e4e` that touch these paths | `git fetch && git rebase origin/main` at every phase boundary. |

Rollback: each phase lands as one commit on main; `git revert <commit>` of that phase undoes it, newest first. No
phase touches state outside the worktree before land.

## Outstanding questions

None.
