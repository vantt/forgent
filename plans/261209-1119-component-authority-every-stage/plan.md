---
contract: plan-v1
title: "Component authority acts at every stage: coding runs locate and check before land, the model matches the code, placement debt is cleared"
status: ready
base: 1b5507f44c6bd41783a3b68234986b59fe5e234e
priority: P1
host: fg-server2-jdp2bv
blockedBy: []
created: 2026-12-09
source:
  - p-m6gudauaug
  - p-umgnowaomw
  - p-jue66ckosx
  - p-gyn72duyeg
  - p-5t2dc4k7va
  - p-3kjg52xfaa
  - p-f5cdjbk5lq
  - plans/reports/handoff-261208-2330-planner-component-authority-everywhere.md
footprint:
  - plans/261209-1119-component-authority-every-stage/**
  - domains/coding/skills/fgos-coding-implement/**
  - domains/coding/skills/fgos-coding-validating/SKILL.md
  - domains/coding/instructions/coding-verification-discipline.md
  - core/skills/_shared/coding-worker-contract.md
  - core/skills/_shared/plan-contract.md
  - core/instructions/design-principles.md
  - packages/component-authority/rust/**
  - packages/component-authority/model/**
  - apps/fgos/tests/authority_check.rs
  - docs/platform/component-authority/spec.md
  - test/architecture.test.mjs
  - plugins/fgOS/skills/terminal/**
  - src/**
  - bin/**
  - scripts/**/*.mjs
  - scripts/event-store/forge-probe.sh
  - test/**/*.mjs
  - .githooks/pre-commit
  - changelog.d/component-authority-coding-check.md
  - changelog.d/component-authority-model-matches-code.md
  - changelog.d/component-authority-door-ledger.md
  - changelog.d/component-authority-util-split.md
  - changelog.d/component-authority-declare-rules.md
---

# Component authority acts at every stage

Source: backlog row `p-m6gudauaug` (owner decision 2026-12-08: groups 1 to 3 in one plan, planner only, `p-peokivdmox`
out) and its handoff `plans/reports/handoff-261208-2330-planner-component-authority-everywhere.md`. The decisions it
applies are settled in `plans/discussions/ds-zfqskcns7j-component-authority-scope-and-levels/DISCUSSION.md` (CAS-D9,
CAS-D10, CAS-D19, CAS-D20, CAS-D22, CAS-D24) and in plan `261205-2102-component-authority-active-gate` (D1, owner
answer q-ibpo55wijp A). The owner did not pass `--yagni`: the full scope of groups 1 to 3 is delivered.

## Outcome

- **Coding.** An agent writing code finds the owning row with `fgos authority locate` before it adds a module and runs
  `fgos authority check --diff <base>` in its worktree before it returns or asks to land, so a layering violation is
  found in minutes, not after a land cycle. The instruction reaches every coding worker through the context engine
  (the coding rule unit), the implement skill and the shared worker contract. The land door running the same check again
  (plan 2102 D1) is split out to plan `261209-1124-land-gate-runs-layering-check`, which waits on one owner question.
- **The model matches the code.** `fgos authority check` reports a component status that contradicts the code, a
  contract consumer with no code edge to its provider, and a door caller entry that no longer matches. The declare door
  applies one written rule for subcomponent versus path exception. Adding a model field follows one written procedure.
- **Placement.** Every file under `src/util/` has its real owner: moved into the owning component's directory with
  every caller, deleted when nothing imports it, or kept with `platform-foundations` when it is a cross-cutting T0
  leaf with no owner at or below its lowest importer. The door check scans `plugins/`, and `rename.sh` asks Identity.
- `design-principles` names `fgos authority check`, not the Node guards plan 2102 deleted.

## Prior art (what existed, what removed it, what this plan reuses)

- **The coding step already half exists.** `domains/coding/skills/fgos-coding-implement/SKILL.md:71` tells the
  implementer to run `authority locate` before adding code (plan 2102). Nothing tells it to run `check --diff`. Reused:
  the locate text stays. Missing: the check step, in the skill, in the rule unit `coding-verification-discipline` (the
  context-engine door every coding worker reads) and in `core/skills/_shared/coding-worker-contract.md`.
