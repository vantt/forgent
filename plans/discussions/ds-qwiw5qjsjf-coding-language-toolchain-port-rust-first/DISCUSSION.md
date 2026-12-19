---
id: ds-qwiw5qjsjf
title: The coding domain gets a per-language toolchain port, Rust first
domain: coding
source:
  - p-ne4dy2tgvr
status: settled
created: 2026-12-19
---

## Hand-off {#handoff}

discussion: settled

- **Outcome.** Rust-specific coding behaviour has one place: a per-language toolchain port inside the `fgos-coding`
  crate, with Rust (cargo) and Node adapters, the same shape as the authority check's `EdgeReader`. The coding domain
  stays language-free above it; another language is added as one more adapter. Rust-only doctrine loads only in Rust
  projects through a new `language` when-key.
- **Decisions.** D-pending-1 (shape), D-pending-2 (scope), D-pending-3 (doctrine placement and the `language` key),
  §4. Owner answers: `q-fhiabx3rlg` = A, `q-l45atkvat3` = A + B + lint setup, `q-3l2mtvpik2` = A + B. The D-ADR
  numbers are not minted (shaper sandbox read-only; coordination-help `bd1772fe11be0691`): the supervisor or the
  planner mints three with `fgos identity mint d-adr` and writes them over the pending ids.
- **Constraints.** No change to `domain-pack.v1`, `pack.yaml`, verbs or `verify.tests` keys. The test select/run
  move is behaviour-preserving: existing `run.rs`/`select.rs` tests move, never weaken (principle 8). Config always
  overrides adapter defaults. One marker table feeds both the `language` key and the adapter registry; core never calls
  into the coding pack (principle 2). Start only after plan 261218-2353-rust-test-run-faster lands (shares `run.rs`).
- **Non-goals.** A separate Rust pack or sub-pack mechanism; a project/test setup verb (Q2 C); deleting the Node
  adapter; changing CI commands beyond keeping the default clippy argv in step with them.
