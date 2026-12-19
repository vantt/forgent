---
contract: plan-v1
title: The coding domain gets a per-language toolchain port, Rust first
status: draft
priority: P2
blockedBy: []
base: cbb200587519ae122b73e7853c224937e650bb9d
created: 2026-12-19
source:
  - plans/discussions/ds-qwiw5qjsjf-coding-language-toolchain-port-rust-first/DISCUSSION.md
  - p-ne4dy2tgvr
footprint:
  - core/config-schema/startContext.schema.yaml
  - core/config-standard/startContext.yaml
  - core/config-schema/verify.schema.yaml
  - core/config-standard/verify.yaml
  - packages/config/contracts/detected.v1.json
  - packages/config/contracts/fixtures/repo-differences.v1.json
  - packages/config/rust/src/detect.rs
  - packages/config/rust/src/provider.rs
  - packages/config/rust/tests/detect_path.rs
  - packages/agent-context-engine/contracts/when-keys.v2.json
  - packages/agent-context-engine/rust/**
  - packages/agent-start-context/**
  - apps/fgos/src/wiring/start_context.rs
  - apps/fgos/src/wiring/context_engine/values.rs
  - apps/fgos/tests/start_context.rs
  - domains/coding/rust/src/test/**
  - domains/coding/rust/src/cli.rs
  - domains/coding/rust/src/verify.rs
  - domains/coding/rust/src/settings.rs
  - domains/coding/rust/tests/**
  - domains/coding/instructions/coding-verification-discipline.md
  - domains/coding/instructions/coding-rust-compile-loop.md
  - domains/coding/skills/fgos-coding-implement/SKILL.md
  - docs/platform/config/spec.md
  - docs/platform/agent-context-engine/spec.md
  - docs/platform/agent-start-context/spec.md
  - docs/platform/component-authority/spec.md
  - changelog.d/261219-2224-coding-language-when-key.md
  - changelog.d/261219-2224-coding-rust-default-ladder.md
  - plans/261219-2224-coding-toolchain-port-rust-first/**
---

# The coding domain gets a per-language toolchain port, Rust first

Mode: standard. Written from the settled discussion ds-qwiw5qjsjf (D-ADR0098, D-ADR0099, D-ADR0100); no decision is
reopened here. Sibling plan 261218-2353-rust-test-run-faster is `done` (checked 2026-12-19 with
`fgos backlog show`), so the start condition of the hand-off holds and no `blockedBy` is needed.

## Outcome

Rust-specific coding behaviour has one place. Inside the `fgos-coding` crate a `Toolchain` trait (the same shape as
the authority check's `EdgeReader`) has a Rust (cargo) adapter and a Node adapter; test selection, the dependency map
and the test run call the trait, never `cargo.rs`/`node.rs` directly (D-ADR0098). A Rust project with an empty
`verify.checks` gets the Rust adapter's default ladder (check, clippy as CI runs it, build, affected tests), and a
project with no lint configuration is shown the lint baseline (D-ADR0099). Which languages a project uses is one
config value, `startContext.languages`, detected from one marker table when the project does not set it; the same
value fills a new `language` when-key at every agent start and picks the toolchain adapters. The coding verification
rule states the ladder with no language named; the cargo text moves to a rule unit that loads only for coding work in
a Rust project (D-ADR0100).

## Acceptance criteria

1. [core] `select`, `depmap` and `run` (through `test/plan.rs` and `cli.rs`) reach cargo and Node only through the
   `Toolchain` trait in `domains/coding/rust/src/test/toolchain.rs`: `rg -n 'cargo::|node::' domains/coding/rust/src --glob '!**/test/toolchain*' --glob '!**/authority/**'`
   finds no call site outside the adapters. `fgos coding test plan --base <same base> --json` on this repo prints the
   same JSON before and after the move (phase 3 records both in `reports/plan-output-before-after.md`); the existing
   `test_cargo_adapter.rs`, `test_run.rs`, `test_verbs.rs` and in-module tests pass, moved and never weakened.
2. [core] With `verify.checks` empty, `fgos coding verify` in a fixture project holding only `Cargo.toml` runs, in
   order, `cargo check --locked --workspace --all-targets`, `cargo clippy --locked --workspace --all-targets -- -D warnings`,
   `cargo build --locked --workspace`, `fgos coding test run --base {base}`; a fixture with `verify.checks` set runs only
   its own checks; a fixture with neither language nor checks still refuses `verify-checks-undeclared`. A test pins the
   default clippy argv to the `cargo clippy` step of `.github/workflows/ci.yml`. Owning proof: `domains/coding/rust/tests/verify.rs`.
3. [core] A Rust fixture with no `clippy.toml`, no `.clippy.toml` and no `[lints]`/`[workspace.lints]` table in its
   root `Cargo.toml` gets, when the default ladder runs, a `lint baseline` proposal line in the verify text and a
   `proposals` entry in the JSON answer; a fixture with any of them gets none. Nothing is written into the project.
   This repo keeps `clippy.toml` as its anchor and is not changed.
4. [core] `language` is a key of `packages/agent-context-engine/contracts/when-keys.v2.json`; the start host fills the
   `language` fact (a list, any-of match) from `startContext.languages`; in a fixture project with `Cargo.toml` and
   `package.json` a start with `domain: coding` places a unit carrying `when: {domain: [coding], language: [rust]}`,
   and in a fixture with only `package.json` it does not. A unit naming an unknown language is refused at compile
   (`rule-when-value-invalid`). Owning proofs: `apps/fgos/tests/start_context.rs`
   and the compose vectors of `packages/agent-start-context`.
5. [core] `domains/coding/instructions/coding-verification-discipline.md` names no language and no `cargo` word
   (`rg -n -i 'cargo|clippy|rust' domains/coding/instructions/coding-verification-discipline.md` is empty); the cargo
   ladder lives in `domains/coding/instructions/coding-rust-compile-loop.md` with
   `when: {domain: [coding], language: [rust]}`; `fgos-coding-implement/SKILL.md` names no cargo command.
6. [core] `fgos coding authority check --diff <branch point>` passes on the plan branch, and the closing gate
   `fgos release check --worktree <plan worktree>` reports `noNewRed`.

## Non-goals

- A separate Rust pack, a sub-pack mechanism, or any change to `domain-pack.v1`, `pack.yaml`, the verbs, their flags
  or the `verify.tests` keys (D-ADR0098).
- A project or test setup verb (Q2 C not chosen, D-ADR0099); lint setup writes nothing into a project.
- Deleting the Node adapter (discussion §3 row 8); changing CI commands.
- A v3 when-key registry (see Approach).
- Sharing one language registry between `EdgeReader` and `Toolchain` (see Approach).

## Approach

**Chosen path.** Five building phases and one integration phase; the first three answer the hand-off's open points.

- **Where the marker table sits** (hand-off open point 2). The lowest layer that the start host (core) and the coding
  pack both already read is config (`fgos-config`; the coding pack reads `verify.*` through
  `fgos_config::provider::effective_value`). Config already has the exact mechanism: a key whose schema says
  `x-fgos-absent: detected` is answered at read time by a detector, with its table as data in
  `packages/config/contracts/detected.v1.json` (`PathDetectors` for `runner.executor`). So: `startContext.languages`
  (owner `agent-start-context`, a list of language ids) is detected from a `languageMarkers` table
  (`rust: [Cargo.toml]`, `node: [package.json]`, files at the project root) when the project or global file does not
  set it; a set value wins (config precedence, spec section 3). Both readers call the one door. Reused:
  `Detectors`, `contract!("detected.v1.json")`, the provider. Missing: a detector that reads the project root, and its
  fingerprint (marker presence) so the snapshot cache stays correct.
- **Registry version** (hand-off open point 1). No bump. The v1 -> v2 bump removed and renamed keys; this adds one.
  `EffectiveSet::read` checks only the versions, never a rule's keys (`packages/agent-context-engine/rust/src/set.rs`),
  so an older release reading a set that holds a `language` rule fails safe: the fact is absent and the rule is never
  placed. A bump would refuse every project's compiled set until recompiled for no safety gain. Recorded in the ACE
  spec's decision history by phase 2.
- **Multi-valued fact.** Start facts are single strings today (`StartRequest.facts: BTreeMap<String, String>`,
  `compose::matches`). `language` needs several values (this repo: rust, node). The start-request contract gains
  "a fact value is a string or a list of strings" (additive); matching is any-of on both sides. The host fills
  `language` in one place, the `start-context` route (`apps/fgos/src/wiring/start_context.rs`), for every request
  that does not carry it, so head, worker and hand-opened starts all get it with no change to their builders. Setup
  (the AGENTS.md projection) is not changed: a rule with a `when:` is not standing, and the Rust unit also says
  `domain: coding`.
- **EdgeReader and Toolchain** (hand-off open point 3). They do not share a registry. `EdgeReader` picks a reader by
  each file's path (a project without Rust files yields no Rust edges); `Toolchain` picks adapters by the project's
  languages. They share only the language ids. Merging them would add a mechanism with no caller that needs it
  (RUL104).
- **Toolchain port** (D-ADR0098). New `test/toolchain.rs`: the trait (language id; test discovery; reach of a
  change; the child the run spawns; default verify checks; lint proposal) and `toolchains(languages)` built from
  `startContext.languages`. `cargo.rs` and the cargo spawn of `run.rs` become the Rust adapter; `node.rs` and the
  runner spec become the Node adapter. Exact method signatures are the implementer's, under this rule: no caller
  outside the adapters names `cargo` or `node` modules. Assumption, labeled: the Node adapter is active only when
  `node` is among the languages, and inside it the existing "no test file, no Node side" rule stays; on this repo
  both languages are detected, so output is unchanged; a project with Node tests and no `package.json` sets
  `startContext.languages`.
- **Default ladder and lint proposal** (D-ADR0099). `verify.rs`: when `verify.checks` is empty, the checks are the
  active adapters' default checks in adapter order; still empty refuses `verify-checks-undeclared` as today. The
  Rust adapter's lint proposal is advisory output only.
- **Doctrine** (D-ADR0100). The ladder of plan 261218-2353 phase 9, now in the always-loaded coding unit, moves to
  `coding-rust-compile-loop.md`; the coding unit keeps a language-free ladder (check -> lint -> affected tests, the
  commands from `verify.checks` or the toolchain defaults). This absorbs hand-off "For another owner" (§3 row 13):
  plan 261218-2353 is `done`, so this plan moves the text.

**Rejected.** A marker table inside the coding pack (core cannot call into it, principle 2); a marker table inside
ASC (the coding pack would depend on the start-context crate for ten lines of detection, and two readers would still
need one door); a comma-joined `language` string (hides a list in a scalar); writing a lint config into a project
(a verify that edits the tree it certifies; also a setup verb in disguise).

**Risk map.**

| Risk | Level | Proof point carried to validating |
|---|---|---|
| The toolchain move changes selection on this repo | medium | phase 3 before/after `fgos coding test plan --json` equal on the same base |
| Detected key breaks the config snapshot cache (stale language after a marker appears) | medium | phase 1 test: fingerprint changes when a marker appears |
| List-valued fact breaks an existing start vector or consumer of `facts` | medium | phase 2: every compose vector and `apps/fgos/tests/start_context.rs` pass unchanged; one new vector for a list fact |
| Default ladder is heavy (workspace builds) for a Rust project with no checks | low | only applies with empty `verify.checks`; this repo declares checks and is unaffected; config overrides |
| An older activated release reads a set holding a `language` rule | low | phase 2 test: a v2 set with a `language` rule reads and is not placed without the fact |

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `Toolchain` trait and `toolchains(languages)` registry | coding-pack | at: domains/coding/rust/src/test/toolchain.rs; owns "test selection, verification and evidence"; `EdgeReader` has no row of its own either |
| Rust and Node toolchain adapters | coding-pack | overlaps `test/cargo.rs`, `test/node.rs`, cargo spawn of `test/run.rs`: survivor: coding-pack; retired: direct calls of `test::cargo`/`test::node` from `plan.rs` and `cli.rs` |
| Default verify ladder and lint proposal of the Rust adapter | coding-pack | in `verify.rs` and the Rust adapter; config `verify.checks` still wins |
| `startContext.languages` config key, detected from the `languageMarkers` table | agent-start-context | section `startContext` is owned by agent-start-context (`core/config-schema/startContext.schema.yaml`); detection through config's detected door |
| `languageMarkers` table in `detected.v1.json` and its detector | config | the existing detected-value door of the config crate (`PathDetectors`) |
| `language` when-key | agent-context-engine | ACE owns the keys (`when-keys.v2.json`); additive, no version bump |
| list-valued start fact and any-of match | agent-start-context/start-request.v1 | additive contract change |
| Rust compile-loop rule unit | coding-domain | a domain instruction unit, owner `coding` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Languages of a project: detected config key from one marker table](phase-01-languages-config-key.md) | - | core/config-schema/startContext.schema.yaml, core/config-standard/startContext.yaml, packages/config/contracts/detected.v1.json, packages/config/contracts/fixtures/repo-differences.v1.json, packages/config/rust/src/detect.rs, packages/config/rust/src/provider.rs, packages/config/rust/tests/detect_path.rs, docs/platform/config/spec.md | 1 | draft |
| 2 | [The language when-key and list-valued start facts](phase-02-language-when-key.md) | 1 | packages/agent-context-engine/contracts/when-keys.v2.json, packages/agent-context-engine/rust/**, packages/agent-start-context/**, apps/fgos/src/wiring/start_context.rs, apps/fgos/src/wiring/context_engine/values.rs, apps/fgos/tests/start_context.rs, docs/platform/agent-context-engine/spec.md, docs/platform/agent-start-context/spec.md, changelog.d/261219-2224-coding-language-when-key.md | 2 | draft |
| 3 | [Toolchain port for test selection and run](phase-03-toolchain-port.md) | 1 | domains/coding/rust/src/test/**, domains/coding/rust/src/cli.rs, domains/coding/rust/tests/test_cargo_adapter.rs, domains/coding/rust/tests/test_run.rs, domains/coding/rust/tests/test_verbs.rs, domains/coding/rust/tests/all.rs, plans/261219-2224-coding-toolchain-port-rust-first/reports/plan-output-before-after.md | 2 | draft |
| 4 | [Rust default ladder and lint proposal](phase-04-rust-default-ladder.md) | 3 | domains/coding/rust/src/verify.rs, domains/coding/rust/src/settings.rs, domains/coding/rust/src/test/toolchain.rs, domains/coding/rust/tests/verify.rs, core/config-schema/verify.schema.yaml, core/config-standard/verify.yaml, docs/platform/component-authority/spec.md, changelog.d/261219-2224-coding-rust-default-ladder.md | 3 | draft |
| 5 | [Language-free verification rule and the Rust compile-loop unit](phase-05-doctrine-units.md) | 2, 4 | domains/coding/instructions/coding-verification-discipline.md, domains/coding/instructions/coding-rust-compile-loop.md, domains/coding/skills/fgos-coding-implement/SKILL.md | 4 | draft |
| 6 | [Integration and closing gate](phase-06-integration.md) | 1, 2, 3, 4, 5 | plans/261219-2224-coding-toolchain-port-rust-first/reports/integration.md | 5 | draft |

Each phase is one `code:implement` unit; phase 6 is `code:test`. Generated files (`.fgos/instructions/effective/rules.json`,
`AGENTS.md`, `.agents/skills/**`, `.claude/skills/**`, `plugins/fgOS/skills/**`) are not in any footprint: they are
declared in `verify.regenerate` and rebuilt by the pre-land verification.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <plan worktree> | lead |
| land the plan branch | fgos land <plan slug>/plan | lead |

### Cleanup

Standing rule.

### Beyond the rule

None. No new component (the port sits in `coding-pack`'s paths), no new grant or protected config path, no locked
law, no irreversible step; the start-request change is additive.

### Split

Parallel by layer: phase 1 (config) first, then the start-context side (2) and the coding pack move (3) in parallel on
disjoint footprints, then the ladder (4), then doctrine (5), then integration. No staged-release split: every phase is
inside the repo, and the revert path is the plan branch itself (nothing outside the worktree changes before land).

## Owner questions

None. All three owner answers are recorded (`q-fhiabx3rlg`, `q-l45atkvat3`, `q-3l2mtvpik2`); the hand-off's open
points are decided above from evidence.

## Risks and rollback

Risks: the risk map above. Rollback: revert the plan branch's land commit on main (`git revert -m 1 <land commit>`
through a fast-lane plan); no event-store, config-file or activation state is written by the change itself. A project
that set `startContext.languages` by hand removes it before the reverted release is activated, because config refuses
an unknown key by name.

## Outstanding questions

None