- **The land gate was switched on, then held.** Commit `1feceaae4` added `npm run fgos:dev -- authority check --diff
  {base}` to `land.gates`. Commit `f4422d831` (2026-12-07) removed it because the activated release did not yet
  substitute `{base}` and every land was refused; its message says to add it back after the next release. It was never
  added back, so today no land runs the check: the closing report of plan 2102 describes a gate that is off. The
  release activated 2026-12-09 11:10 (`sha256:73f281a4…`) runs `fgos authority check` (`fgos authority --help` from the
  activated host lists `check --diff`). `land` is a `protectedConfigPaths` key
  (`packages/session-host/contracts/head-permissions.v1.json`), so restoring the gate needs the owner's yes
  (q-2afhok23um). It is its own plan, `261209-1124-land-gate-runs-layering-check`, so that question holds nothing here.
- **The owning proof of the coding step exists.** `apps/fgos/tests/authority_check.rs`
  `a_linked_worktree_without_a_fgos_directory_reads_the_configured_model_from_the_main_checkout_and_refuses_a_new_edge`
  runs `fgos authority check --diff HEAD~1` inside a linked worktree (the shape of a coding worktree) and asserts a
  diff adding a violating edge is refused. Per design principle 8 this plan names it as the proof of "a violating diff
  is refused at the coding step" and adds no duplicate.
- **Model checks.** `check_all` and `check_diff` (`packages/component-authority/rust/src/check/run.rs`) already report
  coverage gaps as problems; the model loader refuses `owns-nothing` (`model.rs:539`). The status and consumer checks
  are added beside the coverage check, the same kind of problem, no new mode.
- **Door ledger.** The door guard stays in `test/architecture.test.mjs` (`DOOR_ROOTS` at line 1301, `NAMED_DOOR_DEBT`):
  spec §4 "content guards stay in the test". It already fails a debt entry whose file no longer matches; this plan
  applies the same rule to `allowed` entries and adds `plugins` to the roots.