- **Acceptance criteria** (unmarked = `[core]`, per the ready-plan rule):
  1. `select`, `depmap` and `run` call one toolchain trait; `test/cargo.rs`, `test/node.rs` and the cargo spawn of
     `run.rs` are its Rust and Node adapters; `fgos coding test run` output is unchanged on this repo.
  2. With `verify.checks` empty, a Rust project gets the adapter's default ladder: `cargo check` -> clippy
     (`--workspace --all-targets -- -D warnings`, as ci.yml) -> affected tests, plus a build step; a configured
     `verify.checks` replaces it.
  3. Lint setup: a Rust project without lint configuration gets the adapter's lint baseline written or proposed
     (exact mechanism is the planner's; this repo keeps `clippy.toml` as its anchor).
  4. `language` is a key of the ACE when-key registry, filled at start from the marker table (several values allowed);
     a unit with `when: {language: [rust]}` loads in this repo and not in a project with only `package.json`.
  5. The coding verification unit states the ladder with no language named; the cargo-specific text lives in a
     `language: [rust]` unit.
  6. `fgos coding authority check --diff <base>` passes; any new row is declared first.
- **Open for the planner (not blocking the shape).** Whether adding a key bumps the when-key registry to v3 with a
  recompile (§3 row 12); where the marker table sits (lowest layer both ASC and the coding pack can read); whether
  `EdgeReader` and the new trait share the language registry (one door).
- **For another owner.** Plan 261218-2353 phase 9 writes the cargo ladder into the always-loaded coding unit; under
  D-pending-3 that text belongs in the `language: [rust]` unit (§3 row 13). The shaper edits no plan; its lead or
  planner decides.
- **Sources.** p-ne4dy2tgvr; owner request 2026-12-19; plans 261215-1327 and 261218-2353.

## 1. Trạng thái hiện tại

Round 5 (2026-12-19). Settled. The owner recorded all three answers in the store (acked). Q3 held; the source of
the `language` value is settled by the shaper inside the approved frame (one marker table). D-ADR numbers could not
be minted from the shaper sandbox (friction recorded, coordination-help `bd1772fe11be0691`); §4 carries pending ids
and the hand-off names who mints them. Handed to the planner.

- Authority: Q3 B touches `agent-context-engine` (owns the when-key registry, `packages/agent-context-engine/contracts/when-keys.v2.json`)
  and `agent-start-context` (fills values at start). Both rows exist (`fgos coding authority locate`); no new
  component for the key.
- Authority: `fgos coding authority locate` finds no row for a toolchain port. The owner row is `coding-pack`
  (spec `docs/platform/component-authority/spec.md`, parent `coding-domain`). If Q1 = A, a new component row under
  `coding-pack` is needed: `fgos coding authority declare` after the owner answers Q1 (a new component needs an
  answered question).

## 2. Mục tiêu & đề bài

The owner asked (2026-12-19) to split Rust out of the coding domain into a plugin that handles Rust-only coding work:
project setup, test setup, lint setup, check, build and release test. The reason behind it is measured: a full
`cargo test --workspace --no-run` is about 585 CPU-seconds but took 17 wall minutes under load 65-225 on 24 cores, and
the Rust commands and rules are scattered (config, CI, language-free doctrine, hardcoded cargo calls in the pack). The
outcome wanted: Rust-specific behaviour has one place, the coding domain stays language-free above it, and another
language can be added through the same door later. Plan 261218-2353-rust-test-run-faster (phases 7-9) stays separate;
this discussion decides what later moves into a Rust adapter.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence |
|---|---|---|---|
| 1 | `domain-pack.v1` can carry a per-language sub-pack | Clear: no. Top level is closed (`additionalProperties: false`): contract, name, version, binary, verbs, generatedFiles, planModel, permissions. One pack = one binary = one domain name (the route selector). | `packages/host-runtime/contracts/domain-pack.v1.json` |
| 2 | Where cargo and Node are hardcoded | Clear. `test/cargo.rs` (436 lines, `Command::new("cargo")` for metadata), `test/node.rs` (343), `test/run.rs` (821; spawns `cargo` at ~579, Node runner from `verify.tests.node.run`), `settings.rs` (node_run, node_files, artifacts). `select.rs` and `depmap.rs` consume both. No trait: two modules called directly. | `domains/coding/rust/src/test/`, `settings.rs` |
| 3 | A per-language port already exists in the pack | Clear. `EdgeReader` (kind, reads, edges) with `NodeReader`, `RustReader`, `CargoReader`, `DomainScopeReader`; the spec says "Edges are read per language behind one port ... a reader for another language is added when a project needs it". Two per-language seams with two shapes is the "tum lum" to gather (RUL11). | `domains/coding/rust/src/authority/check/edges.rs`; `docs/platform/component-authority/spec.md` §2.3 |
| 4 | Earlier decision on Node and Rust handling | Clear. Plan 261215-1327 (owner decision 2026-12-15) ported the Node selector into the pack "behind cargo and Node adapters"; the project's runner, weights and artifact table became config (`verify.tests`), "so every project can use it, not only this repo". Spec §17 records it. No decision named a toolchain port or language pack; `git log -S` on toolchain, language pack, per-language found nothing about it. | `plans/261215-1327-coding-pack-test-and-verify/plan.md`; component-authority spec §17 |
| 5 | Where the Rust commands live now | Clear. `.fgos/config.yaml` `verify.regenerate.run` (`cargo fmt --all && ...`), `verify.checks` (fmt, tests via `fgos coding test run`), `release.checks` (fmt), `verify.tests.rust.artifacts`; `.github/workflows/ci.yml` (clippy at :293, `cargo test`). Defaults in `core/config-standard/verify.yaml` are empty (`checks: []`), so a new Rust project gets nothing. | config, ci.yml |
| 6 | Doctrine is language-free | Clear. `coding-verification-discipline.md` and `fgos-coding-implement/SKILL.md` name no language; phase 9 of plan 261218-2353 adds the cargo ladder there. Units are selected by `when:` keys (domain, sessionType, persona...); there is no `language` key. | domains/coding/instructions; ACE spec when-key registry |
| 7 | Do `compiled.json` and the skill projections survive a split | Mostly clear. `compiled.json` is the compile of `registry.yaml` (roleGraph, workflows); it holds no Rust. Option A touches only the `fgos-coding` crate, so it and the projections (`.claude/skills`, `.agents/skills`, `plugins/`) are untouched. Not verified: a build, because the shaper ran none (machine loaded). | `domains/coding/compiled.json`, `registry.yaml`, domainization spec §337 |
| 8 | Node treatment | Clear in direction: Node tests are retiring in this repo (the owner), but `node.rs` is the adapter other JS projects use (mission #1). As an adapter of the port it can stay without cost; deleting it needs a named user check. Checked 2026-12-19: of the fgOS projects on this machine (`_demo-ps`, `forgent`, `pkm`) only `forgent` sets `verify.tests` at all; projects on other machines are not visible to the shaper. So today the Node adapter has one user, this repo, whose Node tests are retiring. Not a reason to delete it in the port plan (mission #1, the pack defaults to it), but no other user holds it in place. | settings.rs, spec §17; `/home/vantt/projects/*/.fgos/config.yaml` |
| 9 | What "lint setup" means (owner, Q2 answer) | Clear (owner confirmed round 4). B already gives a default lint step (clippy argv in the Rust adapter's ladder, used when `verify.checks` is empty). "Lint setup" is read as: the adapter also owns the project's lint configuration baseline, i.e. the default clippy argv matches CI (`cargo clippy --locked --workspace --all-targets -- -D warnings`, ci.yml:293) and a project without lint config gets one written or proposed (this repo keeps an empty anchor `clippy.toml`, no `[workspace.lints]` in Cargo.toml). Project setup and test setup (C) are not chosen. | ci.yml:293; `clippy.toml`; Cargo.toml |
| 10 | Order against plan 261218-2353 | Clear risk: that plan's footprint includes `domains/coding/rust/src/test/run.rs`; a move of run.rs before it lands collides (L10, shared-file). Propose: port plan after it lands. | its plan.md footprint |
| 11 | Authority row | Open: no row for the port; needs `declare` after Q1. | `fgos coding authority locate` |
| 12 | Source of the `language` when-key value (Q3 B) | Clear (round 5): one marker table, as below; the registry bump is the planner's. The registry has three groups; `language` is "what the work is", next to `project` (`when-keys.v2.json`; ACE spec §4). ACE owns keys, ASC fills values from live data. Layering: ASC is core and must not call into the coding pack. Recommended: one data table of marker files (`Cargo.toml` -> rust, `package.json` -> node), overridable by a project config key, held at the lowest layer that needs it and read by both ASC and the toolchain port's adapter registry (one source; principle 7). A project may have several languages (this repo: rust, node); `when: {language: [rust]}` matches any-of. Whether adding a key bumps the registry to v3 and forces a recompile (as v1 -> v2 did) is for the planner. | `packages/agent-context-engine/contracts/when-keys.v2.json`; ACE spec §4 and decision row "when-key registry v2"; `packages/agent-start-context/contracts/start-contributors.v1.json` |
| 13 | Phase 9 of plan 261218-2353 (cargo ladder text in the always-loaded unit) | Open for the plan owner, not the shaper. Under Q3 A+B its cargo-specific text belongs in a `language: [rust]` unit, the generic rule in the coding unit. The shaper does not edit plans; the hand-off names it. | plan 261218-2353 phase 9 |

## 4. Quyết định đã chốt

| D-ID | Decision | Round |
|---|---|---|
| D-pending-1 (mint refused) | Per-language toolchain port lives inside the `fgos-coding` crate (trait + Rust and Node adapters, like `EdgeReader`); no sub-pack, no `domain-pack.v1` change, verbs and `pack.yaml` unchanged. Owner Q1 = A. | 3-4 |
| D-pending-2 (mint refused) | Scope: move what exists (test select/run) + Rust default ladder (check -> clippy -> test, build) used when `verify.checks` is empty + lint setup (clippy argv in step with CI, lint config baseline). No setup verb (C not chosen). Owner Q2. | 3-4 |
| D-pending-3 (mint refused) | Doctrine placement: the coding unit states the check -> lint -> test ladder with no language named, commands from config and adapter defaults; a new `language` key in the ACE when-key registry, filled at start from one marker table (overridable by project config), lets a Rust-only unit carry cargo specifics and load only in Rust projects. Owner Q3 = A + B. | 4-5 |

## 5. Q&A log

- 2026-12-19 14:26 (Asia/Saigon): round 1. Scouted: `domain-pack.v1`, `domains/coding/rust/src/test/*`, `settings.rs`,
  `authority/check/edges.rs`, `.fgos/config.yaml` verify and release keys, `core/config-standard/verify.yaml`,
  component-authority spec §2.3 and §17, plan 261215-1327, plan 261218-2353 (phase 9), `git log -S` on terms. Asked Q1,
  Q2, Q3 (ids in §1). No answers yet.
- 2026-12-19 19:35 (Asia/Saigon): round 2, resume. `fgos questions`: Q1-Q3 still open. Scouted the other fgOS
  projects on this machine for `verify.tests`: only this repo sets it (§3 row 8 updated). Nothing else moves without
  an answer; saved and stopped.
- 2026-12-19 22:10 (Asia/Saigon): round 3. Owner asked what "the domain-pack format can't hold a per-language
  sub-pack" means; explained (`domain-pack.v1` is closed, one pack = one domain name = one binary). Owner answered:
  Q1 A; Q2 "A + B + lint setup"; Q3 "explain the suggestion, not understood yet". `fgos questions answer` from the
  shaper refused `answer-not-owner` (friction recorded); the owner records the answers. Scouted lint config: clippy
  only in CI (ci.yml:293, `-D warnings`), empty anchor `clippy.toml`. Explained Q3 in chat.
- 2026-12-19 22:25 (Asia/Saigon): round 4. Owner: lint reading correct; Q3 = A and B. Scouted the when-key
  registry (`when-keys.v2.json`, ACE spec §4, owner `agent-context-engine`; values filled by `agent-start-context`)
  and ASC's contributors contract. Q1/Q2 held -> settled; `identity mint d-adr` refused `sequence-unreachable`
  (read-only FS), so §4 rows carry pending ids. Opened §3 rows 12 (language value source) and 13 (phase 9).
- 2026-12-19 22:35 (Asia/Saigon): round 5. Owner recorded Q1-Q3 in the store; acked. Mint retried once, same
  refusal; owner asked to record it as friction (done) rather than mint by hand. Settled §3 row 12 (one marker
  table), minted nothing, wrote the hand-off, set `discussion: settled`.

## 6. Thiết kế đã chốt {#design}

Settled (round 5). D-pending-1..3.

```mermaid
flowchart LR
  CLI["fgos coding test|verify (verbs, pack.yaml unchanged)"] --> UC["selection and run use case (select, depmap, run)"]
  UC -->|Toolchain port| P{{"Toolchain trait"}}
  P --> R["Rust adapter: cargo metadata, cargo test -p, later check/lint/build defaults"]
  P --> N["Node adapter: test files, import graph, runner from verify.tests.node.run"]
  MT[("marker table: Cargo.toml->rust, package.json->node")] --> P
  MT --> ASC["start context: fills when-key language"]
  ASC --> U1["coding unit: language-free ladder"]
  ASC -->|"when language: rust"| U2["Rust unit: cargo check, clippy, build limits"]
  AU["authority check"] -->|EdgeReader port| E{{"EdgeReader"}}
  E --> R2["Node, Rust, Cargo readers"]
```

- The port lives inside the `fgos-coding` crate; no contract change, `pack.yaml`/`compiled.json`/projections untouched.
- Moves (later plan, after 261218-2353 lands): the cargo calls of `test/cargo.rs` and the spawn in `run.rs` become the
  Rust adapter; `test/node.rs` becomes the Node adapter; `select`, `depmap` and `run` call the trait. Whether
  `EdgeReader` and the new trait share one registry of languages is a question for the plan (one door).
- Stays: the verbs and flags, `verify.tests` config keys, the doctrine units (language-free), CI commands.
- Chosen for the plan (owner Q2): the Rust adapter also offers a default ladder (cargo check -> clippy -> test,
  plus build) used when `verify.checks` is empty, and a lint setup baseline (§3 row 9). Config still overrides.
- Chosen (owner Q3 A+B): the coding unit keeps the ladder language-free; a `language` when-key (ACE registry, value
  filled at start by ASC from one marker table) lets a Rust-only unit carry cargo specifics and load only in Rust
  projects.
- Not in the plan: a project/test setup verb (Q2 C not chosen).

## 7. Danh mục hạng mục / task {#tasks}

### Toolchain port for test selection and run {#task-toolchain-port}

- Goal: one trait for per-language test discovery, reach and run, with Rust and Node adapters; no behaviour change.
- §6 excerpt: port inside `fgos-coding`; move `cargo.rs`, `node.rs` and the spawn of `run.rs` behind it.
- D-IDs: none yet (depends on Q1, Q2).
- Siblings: plan 261218-2353-rust-test-run-faster (must land first; shares `run.rs`).
- Draft verify: `fgos coding test run --base <branch point>` plus the existing run.rs and select.rs tests unchanged in
  assertion (design principle 8: moved, not weakened); `fgos coding authority check --diff <base>`.

### Default ladder for the Rust adapter (owner chose, Q2 B) {#task-rust-ladder-defaults}

- Why (RUL104 idea list): a new Rust project gets `verify.checks: []`; clippy runs only in CI; agents have no cheap
  `cargo check` step (plan 261218-2353 phase 9). Benefit: working ladder with no config.
- Includes lint setup (owner Q2): default clippy argv in step with CI, and a lint config baseline (§3 row 9).
- Depends on the first task.

### Setup verb for a new project (not chosen, Q2 C) {#task-project-setup}

- Why: owner listed project setup and test setup; no evidence yet of a real project asking. Depends on Q2 C and on the
  owner's meaning of "setup".

### `language` when-key and Rust-only doctrine unit (owner chose, Q3 A+B) {#task-language-doctrine}

- Goal: add `language` to the ACE when-key registry, filled at start from one marker table; move cargo-specific
  doctrine into a `when: {language: [rust]}` unit; the coding unit states the ladder language-free.
- Owners: `agent-context-engine` (key), `agent-start-context` (value). Open: value source (§3 row 12), registry bump.
- Siblings: plan 261218-2353 phase 9 (§3 row 13); the toolchain port (shares the marker table).
- Draft verify: ACE rule compile refuses an unknown `language` value; a start in a repo with only `package.json`
  does not load the Rust unit; `fgos coding test run --base <branch point>`.
