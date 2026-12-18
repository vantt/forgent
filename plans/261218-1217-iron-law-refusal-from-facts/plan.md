---
contract: plan-v1
title: "The Iron Law stops refusing on a flag the caller types for itself: the land no longer refuses, the class stays a high risk for merge consent"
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
  - packages/config/contracts/doctor-rows.v1.json
  - packages/config/contracts/fixtures/registry-defaults.v1.json
  - packages/config/contracts/fixtures/authoring-source.config.json
  - docs/platform/human-gate/spec.md
  - docs/platform/land/spec.md
  - docs/platform/config/spec.md
  - docs/platform/runner/subcomponents/h-6979005beaf7/spec.md
  - docs/platform/runner/decisions/h-36d872fbb0e5.md
  - docs/decisions/index.md
  - docs/knowledge/produce-failing-test-first-proof-for-an-iron-law-gated-diff/**
  - docs/knowledge/why-the-iron-law-evidence-contract-gathers-proof-but-never-a/**
  - docs/knowledge/why-the-iron-law-gate-only-runs-at-the-trunk-merge-boundary/**
  - domains/coding/skills/fgos-coding-implement/**
  - .agents/skills/fgos-coding-implement/**
  - plugins/fgOS/skills/fgos-coding-implement/**
  - packages/git/contracts/mutation-census.v1.json
  - changelog.d/261218-1217-iron-law-refusal-from-facts.md
source:
  - p-mi3rofswm7
created: 2026-12-18
---

# The Iron Law stops refusing on a flag the caller types for itself

Mode: standard (one trust boundary removed, no new mechanism; three parallel phases and one integration phase).

## Outcome

`fgos land` no longer refuses `iron-law-unacknowledged`, and `--acknowledge-iron-law` no longer exists. Nothing
clears a gate on the caller's own word any more. The paths of the `iron-law` class stay `risk: high`, so a land that
touches them still meets merge consent exactly as any other high path (and, once plan
`261218-1049-merge-consent-plan-footprint` lands, is granted inside the admitted plan footprint). Failing-test-first
stays the coding doctrine the implement skill teaches and the closing gate's affected tests check; it is no longer a
land refusal. The `ironLaw` config section and the `ironLaw` field of a `riskPaths` class are retired through the
config door's retired-key path, so a project that still holds them is told and repaired, never broken.

This is option A of owner question q-wb6tznw64v. If the owner picks B (a red-then-green proof the closing gate
records and the land reads), this plan is rewritten before `ready`; nothing here is built until the answer.

## Facts this plan rests on

Read at `c0d3ec1f4f` (main) on 2026-12-18.

| Fact | Evidence |
|---|---|
| The Iron Law verdict reads the caller's word first, then `ironLaw.level` (`ask` by default). Nothing checks that a failing test came first. | `packages/human-gate/rust/src/risk.rs` (`iron_law`); `apps/fgos/src/wiring/human_gate.rs` (`land_consent`) |
| The refusal tells the agent to re-run with the flag, so the flag is the only way through. | `apps/fgos/src/wiring/human_gate.rs` (`IronLaw::Refused` arm) |
| The land records neither refusal nor acknowledgement: both go to stderr only. | same; `docs/platform/human-gate/spec.md` decision history 2026-12-15 |
| Since the land gained the Iron Law (`956461cba6`, 2026-12-15), 19 of 204 first-parent commits met the class; 17 carried a test of the same crate; the 2 that did not are a doc line and a move to another crate. | `reports/measure-261218-1217-iron-law-before.md` |
| The `iron-law` class is `risk: high`, so merge consent already asks on every path it holds, independently of the Iron Law. | `.fgos/config.yaml` `riskPaths.classes.iron-law`; `packages/human-gate/rust/src/decide.rs` |
| The closing gate proves no new red against the branch point with the plan's own and the affected tests. | `core/instructions/ready-plan-runs-unattended.md` (Done means others can rely on it, D-ADR0086) |
| The standard config set has no `ironLaw: true` class; only a project that declared one meets the refusal. | `core/config-standard/riskPaths.yaml`; `docs/platform/human-gate/spec.md` section 6 |
| A `riskPaths` class is `additionalProperties: false`, so deleting `ironLaw` from the schema alone would refuse every config that still holds it. | `core/config-schema/riskPaths.schema.yaml` |
| The config door already retires keys with a doctor row and a fix (`config-key-retired`, `config-capability-taste-moved`). | `packages/config/rust/src/doctor.rs`, `repair.rs`; `packages/config/contracts/doctor-rows.v1.json`; `docs/platform/config/spec.md` |
| Prior art: the keyword Iron Law (`src/evolve/iron-law.mjs`, `classifyIronLaw`) was retired by D-ADR0091 (keywords leave every gate); its module list moved verbatim into the `iron-law` class (plan 261030-1029 phase 7). The 83.6 percent false-trigger figure belongs to that keyword mechanism. | `.fgos/config.yaml` `@fgos:why` lines; `docs/explanation/gate-bypass-keyword-floor-false-positives.md` |

## Decisions this plan takes

- **D1. The refusal goes; the class stays high.** A gate that a caller clears by typing a flag protects nothing and
  costs a refused land and a retry (row p-mi3rofswm7; owner statement 2026-12-18). The path class is kept, renamed in
  meaning only: its risk still drives merge consent, which an agent cannot grant itself (human-gate spec section 7).
- **D2. No replacement proof at the land.** A "test file in the diff" rule (option C) is deterministic but gameable
  and would have refused exactly the two lands where no test was due. A red-then-green replay (option B) is real
  proof but adds a build at the branch point to every closing gate on the execution crates and refuses move-only
  refactors; it is a new mechanism, which RUL104 leaves to the owner's pick. The plan does A and lists B as the
  owner's alternative.
- **D3. The two config keys retire through the config door, in the same change (L10).** One doctor row reports
  `ironLaw` (the section) and `riskPaths.classes.<name>.ironLaw` (the field), and its fix removes them; the schema
  and standard files drop them. No reader is left.
- **D4. Failing-test-first stays doctrine, not a gate.** The implement skill keeps "write the failing test first";
  its Step 4 (classify the diff, write `iron-law-evidence.md` to back the flag) retires with the flag, because that
  file existed only to justify the acknowledgement.
- **D5. A decision record supersedes runner RUL34, RUL37 (its Iron Law half) and RUL64**, minted with
  `fgos identity mint d-adr` in phase 3 and written into the runner decision history, never by editing those rules in
  place (platform laws: change supersedes).

## Acceptance criteria

1. [core] A land whose diff changes a path of a class that a config once marked `ironLaw: true` is never refused
   `iron-law-unacknowledged`; the risk crate has no Iron Law verdict, `Risk`, `Match` and `PathClass` carry no
   `iron_law`, and `LandCommand` carries no `acknowledge_iron_law`. Proof: `cargo test -p fgos-human-gate --test
   risk`, `cargo test -p fgos-land --test land`, and the land consent wiring test in
   `apps/fgos/tests/supervision_verbs.rs` (`cargo test -p fgos --test supervision_verbs`), rewritten to assert the
   land goes on to merge consent.
2. [core] `fgos land feature --acknowledge-iron-law` is refused as an unknown flag by the host's argv gate, and the
   command manifest and route contracts no longer list it. Proof: `cargo test -p fgos routing`; `node --test
   test/rust-host/command-routes.test.mjs`; `rg -n "acknowledge-iron-law" packages/host-runtime/contracts` prints
   nothing.
3. [core] A project config that still holds `ironLaw.level` or a class field `ironLaw` is reported by
   `fgos doctor` with the retired-key row, and `fgos doctor --fix` removes both and leaves a config that
   `fgos config check` accepts; the schema and standard files no longer define them. Proof: the config crate's
   doctor and repair tests (`cargo test -p fgos-config`); `rg -n "ironLaw" core/config-schema core/config-standard
   .fgos/config.yaml` prints nothing.
4. [core] `docs/platform/human-gate/spec.md`, `docs/platform/land/spec.md`, `docs/platform/config/spec.md` and the
   runner rules state D1 to D5 under a minted decision id; the implement skill source no longer teaches the flag or
   the evidence file, and its renders are regenerated; the three Iron Law knowledge notes carry a current-state banner;
   one `changelog.d/` fragment names the user-visible change. Proof: `npm run build:skills` leaves no diff;
   `fgos decision-index` leaves no diff; `rg -n "acknowledge-iron-law" domains core .agents plugins` prints nothing.
5. [core][live-proof: supervisor] On the activated release, over the next 80 first-parent commits, the share that
   meets the former `iron-law` class and the share refused for it (expected 0) are measured with the method of
   `reports/measure-261218-1217-iron-law-before.md` and recorded beside it.

## Non-goals

- No change to merge consent, its risk classes or their risk (plan 261218-1049-merge-consent-plan-footprint owns
  that; this plan only removes the refusal that runs before it).
- No red-then-green proof, test-presence rule or case table (options B and C; row p-i3g5mef3w7's case table was not
  chosen by the owner in q-jzlvzktpfh).
- No rewrite of history docs under `docs/explanation/` and `docs/history/` that mention the flag: they describe what
  happened then.
- No change to `fgos gate risk` beyond dropping its `ironLaw` output field.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The land consent asks merge consent only; the Iron Law verdict and the acknowledge switch are deleted | land | survivor: merge_consent; retired: packages/human-gate/rust/src/risk.rs (`iron_law`, `IronLaw`), `--acknowledge-iron-law` in apps/fgos/src/wiring/land.rs |
| The risk of a set of paths carries no Iron Law mark | human-gate | survivor: risk_of; retired: the `iron_law` fields of `Risk`, `Match`, `PathClass` |
| The `ironLaw` section and the class field `ironLaw` are retired keys with a doctor row and fix | config | extends the existing retired-key door (doctor rows, repair); retired: core/config-schema/ironLaw.schema.yaml, core/config-standard/ironLaw.yaml |
| The implement skill no longer classifies the diff for the Iron Law | coding-domain | retired: Step 4 of domains/coding/skills/fgos-coding-implement and its evidence file |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The land and the risk crate drop the Iron Law verdict and its flag](phase-01-land-drops-iron-law.md) | - | packages/human-gate/rust/src/risk.rs, packages/human-gate/rust/tests/risk.rs, packages/land/rust/src/land.rs, packages/land/rust/tests/land.rs, apps/fgos/src/wiring/human_gate.rs, apps/fgos/src/wiring/land.rs, apps/fgos/src/routing.rs, apps/fgos/tests/supervision_verbs.rs, apps/fgos/tests/human_gate_verb.rs, packages/host-runtime/contracts/command-manifest.json, packages/host-runtime/contracts/command-routes.json | 1 | draft |
| 2 | [The config retires the ironLaw section and class field](phase-02-config-retires-iron-law-keys.md) | - | .fgos/config.yaml, core/config-schema/ironLaw.schema.yaml, core/config-schema/riskPaths.schema.yaml, core/config-standard/ironLaw.yaml, core/config-standard/riskPaths.yaml, packages/config/rust/src/**, packages/config/rust/tests/**, packages/config/contracts/doctor-rows.v1.json, packages/config/contracts/fixtures/registry-defaults.v1.json, packages/config/contracts/fixtures/authoring-source.config.json, apps/fgos/tests/cli_tests.rs | 1 | draft |
| 3 | [Specs, decision, skill and changelog say the refusal is gone](phase-03-docs-skill-decision.md) | - | docs/platform/human-gate/spec.md, docs/platform/land/spec.md, docs/platform/config/spec.md, docs/platform/runner/subcomponents/h-6979005beaf7/spec.md, docs/platform/runner/decisions/h-36d872fbb0e5.md, docs/decisions/index.md, docs/knowledge/produce-failing-test-first-proof-for-an-iron-law-gated-diff/**, docs/knowledge/why-the-iron-law-evidence-contract-gathers-proof-but-never-a/**, docs/knowledge/why-the-iron-law-gate-only-runs-at-the-trunk-merge-boundary/**, domains/coding/skills/fgos-coding-implement/**, .agents/skills/fgos-coding-implement/**, plugins/fgOS/skills/fgos-coding-implement/**, packages/git/contracts/mutation-census.v1.json, changelog.d/261218-1217-iron-law-refusal-from-facts.md | 1 | draft |
| 4 | [Integration: the combined tree passes the closing gate](phase-04-integration.md) | 1, 2, 3 | plans/261218-1217-iron-law-refusal-from-facts/reports/ | 2 | draft |

The three wave-1 phases share no file. Phase 1 drops `ironLaw: true` from the test configs it owns so they stay
valid once phase 2 removes the field from the schema; phase 2 never reads the Rust fields phase 1 deletes (serde
ignores an unknown class field), so each phase passes alone and together. Checked with `fgos resource-check --plan`
and `node scripts/plan-contract-check.mjs --plan`.

Footprint overlap with other plans (advice, met at land): `apps/fgos/src/wiring/human_gate.rs`,
`apps/fgos/src/wiring/land.rs`, `apps/fgos/tests/supervision_verbs.rs` and `docs/platform/human-gate/spec.md` with
`261218-1049-merge-consent-plan-footprint` (draft, behind `261218-1049-questions-gate-answer-boundary`). Whichever
lands second refreshes against the other; this plan deletes a block that one keeps unchanged (its D4), so the
conflict is textual. None of this plan's own paths is in the `iron-law` class, so its land does not meet the
refusal it removes. Plan `261218-0042-authority-violations-to-zero` meets the refusal today and has the owner's
answer q-vbkeomroqe for it; once this plan lands, its land no longer needs that answer.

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
| Removing a trust-boundary refusal (the Iron Law at `fgos land`) and superseding runner RUL34, RUL37 and RUL64 | q-wb6tznw64v |

### Split
Three parallel phases by layer boundary (land and risk code, config, documentation) plus one integration phase. One
step, not a staged release: the change only deletes a refusal and two config keys, the doctor fix repairs any config
on the way, and the reverse path is one revert of the plan branch's land, which touches no state outside the tree.

## Owner questions

- q-wb6tznw64v: Iron Law at fgos land is cleared by a self-typed flag: drop the refusal, or require a recorded
  red-then-green proof? Open; the plan stays `draft` and no phase starts until it is
  answered.

## Outstanding questions

- q-wb6tznw64v: Iron Law at fgos land is cleared by a self-typed flag: drop the refusal, or require a recorded
  red-then-green proof?

## Risks and rollback

| Risk | Proof point at validating |
|---|---|
| A project on an older release, or a project config that still holds `ironLaw`, is refused by the new schema before doctor runs. | Validate that `fgos config check` on a config with the retired keys reports the doctor row instead of a schema refusal; a test in phase 2 owns it. |
| The retired-key door takes only the `runner.capabilities` taste shape and cannot hold a plain key. | Read `doctor.rs` and `doctor-rows.v1.json` at validating; if it cannot, phase 2 adds one row through the same findings engine, never a second engine. |
| An agent reads the removed refusal as licence to skip the failing test first. | The implement skill keeps the rule (D4); the closing gate's affected tests still run. Measured in criterion 5. |
| Text conflict with the merge-consent plan in `human_gate.rs` and `land.rs`. | Whichever lands second refreshes; the closing gate re-runs on the combined tree. |

Rollback: revert the plan branch's land commit. No event or data migrates; a config that doctor already stripped of
`ironLaw` falls back to `ironLaw.level` unset, which the reverted code reads as `ask`, the default.
