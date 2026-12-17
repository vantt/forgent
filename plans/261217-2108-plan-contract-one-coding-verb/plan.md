---
contract: plan-v1
title: "The plan contract check is one coding-pack verb, and a plan that breaks it cannot become ready"
status: draft
priority: P2
blockedBy: []
base: 4c9488729f4fddf177525637d22f6394f258af3b
footprint:
  - plans/261217-2108-plan-contract-one-coding-verb/**
  - domains/coding/pack.yaml
  - domains/coding/rust/Cargo.toml
  - domains/coding/rust/src/lib.rs
  - domains/coding/rust/src/cli.rs
  - domains/coding/rust/src/host.rs
  - domains/coding/rust/src/main.rs
  - domains/coding/rust/src/plan/**
  - domains/coding/rust/tests/all.rs
  - domains/coding/rust/tests/plan_check.rs
  - domains/coding/rust/tests/fixtures/plan/**
  - apps/fgos/src/main.rs
  - apps/fgos/src/help.rs
  - apps/fgos/src/pack_exec.rs
  - apps/fgos/src/wiring/knowledge_views.rs
  - apps/fgos/src/wiring/backlog_host.rs
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/land.rs
  - apps/fgos/tests/all.rs
  - apps/fgos/tests/pack_release.rs
  - apps/fgos/tests/pack_route.rs
  - apps/fgos/tests/backlog_checkpoint.rs
  - apps/fgos/tests/backlog_door_schema.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/supervision/rust/src/portfolio.rs
  - packages/supervision/rust/tests/portfolio.rs
  - packages/work-item/contracts/backlog-door.v1.json
  - packages/host-runtime/contracts/domain-pack.v1.json
  - packages/host-runtime/rust/src/packs.rs
  - packages/host-runtime/rust/tests/packs.rs
  - packages/component-authority/model/components.yaml
  - packages/git/contracts/mutation-census.v1.json
  - scripts/lib/git-one-door-declarations.v1.json
  - docs/platform/supervision/spec.md
  - docs/platform/land/spec.md
  - docs/platform/README.md
  - docs/platform/component-boundary.md
  - docs/platform/architecture-map.md
  - docs/platform/governance.md
  - docs/platform/system-overview/spec.md
  - Cargo.lock
  - changelog.d/261217-2108-plan-check-verb.md
source:
  - p-swtkbr2abm
keepOpen:
  - p-swtkbr2abm
created: 2026-12-17
---

# The plan contract check as one coding-pack verb

Facts, prior art and measurements: [reports/planner-261217-2108-facts.md](reports/planner-261217-2108-facts.md),
re-checked against `4c9488729f` (its last section lists what changed).

## Outcome

- `fgos coding plan check` holds every rule of the plan contract, the fast-lane rules included. Any project that runs
  fgOS can call it; today only this repository has the check, as a Node script.
- `fgos backlog set plan:<dir> --status ready` asks that verb first and refuses a plan that fails. Today nothing
  checks the rules that apply only to `ready`: `ready` is written through the door, and the only caller of the check
  is a commit hook that reads the file while it still says `draft`.
- The fast-lane smallness rule has one Rust copy, in the pack. Core asks the pack instead of keeping its own.
- The land door no longer names a coding config key. The pack's manifest says which key lists its generated files.
- Land runs no new command.

This plan does not delete the Node script. `verify.checks` and the skills may only name a verb the **activated**
release has, so the callers move after a release: that is plan `261217-2109-plan-contract-node-check-retired`, blocked
by this one. The source row stays open (`keepOpen`) until it lands.

## Acceptance criteria

1. [core] `fgos coding plan check` judges named files or directories, the plan files a branch changed (`--diff <base>`)
   or every plan (`--all`), and each rule of the Node check has one Rust proof.
   Check: `cargo test -p fgos-coding --test all plan_check`.
2. [core] The verb and the Node script give the same verdict on every plan under `plans/` and on every shared fixture;
   each difference is listed with its reason. Check: `reports/plan-check-parity.mjs` and its recorded output.
3. [core] `--diff` with no plan file in the change exits 0 and starts no child process.
   Check: the named test in `domains/coding/rust/tests/plan_check.rs`.
4. [core] `backlog set plan:<dir> --status ready` on a plan that fails is refused `plan-contract-failed`, naming the
   errors, and writes no event. A passing plan and a phase address (`plan:<dir>#phase-<id>`) are written as before.
   Check: `cargo test -p fgos --test all pack_release`.
5. [core] `git grep -n fast_lane_not_small -- '*.rs'` finds nothing, and a widen that makes a fast plan too large is
   still refused `fast-lane-not-small`. Check: `cargo test -p fgos --test supervision_verbs supervisor_widen_on_a_fast_plan`
   (`supervision_verbs` is its own test target; under `--test all` the filter matches no test and passes empty).
6. [core] `git grep -n 'verify\.regenerate\.files' -- apps/fgos/src` finds nothing, a generated file both sides changed
   is still no base overlap, and the land starts no pack process. Check: the land case in `pack_release`
   (`cargo test -p fgos --test all pack_release`).
7. [core] No new red against the branch point. Check: the closing gate under Host steps.
8. [core][live-proof: secretary] On the activated release, setting a broken scratch plan `ready` is refused.

## Non-goals

- Deleting `scripts/plan-contract-check.mjs`, its tests and the hook step, or changing `verify.checks`, skills and
  doctrine: the follow-up plan.
- Any new rule, or a changed one. This is a port; a difference found by the parity run is fixed or listed, not designed.
- One shared phase-table reader. The supervisor's reader (`portfolio.rs`) and the check's reader are two today and stay
  two: the pack is tier T7 and may not link `supervision` (T8). The shared fixture portfolio keeps them agreeing.
- Re-checking a plan when the wake door admits it. `ready` was checked, and a later change to the plan file is the
  branch check's job.
- Dropping `cargo fmt --check` from `verify.checks`. The row asks to consider it; three local records are too few.
- The release check's own read of `verify.regenerate.files` (`packages/run-supervisor/rust/src/head_request.rs`) and the
  session host's (`regenerate_files` in `packages/session-host/rust/src/release.rs`). The row names the land door only.
- Other ways a plan reaches `ready` than `backlog set`: a hand-written `status: ready` in `plan.md` that lands and is
  reverse-loaded by `fgos backlog checkpoint` (`checkpoint_load`). See Risks and Ideas for the owner.
- The 22 minute test step: a separate row.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| verb `fgos coding plan check` and the plan contract rules | `coding-pack` | at: domains/coding/rust/src/plan/rules.rs |
| the fast-lane smallness rule | `coding-pack` | at: domains/coding/rust/src/plan/fast_lane.rs; survivor: coding-pack; retired: `fast_lane_not_small` in packages/supervision/rust/src/portfolio.rs |
| refusal `plan-contract-failed` of the backlog door | `work-item` | the door that already writes the status fact |
| manifest key `generatedFiles` | `host-runtime/domain-pack.v1` | an optional key of the existing contract |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The verb and its rules](phase-01-plan-check-verb.md) | - | `domains/coding/pack.yaml`, `domains/coding/rust/Cargo.toml`, `domains/coding/rust/src/lib.rs`, `domains/coding/rust/src/cli.rs`, `domains/coding/rust/src/host.rs`, `domains/coding/rust/src/plan/**`, `domains/coding/rust/tests/all.rs`, `domains/coding/rust/tests/plan_check.rs`, `domains/coding/rust/tests/fixtures/plan/**`, `plans/261217-2108-plan-contract-one-coding-verb/reports/plan-check-parity.mjs`, `Cargo.lock` | 1 | draft |
| 2 | [Ready and widen ask the pack](phase-02-ready-and-widen-ask-the-pack.md) | - | `apps/fgos/src/main.rs`, `apps/fgos/src/pack_exec.rs`, `apps/fgos/src/wiring/knowledge_views.rs`, `apps/fgos/src/wiring/backlog_host.rs`, `apps/fgos/src/wiring/backlog_checkpoint.rs`, `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/all.rs`, `apps/fgos/tests/pack_release.rs`, `apps/fgos/tests/pack_route.rs`, `apps/fgos/tests/backlog_checkpoint.rs`, `apps/fgos/tests/backlog_door_schema.rs`, `apps/fgos/tests/supervision_verbs.rs`, `packages/supervision/rust/src/portfolio.rs`, `packages/supervision/rust/tests/portfolio.rs`, `packages/work-item/contracts/backlog-door.v1.json` | 1 | draft |
| 3 | [The land door asks the pack manifest for the key](phase-03-land-key-from-the-pack.md) | 1, 2 | `domains/coding/pack.yaml`, `packages/host-runtime/contracts/domain-pack.v1.json`, `packages/host-runtime/rust/src/packs.rs`, `packages/host-runtime/rust/tests/packs.rs`, `apps/fgos/src/pack_exec.rs`, `apps/fgos/src/wiring/land.rs`, `apps/fgos/tests/pack_release.rs`, `apps/fgos/tests/pack_route.rs`, `docs/platform/land/spec.md` | 2 | draft |
| 4 | [Integrate, document, land](phase-04-integrate-and-land.md) | 3 | `packages/component-authority/model/components.yaml`, `packages/git/contracts/mutation-census.v1.json`, `scripts/lib/git-one-door-declarations.v1.json`, `docs/platform/supervision/spec.md`, `docs/platform/README.md`, `docs/platform/component-boundary.md`, `docs/platform/architecture-map.md`, `docs/platform/governance.md`, `docs/platform/system-overview/spec.md`, `changelog.d/261217-2108-plan-check-verb.md`, `plans/261217-2108-plan-contract-one-coding-verb/reports/lead-261217-2259-closing-report.md`, `apps/fgos/src/help.rs`, `apps/fgos/src/wiring/backlog_checkpoint.rs`, `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`, `domains/coding/rust/src/cli.rs`, `domains/coding/rust/src/main.rs` | 3 | draft |

Phases 1 and 2 run in parallel worktrees (wave 1): their footprints are disjoint, and phase 2 tests against a stub pack
whose answer the test sets, so it needs only the contract below, not phase 1's code. Phase 3 waits for both: it writes
`pack.yaml` (phase 1 does too) and uses the release-with-a-pack fixture phase 2 creates (`apps/fgos/tests/pack_release.rs`).
Phase 4 integrates on the plan branch. The host calls the verb by the name `coding plan check` in two places (before
`ready`, and when a fast plan is widened); the withdrawn plan `261217-2113-land-plan-guard-reads-declared-plan-models`
relies on that name, those two call sites and the fixture, so keep them as written here.

### The contract the phases share

```
fgos coding plan check <plan dir | plan.md | phase file>... [--as ready] [--json]
fgos coding plan check --diff <base> [--json]
fgos coding plan check --all [--json]
fgos coding plan check <plan dir> --only fast-lane --input - [--json]
```

- `--as ready` (one plan) judges the plan as if its status were `ready`, because the fact lives in the record and the
  file may still say `draft`.
- `--only fast-lane --input -` reads the text of `plan.md` from stdin and judges the fast-lane rules alone. It makes no
  host call, because the backlog checkpoint asks while it holds the work-item write lock.
- JSON data: `{ok, plans: [{dir, legacy, ok, errors: [{code, message}], warnings: [{code, message}]}]}`. Fast-lane
  errors have the code `fast-lane-not-small`.
- Exit: 0 clean, 1 a plan fails, the host's `validation` exit for a usage error.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| verify the committed plan branch | `fgos coding verify --base origin/main` | lead |
| closing gate on the plan's own change | `fgos release check --worktree <plan worktree>` | lead |
| land the plan branch | `fgos land plan-contract-one-coding-verb/plan` | lead |

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

By what a running release can already do: everything here is safe before a release, because nothing calls the new verb
but the code that ships with it. The switch of callers is a second plan because it waits for an activated release, and a
plan never waits for one (D-ADR0086). Reverse path: one revert of the landed merge; no outside state is written.

## Owner questions

None. The follow-up plan asks one.

## Risks and rollback

- **A correct plan is refused at `ready`.** The parity run over every plan is the guard; the refusal names the rule, and
  the plan stays `draft`, so nothing is lost.
- **The ready check is too slow.** A head's call is forwarded with a 60 s limit. Phase 4 measures it; above 10 s the
  slow host read is fixed before landing.
- **A release without the coding pack.** Both callers go on as if no check existed and say so in their answer
  (`planCheck: "not-shipped"`), as `fgos decision-index` already does. Every fgOS release ships the pack.
- **`ready` reached without `backlog set`.** A hand-written `status: ready` in `plan.md` that lands is imported by the
  checkpoint (`checkpoint_load` in `wiring/backlog_checkpoint.rs`, then `set_artifact`), which runs no check
  (`fgos backlog import` takes backlog rows only, not plans). Since `c6619a355a` the checkpoint's ledger path no longer skips a plan file
  whose other changes are tip-landed claim fields (`claim_tip`), so that import is reached more often than when the row
  was filed. This plan does not close that path (see Ideas for the owner); phase 2 must leave `checkpoint_load` and
  its proof `a_base_landed_on_trunk_after_the_last_render_is_not_reverse_loaded_but_a_hand_edit_of_it_is_still_refused`
  (`apps/fgos/tests/backlog_checkpoint.rs`) untouched and green.
- **Rollback:** revert the land. The Node script and its hook step are untouched, so the old check still works.

## Ideas for the owner

Not work of this plan (RUL104: better, not bigger; a feature waits for the owner's choice).

- **Close the reverse-load way to `ready`.** Problem: a hand-written `status: ready` that lands becomes `ready` with
  no plan check (Risks). Evidence: `checkpoint_load` imports a plan's
  `status` field and calls `set_artifact`; `c6619a355a` made that path skip fewer files. Gain: the title's promise
  holds on every door. Shape to choose: the import refuses a plan's move to `ready` and names `backlog set` as the
  door (no host call under the work-item lock), or the checkpoint runs the check first.
