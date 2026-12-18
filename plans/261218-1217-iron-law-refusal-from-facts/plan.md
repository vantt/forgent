---
contract: plan-v1
title: "The Iron Law stops refusing on a flag the caller types for itself: the land no longer refuses, the class stays a high risk for merge consent, and the implement skill carries the quality steps"
status: draft
priority: P1
blockedBy: []
footprint:
  - plans/261218-1217-iron-law-refusal-from-facts/**
  - packages/human-gate/rust/src/risk.rs
  - packages/human-gate/rust/tests/risk.rs
  - packages/land/rust/src/land.rs
  - packages/land/rust/tests/land.rs
  - apps/fgos/src/wiring/human_gate.rs
  - apps/fgos/src/wiring/land.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/tests/supervision_verbs.rs
  - apps/fgos/tests/human_gate_verb.rs
  - apps/fgos/tests/cli_tests.rs
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - .fgos/config.yaml
  - core/config-schema/ironLaw.schema.yaml
  - core/config-schema/riskPaths.schema.yaml
  - core/config-standard/ironLaw.yaml
  - core/config-standard/riskPaths.yaml
  - packages/config/rust/src/**
  - packages/config/rust/tests/**
  - packages/config/contracts/migration.v1.json
  - packages/config/contracts/fixtures/registry-defaults.v1.json
  - packages/config/contracts/fixtures/authoring-source.config.json
  - packages/config/contracts/fixtures/doctor.v1.json
  - packages/config/contracts/fixtures/migrate.v1.json
  - packages/config/contracts/fixtures/repo-differences.v1.json
  - scripts/ci-external-consumer.sh
  - scripts/ci-external-consumer.ps1
  - docs/platform/human-gate/spec.md
  - docs/platform/land/spec.md
  - docs/platform/runner/spec.md
  - docs/platform/runner/subcomponents/h-6979005beaf7/spec.md
  - docs/platform/runner/subcomponents/h-02842f76ffd2/spec.md
  - docs/platform/runner/subcomponents/h-2e032393add1/spec.md
  - docs/platform/runner/decisions/h-36d872fbb0e5.md
  - docs/decisions/index.md
  - docs/knowledge/produce-failing-test-first-proof-for-an-iron-law-gated-diff/**
  - docs/knowledge/why-the-iron-law-evidence-contract-gathers-proof-but-never-a/**
  - docs/knowledge/why-the-iron-law-gate-only-runs-at-the-trunk-merge-boundary/**
  - changelog.d/261218-1217-iron-law-refusal-from-facts.md
  - domains/coding/skills/fgos-coding-implement/**
  - .agents/skills/fgos-coding-implement/**
  - .claude/skills/fgos-coding-implement/**
  - plugins/fgOS/skills/fgos-coding-implement/**
  - core/skills/_shared/coding-worker-contract.md
  - core/skills/_shared/catchup-self-recovery.md
  - .agents/skills/_shared/coding-worker-contract.md
  - .agents/skills/_shared/catchup-self-recovery.md
  - plugins/fgOS/skills/_shared/coding-worker-contract.md
  - plugins/fgOS/skills/_shared/catchup-self-recovery.md
  - docs/reference/coding-worker-contract-shape.md
  - packages/git/contracts/mutation-census.v1.json
  - domains/coding/workflows/deliver.yaml
  - domains/coding/compiled.json
source:
  - p-mi3rofswm7
created: 2026-12-18
---

# The Iron Law stops refusing on a flag the caller types for itself

Mode: standard (one trust boundary removed, no new mechanism; four parallel phases and one integration phase).

## Outcome

`fgos land` no longer refuses `iron-law-unacknowledged`, and `--acknowledge-iron-law` no longer exists. Nothing
clears a gate on the caller's own word any more. The paths of the `iron-law` class stay `risk: high`, so a land that
touches them still meets merge consent exactly as any other high path (and, once plan
`261218-1049-merge-consent-plan-footprint` lands, is granted inside the admitted plan footprint). The `ironLaw` config
section and the `ironLaw` field of a `riskPaths` class are retired through the config door's existing retired-key
list, so a project that still holds them is told by name and keeps working.

Failing-test-first stays doctrine, and the implement skill now carries it as a step with a recorded red and green
line, together with the five other quality steps that last week's closing reports show agents missing (footprint
first, a move proven before it moves, commands run exactly as written, the land's own checks run before hand-back,
raw evidence in the hand-back). The skill gets better, not bigger: the obsolete Iron Law step and its evidence file
leave, and the skill text does not grow.

This is option A of owner question q-wb6tznw64v, answered A (owner, chat 2026-12-18 14:32; recorded on
q-wb6tznw64v). The owner also asked, in the same chat, to upgrade the implement skill so code quality gets better
now that the gate is gone; phase 4 is that upgrade.

## Facts this plan rests on

Refreshed at `1f5c1277a6` (origin/main) on 2026-12-18, re-checked at `073e5d617a`; first read at `c0d3ec1f4f`. Since then 16 commits landed; of
this plan's paths only `apps/fgos/tests/supervision_verbs.rs` (the wake test, not the land consent test) and
`packages/git/contracts/mutation-census.v1.json` (regenerated) changed.

| Fact | Evidence |
|---|---|
| The Iron Law verdict reads the caller's word first, then `ironLaw.level` (`ask` by default). Nothing checks that a failing test came first. | `packages/human-gate/rust/src/risk.rs:59-71` (`iron_law`); `apps/fgos/src/wiring/human_gate.rs:817-870` (`iron_law_level`, `land_consent`) |
| The refusal tells the agent to re-run with the flag, so the flag is the only way through. | `apps/fgos/src/wiring/human_gate.rs:852-858` (`IronLaw::Refused` arm) |
| The flag is parsed in one place and carried to the consent port. | `apps/fgos/src/wiring/land.rs:132`, `:297`, unit test `:720-727`; `packages/land/rust/src/land.rs:62`, `:283-284`, `:1215`; `apps/fgos/src/routing.rs:1540-1543` |
| Since the land gained the Iron Law (`956461cba6`, 2026-12-15), 19 of 204 first-parent commits met the class; 17 carried a test of the same crate; the 2 that did not are a doc line and a move to another crate. Plan 261218-0042 met it again today and needed owner answer q-vbkeomroqe to pass. | `reports/measure-261218-1217-iron-law-before.md`; `plans/261218-0042-authority-violations-to-zero/plan.md:124-130` |
| The `iron-law` class is `risk: high`, so merge consent already asks on every path it holds, independently of the Iron Law. | `.fgos/config.yaml:506-580` `riskPaths.classes.iron-law`; `packages/human-gate/rust/src/decide.rs` |
| The closing gate proves no new red against the branch point with the plan's own and the affected tests. | `core/instructions/ready-plan-runs-unattended.md` (Done means others can rely on it, D-ADR0086) |
| The standard config set has no `ironLaw: true` class; only a project that declared one meets the refusal. | `core/config-standard/riskPaths.yaml`; `docs/platform/human-gate/spec.md` section 6 |
| The config door already retires keys: `packages/config/contracts/migration.v1.json` `retired` lists paths; `fgos config check` and doctor name a file key under one `config-unknown-key` with detail `retired` (warn, never a refusal), and `fgos config migrate` drops it. Prior art: the `land` section was retired this way in `700f1af7b7` (plan 261215-1220). The matcher is an exact path prefix with no wildcard, so a field under every class name (`riskPaths.classes.<name>.ironLaw`) needs one `*` key segment in that matcher. | `packages/config/rust/src/migrate.rs:188-195`, `:226-235`; `packages/config/rust/src/doctor.rs:371-376`; `packages/config/contracts/doctor-rows.v1.json` (`config-unknown-key`, fix `null`) |
| The external-consumer CI proof reads `ironLaw.level` as "a key the previous release wrote" and fails when the candidate's effective config lacks it. It is a live consumer the first draft missed. | `scripts/ci-external-consumer.sh:435-448`; `scripts/ci-external-consumer.ps1:404` |
| Three runner specs besides the rules spec state the Iron Law as current: the entity row 10 and the subcomponent note. The runner operations doc and `h-ce5b9771a26a` describe the deleted `approve` verb and stay history. `RUL34` in `docs/platform/work-state/spec.md` is a different rule with the same number. | `docs/platform/runner/spec.md:97`; `docs/platform/runner/subcomponents/h-02842f76ffd2/spec.md:40`; `docs/platform/runner/subcomponents/h-2e032393add1/spec.md:37`; `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md:63-68` |
| `docs/platform/config/spec.md` never names the Iron Law (its only hits are the word "environment"); it leaves the footprint. | `rg -n "ironLaw\|Iron Law" docs/platform/config/spec.md` |
| The crates `fgos-human-gate`, `fgos-config` and `fgos` set `autotests = false` and load most test files as modules of one `all` target: `--test risk`, `--test human_gate_verb` and `--test cli_tests` do not exist. The first draft named all three. | `packages/human-gate/rust/Cargo.toml`, `packages/human-gate/rust/tests/all.rs`; `apps/fgos/Cargo.toml`, `apps/fgos/tests/all.rs:16,34` |
| `packages/git/contracts/mutation-census.v1.json` hashes source files of phases 1, 2 and 4 and is rewritten by `verify.regenerate.run`; the skill renders under `.agents/`, `.claude/` and `plugins/` are too. | `.fgos/config.yaml` `verify.regenerate` (`run`, `files`) |
| The implement skill's Step 4 and `references/verify-commit-and-iron-law.md` exist only to back the flag with `iron-law-evidence.md`. | `domains/coding/skills/fgos-coding-implement/SKILL.md` Step 4, Red flags; `references/verify-commit-and-iron-law.md` |
| Recurring quality failures in the 21 closing reports of 2026-12-11 to 2026-12-18 (footprint misses in 8 plans, missed siblings of a new name in 6 cases, wrong or vacuous verify targets in 5, worker claims that did not hold in 4, land checks missed until land in 7, environment red classified by hand in about 14). | `reports/evidence-261218-1530-implement-quality-failures.md` |
| Prior art: the keyword Iron Law (`src/evolve/iron-law.mjs`, `classifyIronLaw`) was retired by D-ADR0091 (keywords leave every gate); its module list moved verbatim into the `iron-law` class (plan 261030-1029 phase 7). | `.fgos/config.yaml` `@fgos:why` lines; `docs/explanation/gate-bypass-keyword-floor-false-positives.md` |

## Decisions this plan takes

- **D1. The refusal goes; the class stays high.** A gate that a caller clears by typing a flag protects nothing and
  costs a refused land and a retry (row p-mi3rofswm7; owner answer A on q-wb6tznw64v). The path class is kept: its
  risk still drives merge consent, which an agent cannot grant itself (human-gate spec section 7).
- **D2. No replacement proof at the land.** Options B (red-then-green replay) and C (test file in the diff) were not
  chosen by the owner.
- **D3. The two config keys retire through the existing retired-key list, in the same change (L10).** `ironLaw` and
  `riskPaths.classes.*.ironLaw` become rows of `migration.v1.json` `retired`; the matcher learns one `*` key segment,
  used by both the doctor finding and `config migrate`. The finding stays `config-unknown-key` `retired` (warn) and
  the row's reason names `fgos config unset <path>`; no new doctor fix is added. Refreshed from the first draft, which
  promised a doctor fix: the `land` retirement shows the door works without one, and a new fix would touch the
  doctor registry contract, its spec and a how-to (RUL104). The schema and standard files drop the keys; no reader
  is left.
- **D4. Failing-test-first stays doctrine, not a gate, and the implement skill makes it a recorded step.** Step 4 of
  the skill (classify the diff, write `iron-law-evidence.md` to back the flag) retires with the flag. In its place
  the hand-back note carries the failing line before the change and the passing line after it, so the proof the
  evidence file gathered is still written, for every item, without a gate reading it.
- **D5. A decision record supersedes runner RUL34, RUL37 (its Iron Law half) and RUL64**, minted with
  `fgos identity mint d-adr` in phase 3 and written into the runner decision history, never by editing those rules in
  place (platform laws: change supersedes).
- **D6. The skill upgrade adds steps to the existing flow and removes more than it adds.** Each new step cites its
  evidence in `reports/evidence-261218-1530-implement-quality-failures.md`; no new verb, gate, file kind or check.
  The skill keeps four flow steps (Orient, Implement, Verify, Hand back); `SKILL.md` and its references together do
  not grow past their 402 lines at `1f5c1277a6`.

## Acceptance criteria

1. [core] A land whose diff changes a path of a class that a config once marked `ironLaw: true` is never refused
   `iron-law-unacknowledged`; the risk crate has no Iron Law verdict, `Risk`, `Match` and `PathClass` carry no
   `iron_law`, and `LandCommand` carries no `acknowledge_iron_law`. Proof: `cargo test -p fgos-human-gate --test all
   risk::`, `cargo test -p fgos-land --test land`, and `cargo test -p fgos --test supervision_verbs
   a_land_onto_the_trunk` (the land consent wiring test, rewritten to assert the land goes on to merge consent), each
   with more than 0 tests passed.
2. [core] `fgos land feature --acknowledge-iron-law` is refused as an unknown flag by the host's argv gate, and the
   command manifest and route contracts no longer list it. Proof: `cargo test -p fgos --bin fgos routing::` and
   `node --test test/rust-host/command-routes.test.mjs`, more than 0 passed; `rg -n "acknowledge-iron-law"
   packages/host-runtime/contracts` prints nothing.
3. [core] A project config that still holds `ironLaw.level` or a class field `ironLaw` is named
   `config-unknown-key` `retired` by `fgos config check` and `fgos doctor` (a warning, never a refusal), and
   `fgos config migrate` drops both from a legacy JSON file; the retired rows' reason names the verb that removes them
   from a YAML file; the schema and standard files no longer define them; the external-consumer upgrade proof reads a
   key the candidate still describes. Proof: `cargo test -p fgos-config --test all golden_doctor` and
   `cargo test -p fgos-config --test all golden_migrate` (the cases that own the retired rows, more than 0 passed);
   `rg -n "ironLaw" core/config-schema core/config-standard .fgos/config.yaml
   packages/config/contracts/fixtures/registry-defaults.v1.json
   packages/config/contracts/fixtures/authoring-source.config.json scripts/ci-external-consumer.sh
   scripts/ci-external-consumer.ps1` prints nothing.
4. [core] `docs/platform/human-gate/spec.md`, `docs/platform/land/spec.md` and the runner specs state D1 to D5 under a
   minted decision id; the three Iron Law knowledge notes carry a current-state banner; one `changelog.d/` fragment
   names the user-visible change. Proof: `fgos decision-index` leaves no diff; `rg -n "acknowledge-iron-law"
   docs/platform/human-gate docs/platform/land docs/platform/runner/spec.md
   docs/platform/runner/subcomponents/h-6979005beaf7` prints nothing; `fgos doc locate "Iron Law land refusal"`
   returns the human-gate spec.
5. [core] The implement skill teaches the six quality steps and no longer the flag or its evidence file, and it did
   not grow. Each new step cites its finding in `reports/evidence-261218-1530-implement-quality-failures.md`. Proof,
   in the plan worktree: `rg -n -i "iron.law" domains/coding/skills/fgos-coding-implement
   core/skills/_shared/coding-worker-contract.md core/skills/_shared/catchup-self-recovery.md` prints nothing;
   `rg -c "^\*\*(Footprint first|Failing test first|A move proves before it moves|Siblings of a new name|Commands as
   written|What the land runs)\.\*\*" domains/coding/skills/fgos-coding-implement/SKILL.md` prints 6; `rg -n "^###
   Step" domains/coding/skills/fgos-coding-implement/SKILL.md` prints exactly Orient, Implement, Verify, Hand back;
   `cat domains/coding/skills/fgos-coding-implement/SKILL.md
   domains/coding/skills/fgos-coding-implement/references/*.md | wc -l` prints at most 402; `npm run build:skills`
   then `git status --porcelain .agents .claude plugins` prints nothing.
6. [core][live-proof: supervisor] On the activated release, over the next 80 first-parent commits, the share that
   meets the former `iron-law` class and the share refused for it (expected 0) are measured with the method of
   `reports/measure-261218-1217-iron-law-before.md`, and the hand-back notes of the plans that close in that window
   are read for the red and green lines of D4; both are recorded beside the measure.

## Non-goals

- No change to merge consent, its risk classes or their risk (plan 261218-1049-merge-consent-plan-footprint owns
  that; this plan only removes the refusal that runs before it).
- No red-then-green proof, test-presence rule or case table (options B and C).
- No new doctor fix for retired keys (D3), and no change to the doctor registry contract.
- No new skill, verb, gate or check in the skill upgrade (D6). The known linked-worktree `AGENTS.md` regenerate bug
  (`p-aho4qjp3fl`) and the known flakes (`p-gh6ihriifc`) are named by the skill, not fixed here.
- No rewrite of history: `docs/explanation/`, `docs/history/`, `archive/`, the runner operations doc and
  `h-ce5b9771a26a` (both describe the deleted `approve`), `docs/platform/platform-foundations.md` (D-ADR0035
  narrative), the `G-234` rows of `docs/platform/git/spec.md`, `docs/enduser-docs-index.json`,
  `scripts/check-decision-citation-drift.baseline.json` and the recorded fixture
  `packages/workflow/contracts/propose/propose.v1.json` keep their Iron Law mentions.
- No change to `fgos gate risk` beyond dropping its `ironLaw` output field.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The land consent asks merge consent only; the Iron Law verdict and the acknowledge switch are deleted | land | survivor: merge_consent; retired: packages/human-gate/rust/src/risk.rs (`iron_law`, `IronLaw`), `--acknowledge-iron-law` in apps/fgos/src/wiring/land.rs |
| The risk of a set of paths carries no Iron Law mark | human-gate | survivor: risk_of; retired: the `iron_law` fields of `Risk`, `Match`, `PathClass` |
| `ironLaw` and `riskPaths.classes.*.ironLaw` are retired keys; the retired matcher takes one `*` key segment | config | extends the existing retired list (`migration.v1.json`, `retired_paths`); retired: core/config-schema/ironLaw.schema.yaml, core/config-standard/ironLaw.yaml |
| The implement skill drops the Iron Law classification and carries six quality steps in its existing flow | coding-domain | survivor: fgos-coding-implement Steps 1 to 3 and Hand back; retired: Step 4 and references/verify-commit-and-iron-law.md (renamed references/verify-and-commit.md) |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The land and the risk crate drop the Iron Law verdict and its flag](phase-01-land-drops-iron-law.md) | - | packages/human-gate/rust/src/risk.rs, packages/human-gate/rust/tests/risk.rs, packages/land/rust/src/land.rs, packages/land/rust/tests/land.rs, apps/fgos/src/wiring/human_gate.rs, apps/fgos/src/wiring/land.rs, apps/fgos/src/routing.rs, apps/fgos/tests/supervision_verbs.rs, apps/fgos/tests/human_gate_verb.rs, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json | 1 | draft |
| 2 | [The config retires the ironLaw section and class field](phase-02-config-retires-iron-law-keys.md) | - | .fgos/config.yaml, core/config-schema/ironLaw.schema.yaml, core/config-schema/riskPaths.schema.yaml, core/config-standard/ironLaw.yaml, core/config-standard/riskPaths.yaml, packages/config/rust/src/**, packages/config/rust/tests/**, packages/config/contracts/migration.v1.json, packages/config/contracts/fixtures/registry-defaults.v1.json, packages/config/contracts/fixtures/authoring-source.config.json, packages/config/contracts/fixtures/doctor.v1.json, apps/fgos/tests/cli_tests.rs, scripts/ci-external-consumer.sh, scripts/ci-external-consumer.ps1 | 1 | draft |
| 3 | [Specs, decision and changelog say the refusal is gone](phase-03-specs-decision-changelog.md) | - | docs/platform/human-gate/spec.md, docs/platform/land/spec.md, docs/platform/runner/spec.md, docs/platform/runner/subcomponents/h-6979005beaf7/spec.md, docs/platform/runner/subcomponents/h-02842f76ffd2/spec.md, docs/platform/runner/subcomponents/h-2e032393add1/spec.md, docs/platform/runner/decisions/h-36d872fbb0e5.md, docs/decisions/index.md, docs/knowledge/produce-failing-test-first-proof-for-an-iron-law-gated-diff/**, docs/knowledge/why-the-iron-law-evidence-contract-gathers-proof-but-never-a/**, docs/knowledge/why-the-iron-law-gate-only-runs-at-the-trunk-merge-boundary/**, changelog.d/261218-1217-iron-law-refusal-from-facts.md | 1 | draft |
| 4 | [The implement skill drops the Iron Law step and carries the quality steps](phase-04-implement-skill-quality-steps.md) | - | domains/coding/skills/fgos-coding-implement/**, .agents/skills/fgos-coding-implement/**, .claude/skills/fgos-coding-implement/**, plugins/fgOS/skills/fgos-coding-implement/**, core/skills/_shared/coding-worker-contract.md, core/skills/_shared/catchup-self-recovery.md, .agents/skills/_shared/coding-worker-contract.md, .agents/skills/_shared/catchup-self-recovery.md, plugins/fgOS/skills/_shared/coding-worker-contract.md, plugins/fgOS/skills/_shared/catchup-self-recovery.md, docs/reference/coding-worker-contract-shape.md | 1 | draft |
| 5 | [Integration: the combined tree passes the closing gate](phase-05-integration.md) | 1, 2, 3, 4 | packages/git/contracts/mutation-census.v1.json, plans/261218-1217-iron-law-refusal-from-facts/reports/, domains/coding/workflows/deliver.yaml, domains/coding/compiled.json | 2 | draft |

The four wave-1 phases share no file. Phase 1 drops `ironLaw: true` from the test configs it owns so they stay
valid once phase 2 removes the field from the schema; phase 2 never reads the Rust fields phase 1 deletes (serde
ignores an unknown class field), so each phase passes alone and together. Phase 3 cites the decision id it mints;
phase 4 cites no decision id, so it needs nothing from phase 3. The mutation census is a regenerated file that
phases 1, 2 and 4 all change: a phase may regenerate it in its own branch to pass its own checks, but on a merge
conflict the lead takes the plan branch's copy, and phase 5 regenerates it once on the combined tree. Checked with
`fgos resource-check --plan` and `fgos coding plan check`.

Footprint overlap with other work (advice, met at land):
- `apps/fgos/src/wiring/human_gate.rs`, `apps/fgos/src/wiring/land.rs`, `apps/fgos/tests/supervision_verbs.rs`,
  `docs/platform/human-gate/spec.md` and `docs/platform/land/spec.md` with `261218-1049-merge-consent-plan-footprint`
  (draft, behind `261218-1049-questions-gate-answer-boundary`). Whichever lands second refreshes against the other;
  this plan deletes a block that one keeps unchanged (its D4), so the conflict is textual.
- `apps/fgos/src/routing.rs`: OSP phase 14 landed on main while this plan was refreshed (`2cff766ed6`, route tests
  added); phase 1 starts from it and touches only the land argv test in the `tests` module (`:1540-1543`).
- `apps/fgos/tests/supervision_verbs.rs` changed on main today (`c2f53aece8`, the wake test); the land consent test
  at `:1751` did not.
- None of this plan's own paths is in the `iron-law` class, so its land does not meet the refusal it removes. Once
  it lands, no later plan needs an answer like q-vbkeomroqe.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| mint the superseding decision id | fgos identity mint d-adr --json | lead |
| closing gate on the plan's own change | fgos release check --worktree <plan worktree> | lead |
| land the plan branch | fgos land iron-law-refusal-from-facts/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| Removing a trust-boundary refusal (the Iron Law at `fgos land`) and superseding runner RUL34, RUL37 and RUL64 | q-wb6tznw64v (answered A: owner, chat 2026-12-18 14:32; recorded on q-wb6tznw64v) |

### Split
Four parallel phases by layer boundary (land and risk code, config, specs, skill) plus one integration phase. One
step, not a staged release: the change only deletes a refusal and two config keys, a config that still holds them is
warned and keeps working, and the reverse path is one revert of the plan branch's land, which touches no state
outside the tree.

## Owner questions

- q-wb6tznw64v: Iron Law at fgos land is cleared by a self-typed flag: drop the refusal, or require a recorded
  red-then-green proof? Answered A (owner, chat 2026-12-18 14:32; recorded on q-wb6tznw64v).

## Risks and rollback

| Risk | Proof point at validating |
|---|---|
| A config that still holds `ironLaw` is refused by the new schema (a class is `additionalProperties: false`) instead of warned. | Phase 2's golden case: a file with both keys reads, `fgos config check` names `config-unknown-key` `retired` and exits 0. |
| `fgos config unset` refuses a path no schema describes. | Phase 2 step 1 tries it; if it refuses, the retired rows' reason names the edit that removes the key, and the closing report records the refusal as a debt row for the config door (criterion 3 does not depend on `unset`). |
| The CI upgrade proof fails on the next release because the previous release's key is gone. | Phase 2 switches it to a key the candidate still describes; the closing report names the next release run as its live check. |
| An agent reads the removed refusal as licence to skip the failing test first. | D4: the skill makes the red and green lines part of every hand-back; measured in criterion 6. |
| The skill upgrade grows the skill or adds a gate in prose. | Criterion 5's line budget and anchor count. |
| Text conflict with the merge-consent plan in `human_gate.rs` and `land.rs`. | Whichever lands second refreshes; the closing gate re-runs on the combined tree. |

Rollback: revert the plan branch's land commit. No event or data migrates; a config already stripped of `ironLaw`
falls back to `ironLaw.level` unset, which the reverted code reads as `ask`, the default.
