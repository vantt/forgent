---
contract: plan-v1
title: "Component authority becomes an active architecture gate: one Rust `fgos authority check` judges layering rules at plan review, at land (new edges only) and at release (score), in any project"
status: ready
priority: P1
blockedBy:
  - 261205-0611-stabilize-land-door-gate-and-reads
  - 261205-1653-stabilize-speed-resources-and-flaky-tests
base: aaf6b266ae3f380c38a60362e4e8a8848bd90b69
source:
  - plans/discussions/ds-qboehybkhj-component-authority-active-gate/DISCUSSION.md
  - p-dcht2cwhlm
  - p-kconyfduxm
  - p-glsrogszi7
  - p-yd2a2j6ruy
created: 2026-12-05
footprint:
  - plans/261205-2102-component-authority-active-gate/**
  - packages/component-authority/rust/**
  - packages/component-authority/model/**
  - packages/component-authority/contracts/**
  - apps/fgos/src/wiring/authority.rs
  - apps/fgos/src/wiring/authority_model_dir.rs
  - apps/fgos/src/wiring/mod.rs
  - apps/fgos/src/wiring/portfolio.rs
  - apps/fgos/src/wiring/context_engine/owners.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/tests/authority.rs
  - apps/fgos/tests/authority_check.rs
  - apps/fgos/tests/backlog_add.rs
  - apps/fgos/tests/portfolio_check.rs
  - apps/fgos/tests/session_write_publish.rs
  - apps/fgos/tests/migrate_portfolio.rs
  - apps/fgos/tests/doc_locate.rs
  - packages/supervision/rust/src/land.rs
  - packages/supervision/rust/tests/land.rs
  - packages/host-runtime/contracts/command-routes.json
  - packages/host-runtime/contracts/command-manifest.json
  - src/cli/command-registry.mjs
  - src/report/decision-index.mjs
  - test/report/decision-index.test.mjs
  - core/config-standard/authority.yaml
  - core/config-schema/authority.schema.yaml
  - core/config-standard/land.yaml
  - .fgos/config.yaml
  - scripts/plan-contract-check.mjs
  - test/scripts/plan-contract-check.test.mjs
  - core/skills/_shared/plan-contract.md
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - test/architecture.test.mjs
  - scripts/lib/rust-source.mjs
  - scripts/lib/js-source-lexer.mjs
  - docs/platform/component-authority/spec.md
  - docs/platform/component-boundary.md
  - docs/platform/architecture-map.md
  - changelog.d/**
---

# Component authority becomes an active architecture gate

Answers `plans/discussions/ds-qboehybkhj-component-authority-active-gate/DISCUSSION.md` (settled; decisions D1-D7)
and backlog rows `p-dcht2cwhlm`, `p-kconyfduxm`, `p-glsrogszi7`, `p-yd2a2j6ruy`. Built on the settled shape of step B
(`ds-zfqskcns7j` CAS-D24) and the four owners (CAS-D25).

## Outcome

One Rust command, `fgos authority check`, judges the dependency-edge rules of every declared layering
(`order-downward`, `isolation`, `port-wiring`) and model coverage, with the same code in three places:

- **Plan review** (`--plan`): `scripts/plan-contract-check.mjs` hands it the placement rows of a plan's Authority map;
  a layering value that is invalid or contradicts ring/stack is returned to the planner, and a declared expected edge
  that breaks a rule is returned too (D5).
- **Land** (`--diff <base>`): a gate entry of the land door. An edge the diff adds (present at head, absent at base)
  that breaks any layering rule is refused, also for rules that still carry old violations; old edges on touched files
  are only reported (D1). A new `exceptions` line without a `reason` or without the backlog row that will remove it
  is refused; a valid one passes and the land outcome lists it (D4). No baseline file.
- **Release** (`--all --record`): a whole-repo scan records one measure event in the event store (counts by layering
  and rule, `exceptions` lines, `unchecked` files), says which count went up since the previous measure, and prints the
  worst components with the backlog row that fixes each (D6).

The model directory comes from the project's configuration through one door, so the gate runs in a project other
than fgOS (D7). The duplicate Node layering guards and edge readers in `test/architecture.test.mjs` are deleted in the
same change that switches the land gate on, and the 34 "held" files get their true `hexagon` values (D3).

## Acceptance criteria

1. [core] A Rust test (`cargo test -p fgos-supervision --test land` and `cargo test -p fgos-component-authority`) and
   one real land: a diff that adds a `hexagon`-violating edge is refused with a message naming the rule and the edge,
   while an old violating edge on the same file shows only in the report. The closing report
   (`plans/261205-2102-component-authority-active-gate/reports/`) records at least one real violation refused or
   flagged (doneWhen of `p-dcht2cwhlm`).
2. [core] No baseline file or stored violation list is added: `git diff --stat <base>..HEAD` names none, and the check
   reads only the model and the two trees.
3. [core] A new `exceptions` line in a diff without `reason` or without a backlog row id is refused at land; with both,
   the land passes and its outcome lists the line (D4). Proven in `packages/supervision/rust/tests/land.rs` and the
   check's own tests.
4. [core] The 34 held files carry their true values in `packages/component-authority/model/components.yaml`; the hand
   guards and edge readers in `test/architecture.test.mjs` that duplicate the Rust rules are deleted in the same
   change; `git grep q-rvwbfgqkyh packages/component-authority/model` returns nothing (D3).
5. [core] `node scripts/plan-contract-check.mjs --plan <fixture>` calls `fgos authority check --plan`: an invalid or
   ring/stack-contradicting layering value for new code in the Authority map is returned as an error, and a declared
   expected edge that breaks a rule is returned (D5). Proven in `test/scripts/plan-contract-check.test.mjs`.
6. [core] `fgos authority check --all --record` records one measure event (counts by layering and rule, `exceptions`,
   `unchecked`), reports every count that rose against the previous measure, and prints the worst components with
   their backlog rows; the release check runs it (D6; release entry approved by q-jgsdgjkkjz A).
7. [core] The model directory is read from the project's configuration through one door used by every reader
   (`authority.rs`, `portfolio.rs`, `context_engine/owners.rs`, `decision-index.mjs`); a fixture project other than
   fgOS has authority `active` and `fgos authority check --diff` runs and refuses there (D7). `git grep -n MODEL_DIR`
   returns no second hard-coded copy.
8. [core] `docs/platform/component-authority/spec.md` §4 item 4 states the new rule and the step B paragraph says it
   is built; its decision history records D1 replacing answer q-rvwbfgqkyh A; the `component-authority` row carries the
   aliases "architecture gate" and "layering check", and `fgos authority locate "check and rate the foundation
   architecture"` returns it in the top three.
9. [core] `cargo test --workspace` and `npm test` are green on the integrated tree (`fgos release check --worktree`).

## Non-goals

- The code-splitting rows of Đợt 3 (`p-3kjg52xfaa`, `p-4vrkzdsrop`, `p-fzuhplcgan`, `p-eoxnl7prii`, `p-5tpnkvzorq`):
  separate plans, ordered by this gate's score.
- `p-5bqyx2ukp7` (rendered views at land): plan `261205-0611` phase 9 owns it; this plan relies on its
  `land.regenerate` entry for the rendered views of model changes.
- Đợt 2 truthfulness rows (`p-umgnowaomw`, `p-jue66ckosx`, `p-f5cdjbk5lq`, `p-43k6sgxn66`, `p-5t2dc4k7va`).
- Content guards (door rows, config one-door guards, Work-shaped input, Workflow step literals) and the contract
  one-provider check: they stay in `test/architecture.test.mjs` (CAS-D24 (3)) and keep blocking at land through the
  existing test gate.
- A trend chart in `architecture-map.md`: D6 settles the event, the rise report and the worst list; a rendered trend
  is not part of it.
- Runtime permissions, new rule kinds, a baseline, a Node twin of the check (D2).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `fgos authority check` engine: rule kinds, coverage, base-vs-head edge compare, exceptions rule | `component-authority` | CAS-D24 (1): lives in the crate; survivor: the crate; retired: `test/architecture.test.mjs` layering readers and rules |
| JS, Rust `use` and `Cargo.toml` edge readers in Rust | `component-authority` | survivor: the crate; retired: `extractNodeEdges`, `extractRustEdges`, `extractCargoEdges`, `extractDomainScopeEdges` in `test/architecture.test.mjs` |
| `check` sub-verb of `fgos authority` | `host-surface` | wired beside `locate`, `declare`, `model`, `render` in `apps/fgos/src/wiring/authority.rs` |
| Model directory from project configuration, one leaf door | `component-authority`, `config` | survivor: `model_dir` in a leaf module; retired: `MODEL_DIR` constant, `PROJECT_MODEL_DIR` in `portfolio.rs`, `MODEL_DIR` in `src/report/decision-index.mjs` |
| `{base}` gate placeholder and gate report lines in the land outcome | `supervision` | survivor: `run_gates` and `{tests}`/`{plans}` placeholders; added: one placeholder and one outcome field |
| Plan review calls `check --plan` | `supervision` | survivor: `checkAuthorityMap` in `scripts/plan-contract-check.mjs`; extended, not duplicated |
| Architecture measure event | `event-store` | written through the event-store door the supervision wiring already uses (`apps/fgos/src/wiring/supervision.rs`) |

`fgos authority locate` ranked these rows weakly for sentences about the gate itself (DISCUSSION §3 row 13);
acceptance 8's aliases fix that.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Model directory from project configuration through one door](phase-01-model-dir-from-config.md) | - | packages/component-authority/rust/src/model.rs, packages/component-authority/rust/src/lib.rs, packages/component-authority/rust/src/render.rs, packages/component-authority/rust/src/declare.rs, packages/component-authority/rust/tests/model_checks.rs, apps/fgos/src/wiring/authority.rs, apps/fgos/src/wiring/authority_model_dir.rs, apps/fgos/src/wiring/mod.rs, apps/fgos/src/wiring/portfolio.rs, apps/fgos/src/wiring/context_engine/owners.rs, apps/fgos/tests/authority.rs, apps/fgos/tests/backlog_add.rs, apps/fgos/tests/portfolio_check.rs, apps/fgos/tests/session_write_publish.rs, apps/fgos/tests/migrate_portfolio.rs, apps/fgos/tests/doc_locate.rs, src/report/decision-index.mjs, test/report/decision-index.test.mjs, core/config-standard/authority.yaml, core/config-schema/authority.schema.yaml, .fgos/config.yaml | 1 | ready |
| 2 | [Land gates get the base commit and carry report lines into the outcome](phase-02-land-gate-base-and-report-lines.md) | - | packages/supervision/rust/src/land.rs, packages/supervision/rust/tests/land.rs, apps/fgos/src/wiring/supervision.rs, core/config-standard/land.yaml | 1 | ready |
| 3 | [Edge readers in Rust](phase-03-edge-readers-in-rust.md) | 1 | packages/component-authority/rust/src/lib.rs, packages/component-authority/rust/src/check/, packages/component-authority/rust/tests/check_edges.rs, packages/component-authority/rust/Cargo.toml | 2 | ready |
| 4 | [Rules, exceptions and the check verb](phase-04-rules-and-check-verb.md) | 1, 3 | packages/component-authority/rust/src/check/rules.rs, packages/component-authority/rust/src/check/run.rs, packages/component-authority/rust/src/check/mod.rs, packages/component-authority/rust/tests/check_rules.rs, apps/fgos/src/wiring/authority.rs, apps/fgos/src/routing.rs, apps/fgos/tests/authority_check.rs, packages/host-runtime/contracts/command-routes.json, packages/host-runtime/contracts/command-manifest.json, src/cli/command-registry.mjs | 3 | ready |
| 5 | [Plan review calls check --plan](phase-05-plan-review-calls-check.md) | 4 | scripts/plan-contract-check.mjs, test/scripts/plan-contract-check.test.mjs, core/skills/_shared/plan-contract.md, .agents/skills/_shared/plan-contract.md, plugins/fgOS/skills/_shared/plan-contract.md | 4 | ready |
| 6 | [Release scan records the score](phase-06-release-score-event.md) | 4 | packages/component-authority/rust/src/check/score.rs, packages/component-authority/rust/src/check/mod.rs, packages/component-authority/rust/tests/check_score.rs, apps/fgos/src/wiring/authority.rs, apps/fgos/tests/authority_check.rs, .fgos/config.yaml | 4 | ready |
| 7 | [Switch the land gate on, true values, delete the Node twins, spec](phase-07-switch-on-true-values-spec.md) | 2, 4 | .fgos/config.yaml, packages/component-authority/model/, test/architecture.test.mjs, scripts/lib/rust-source.mjs, scripts/lib/js-source-lexer.mjs, docs/platform/component-authority/spec.md, docs/platform/component-boundary.md, docs/platform/architecture-map.md | 5 | ready |
| 8 | [Integrate, prove a real refusal, gate, close](phase-08-integrate-and-gate.md) | 1, 2, 3, 4, 5, 6, 7 | plans/261205-2102-component-authority-active-gate/reports/, changelog.d/ | 6 | ready |

Waves were checked by hand against plan-contract §4: phase 1 and phase 3 share
`packages/component-authority/rust/src/lib.rs`, so phase 3 waits for phase 1; phases 4 and 6 share
`apps/fgos/src/wiring/authority.rs` and `apps/fgos/tests/authority_check.rs`, so they sit in waves 3 and 4; phases 1, 6
and 7 share `.fgos/config.yaml` and sit in waves 1, 4 and 5. Phase 5 and phase 6 in wave 4 are disjoint. Generated
files (`.agents/skills/**`, `plugins/fgOS/skills/**`, `command-routes.json`, `command-manifest.json`) are rebuilt by
`land.regenerate`, never hand-edited; each is owned by one phase only.

Every piece runs with capability `code:implement`.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| real refusal of a violating probe branch at the land door | fgos land --branch <probe branch> --message "probe: one hexagon-violating edge" | lead |
| full gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

### Cleanup

Standing rule, plus: the probe branch and its worktree of phase 8 are removed by the lead right after the refused land
(nothing landed, so nothing is lost); the refusal text is copied into the closing report first.

### Beyond the rule

| item | question |
|---|---|
| One `land.gates` entry running `fgos authority check --diff {base}` (protected key `land`; phase 7) | q-ibpo55wijp |
| One `release.checks` entry running `fgos authority check --all --record` (protected key `release`; phase 6) | q-jgsdgjkkjz |

### Split

Split by file boundary into parallel phases with one integration phase and one switch-on phase; no staged releases:
the check is report-only until phase 7 adds the gate entry, so every earlier phase lands without changing what a land
refuses, and phase 7 reverts with one revert of its commit.

## Owner questions

- q-jgsdgjkkjz (answered A, 2026-12-05): add one `release.checks` entry running `fgos authority check --all --record`;
  it fails only when the scan or the write cannot run, never on counts. Covers step 4 of phase 6; no other release,
  land or grant change.
- q-ibpo55wijp (answered A, 2026-12-05): block new violations from the diff at the land door; covers the land gate
  entry of phase 7.

## Risks and rollback

| Risk | Proof point (validating / lead) |
|---|---|
| The Rust readers disagree with the Node readers, so counts shift when the Node twin is deleted | Phase 3/4 parity: `check --all --json` counts equal the Node report (`FGOS_LAYERING_REPORT=<path> node --test test/architecture.test.mjs`) on the same tree before phase 7 deletes the Node code; any difference is explained in the phase report |
| True `hexagon` values for the 34 held files make the land gate refuse ordinary changes to those files | D1 blocks only edges a diff adds; phase 7 runs `check --diff` on the last 20 landed commits of main and reports how many would have been refused |
| `{base}` is not the commit the candidate sits on for a paths land | Phase 2 test covers branch and paths lands |
| The release check runs the activated (older) binary, which has no `check` verb on the first release after landing | Phase 6 chooses an argv that runs the working-tree host (`npm run fgos:dev --` or `cargo run`) and proves it in a clean checkout |
| Plan 0611 still changing `land.rs` | `blockedBy` holds the whole plan until 0611 is done |

Rollback: revert the phase 7 commit to switch the gate off (the check stays, report-only); revert the others in
reverse wave order. No state outside git is written except measure events, which are an append-only log and need no
undo.