- **Subcomponent versus path exception.** CAS-D10 (default by component plus path exceptions; mixed components declare
  departures), CAS-D22 and spec §2.1 ("a component that needs many exceptions … plays several roles; splitting is its
  own item"), spec §2.2 ("a component owns something"). No rule says which to use; phase 5 writes it from these.
- **Unknown model field.** Every model struct is `deny_unknown_fields` (`model.rs:38` onward); test
  `an_unknown_field_is_refused` owns that refusal. The plan keeps the strict parser (see decision P3).
- **src/util.** CAS-D19 ranked `platform-foundations` T0/kernel "per file" and asked for a split item (`p-3kjg52xfaa`).
  Measured on base `1b5507f44`: 24 files; `agent-skill-dirs.mjs` has no importer; `format-bytes.mjs` and
  `format-duration.mjs` are imported only by their own tests.

## Decisions taken here (inside the approved goal, reported)

- **P1. Proof of the coding step** is the existing linked-worktree test above; the step itself is instruction text
  read through the context engine, which no test can observe as behaviour. The land gate (plan `261209-1124-land-gate-runs-layering-check`)
  is the mechanical backstop.
- **P2. Subcomponent or path exception (`p-gyn72duyeg`).** The decisions in ds-zfqskcns7j are enough to write the rule,
  so no owner question: *a part becomes a subcomponent (a row with `parent`) when it owns something by name of its own
  (a contract it provides, a door, or its own spec); a part that differs from its component only in a layering value is
  a path exception with a reason; a component whose exceptions span several roles is a split candidate recorded as a
  backlog row, never forced at declare.* The declare door refuses `exception-on-subcomponent-path` (an exception line on
  a path a subcomponent of the same component owns: the two ways at once) and warns `split-candidate` (an exception
  path that holds the `path` of a contract the component provides).
- **P3. Model field in one step (`p-5t2dc4k7va`).** The written two-step order is chosen over a tolerant parser: a
  parser that accepts unknown fields would let an old host read a typo as valid, and fields are added rarely (one in
  three weeks). The procedure goes into the spec and the unknown-field refusal names it.
- **P4. What stays in src/util.** A file moves to the component that owns its job when that component's stack is at or
  below every importer's (otherwise the move adds an upward edge the land check refuses). A cross-cutting T0 leaf with
  no such owner stays with `platform-foundations`, whose `meaning` already names "cross-cutting helpers"; the row keeps
  owning code, so the `owns-nothing` rule holds without moving the L1-L10 decision scope. Expected to stay:
  `slug.mjs`, `normalize-path.mjs`, `unique-tmp-tag.mjs`, `refuse-symlink.mjs`.

## Acceptance criteria

1. [core] A coding agent is told to run `fgos authority locate` before adding a module and `fgos authority check --diff
   <base>` before it returns or asks to land: `rg -n "authority check --diff" domains/coding/skills/fgos-coding-implement/SKILL.md
   domains/coding/instructions/coding-verification-discipline.md core/skills/_shared/coding-worker-contract.md` finds
   each, and `cargo test -p fgos --test authority_check` is green, including the linked-worktree refusal test named
   under Prior art.
2. [core] `fgos authority check` fails a component whose status contradicts its code (`live` with no file under its
   paths and no contract or door; `designed` or `planned` with files under its paths), one test per contradiction in
   `packages/component-authority/rust/src/check/`; `fgos authority check --all --json` reports none on the tree.
3. [core] `fgos authority check` fails a contract consumer with no code edge to its provider (an import, a crate
   dependency or a reference to the contract `path`), one test; the present mismatches are fixed in
   `contracts.yaml`, and any that cannot be are listed with a backlog row in the phase report.
4. [core] `node --test test/architecture.test.mjs` fails a door `allowed` entry whose file is gone or no longer matches
   the door, scans `plugins/`, and passes with every door row; `plugins/fgOS/skills/terminal/rename.sh` reads the session
   id from `fgos identity`, not `FGOS_SESSION_ID`.
5. [core] `docs/platform/component-authority/spec.md` states the subcomponent-or-path-exception rule (decision P2);
   `fgos authority declare` refuses `exception-on-subcomponent-path` and warns `split-candidate`, one test each in
   `declare.rs`; model rows that break the rule are fixed.
6. [core] The spec states the two-step order for a new model field (decision P3) and the unknown-field refusal names it
   (test `an_unknown_field_is_refused` extended).
7. [core] Every file under `src/util/` has exactly one owner: for each moved or deleted file `git grep -nE
   "util/<name>(\.mjs)?['\"]"` finds nothing outside `plans/`, `archive/` and `docs/history/`; the files left are owned by
   `platform-foundations`; `fgos authority check --diff <base>` passes on the phase branch.
8. [core] `core/instructions/design-principles.md` principle 2 names `fgos authority check` and the model, not
   `test/architecture.test.mjs`; the regenerated AGENTS.md block carries the same text.
9. [core] `cargo test --workspace` and `npm test` are green on the integrated tree (`fgos release check --worktree
   <path>`), and `fgos authority check --all --json` shows no rise in any violation count against base.
10. [debt-ok] A `src/util/` file that is refused at every candidate owner and is not a T0 leaf is recorded as named debt
    with a backlog row.

## Non-goals

- `p-peokivdmox` (locate by meaning through pkm), `p-54zqhvv3rd` (agent-harness tier), `p-2lb5zjj7wq` (other projects use
  component authority), `p-43k6sgxn66` (`--approved-by` takes a decision id).
- No new layering, rule kind, check mode, exception store, consumer-exception field or tolerant model parser (RUL104).
- No new component: every ownership change is a `declare --kind component --update` of an existing row.
- No split of `runner` or any other mixed component (CAS-D22 keeps that its own item).
- No change to `packages/git/rust/src/land.rs`, `packages/run-supervisor/rust/src/head_request.rs` or the land door's
  code. Restoring the `land.gates` entry is plan `261209-1124-land-gate-runs-layering-check`.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| coding step runs `authority check --diff` before return or land (skill, rule unit, worker contract text) | coding-domain | survivor: coding-domain; retired: none; extends the locate line of `fgos-coding-implement` |
| status-contradicts-code problem in `check --all` and `check --diff` | component-authority | at: packages/component-authority/rust/src/check/rules.rs |
| consumer-without-edge problem in `check --all` and `check --diff` | component-authority | at: packages/component-authority/rust/src/check/run.rs |
| door `allowed` entry must still match; `plugins` door root | component-authority | survivor: checkDoors in test/architecture.test.mjs; retired: none |
| declare rule: `exception-on-subcomponent-path` refusal, `split-candidate` warning | component-authority | at: packages/component-authority/rust/src/declare.rs |
| unknown-field refusal names the two-step field procedure | component-authority | at: packages/component-authority/rust/src/model.rs |
| `capped-jsonl-log.mjs` moves to observe | observe | survivor: observe; retired: src/util/capped-jsonl-log.mjs; at: src/observe/capped-jsonl-log.mjs |
| `domain-compile.mjs` moves to domain-registry-loader | domain-registry-loader | survivor: domain-registry-loader; retired: src/util/domain-compile.mjs; paths gain src/state/domain-compile.mjs by declare --update |
| `domain-dirs.mjs` moves to convention | convention | survivor: convention; retired: src/util/domain-dirs.mjs; at: src/convention/domain-dirs.mjs |
| `fgos-file-registry.mjs` moves to convention | convention | survivor: convention; retired: src/util/fgos-file-registry.mjs; at: src/convention/fgos-file-registry.mjs |
| `format-lock-duration.mjs` moves to holder-lock | holder-lock | survivor: holder-lock; retired: src/util/format-lock-duration.mjs; at: src/holder-lock/format-lock-duration.mjs |
| `git-paths.mjs` moves to git | git | survivor: git; retired: src/util/git-paths.mjs; at: src/git/git-paths.mjs |
| `host-bin.mjs` moves to process | process | survivor: process; retired: src/util/host-bin.mjs; at: src/native/host-bin.mjs |
| `host-bin-path.mjs` moves to process | process | survivor: process; retired: src/util/host-bin-path.mjs; at: src/native/host-bin-path.mjs |
| `payload-root.mjs` moves to process | process | survivor: process; retired: src/util/payload-root.mjs; at: src/native/payload-root.mjs |
| `spawn-detached-fgos.mjs` moves to process | process | survivor: process; retired: src/util/spawn-detached-fgos.mjs; at: src/native/spawn-detached-fgos.mjs |
| `identity-mint.mjs` moves to identity | identity | survivor: identity; retired: src/util/identity-mint.mjs; at: src/identity/identity-mint.mjs |
| `session-identity.mjs` moves to identity | identity | survivor: identity; retired: src/util/session-identity.mjs; at: src/identity/session-identity.mjs |
| `release-binary-path.mjs` moves to packaging-distribution | packaging-distribution | survivor: packaging-distribution; retired: src/util/release-binary-path.mjs; at: src/setup/release-binary-path.mjs |
| `release-targets.mjs` moves to packaging-distribution | packaging-distribution | survivor: packaging-distribution; retired: src/util/release-targets.mjs; at: src/setup/release-targets.mjs |
| `start-context.mjs` moves to session-host | session-host | survivor: session-host; retired: src/util/start-context.mjs; at: src/session-host/start-context.mjs |
| `store-error.mjs` moves to work-state | work-state | survivor: work-state; retired: src/util/store-error.mjs; at: src/state/store-error.mjs |
| `yaml.mjs` moves to config | config | survivor: config; retired: src/util/yaml.mjs; at: src/config/yaml.mjs |
| `agent-skill-dirs.mjs`, `format-bytes.mjs`, `format-duration.mjs` deleted (no importer but their own tests) | platform-foundations | survivor: none; retired: src/util/agent-skill-dirs.mjs, src/util/format-bytes.mjs, src/util/format-duration.mjs |

The move targets are the planner's reading of owner and stack (decision P4). Phase 4 confirms each with `fgos authority
check --diff` and may pick another existing owner under the same rule; it records the final table in its report.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Coding step runs locate and check --diff](phase-01-coding-step-runs-check.md) | - | domains/coding/skills/fgos-coding-implement/**, domains/coding/skills/fgos-coding-validating/SKILL.md, domains/coding/instructions/coding-verification-discipline.md, core/skills/_shared/coding-worker-contract.md, core/instructions/design-principles.md, changelog.d/component-authority-coding-check.md | 1 | ready |
| 2 | [Status and contract consumers checked against code](phase-02-status-and-consumers-match-code.md) | - | packages/component-authority/rust/src/check/**, packages/component-authority/rust/tests/check_rules.rs, apps/fgos/tests/authority_check.rs, packages/component-authority/model/components.yaml, packages/component-authority/model/contracts.yaml, docs/platform/component-authority/spec.md, changelog.d/component-authority-model-matches-code.md | 1 | ready |
| 3 | [Door ledger matches code and scans plugins](phase-03-door-ledger-and-plugins.md) | - | test/architecture.test.mjs, packages/component-authority/model/doors/**, plugins/fgOS/skills/terminal/**, changelog.d/component-authority-door-ledger.md | 1 | ready |
| 4 | [Split src/util to owning components](phase-04-split-src-util.md) | 2, 3 | src/**, bin/**, scripts/**/*.mjs, scripts/event-store/forge-probe.sh, test/**/*.mjs, .githooks/pre-commit, core/skills/_shared/plan-contract.md, packages/component-authority/model/components.yaml, packages/component-authority/model/doors/**, changelog.d/component-authority-util-split.md | 2 | ready |
| 5 | [Declare door: split rule and field procedure](phase-05-declare-rules.md) | 2, 4 | packages/component-authority/rust/src/declare.rs, packages/component-authority/rust/src/model.rs, packages/component-authority/model/components.yaml, docs/platform/component-authority/spec.md, changelog.d/component-authority-declare-rules.md | 3 | ready |
| 6 | [Integration and close](phase-06-integration.md) | 1, 2, 3, 4, 5 | plans/261209-1119-component-authority-every-stage/** | 4 | ready |

Checked with `node scripts/plan-contract-check.mjs --plan plans/261209-1119-component-authority-every-stage` and
`fgos resource-check --plan` (results under Risks). Phase 4 overlaps phase 1 nowhere (`src/**` versus `domains/` and
`core/`); phase 4 waits for 2 and 3 because it rewrites `components.yaml` and door rows they own; phase 5 waits for 4
for the same file.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| full gate on the integrated tree | fgos release check --worktree <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None. The one item beyond the rule (the protected `land` key) lives in plan `261209-1124-land-gate-runs-layering-check`.

### Split
Parallel pieces by file ownership: three wave-1 phases with disjoint files (skills and rules, the Rust check, the Node
door guard), then the `src/util` move and the declare-door rules serially because both rewrite `components.yaml`; no
staged-release shims, since each change is reversible by reverting its branch before land.

## Owner questions

None. q-2afhok23um belongs to plan `261209-1124-land-gate-runs-layering-check`.

## Risks and rollback

- **The src/util move touches about 250 import sites**, some in files other plans hold (`src/session-host/head-plan.mjs`
  in the umbrella footprint imports `yaml.mjs` and `fgos-file-registry.mjs`; `scripts/event-store/forge-probe.sh` uses
  `host-bin`). The change there is one import line; the lead rebases at land. Overlap with a ready plan is advice
  (`fgos resource-check --portfolio`), not a block.
- **A moved file adds an upward edge.** `check --diff` refuses it at the phase's own verify; the phase picks another
  owner under decision P4 or keeps the leaf with `platform-foundations`.
- **The consumer check finds many mismatches.** Phase 2 measures first in report mode on the tree, fixes model rows,
  and turns the problem on only when the tree is clean (CAS-D23 order).
- **Rollback:** each phase is one branch; before land, drop the branch. After land, `git revert` the phase's land commit.
