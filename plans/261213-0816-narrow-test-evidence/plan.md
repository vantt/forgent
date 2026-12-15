---
contract: plan-v1
title: "Narrow test evidence: a precise affected-test selector, phases verify with it, a memory-sized release check, fewer Rust test binaries, and CI's cargo job past clippy"
description: "Item A5, A8, B6 and B7 of the 2026-12-13 speed audit as simplifications of existing mechanisms: the selector stops counting harness reads and crate tests/ edits, follows an import edge only when it is new since the map; phase and unit verify text names the selector and keeps whole suites for release; the release check sizes Node concurrency from measured memory; each crate's integration tests share one binary where cheap; the land test's long pole is cut; two clippy errors and the known load-flaky tests are fixed."
status: done
priority: P0
blockedBy:
  - 261213-0816-stop-self-congestion
lead: head:lead-forgent-261213-0816-narrow-e6cf1
host: fg-server2-jdp2bv
base: 46698287b975fe275f0d069ceb894b121c61c6c9
source:
  - plans/reports/audit-261213-0036-coding-domain-speed-audit.md
  - plans/reports/audit-261213-0036-coding-domain-speed-audit/audit-3-tests.md
  - plans/reports/review-261211-2125-release-run-duration.md
  - plans/reports/triage-261212-0244-npm-red-triage.md
  - p-5ltd7wkj7v
keepOpen:
  - p-5ltd7wkj7v
created: 2026-12-13
footprint:
  - plans/261213-0816-narrow-test-evidence/**
  - scripts/test-affected.mjs
  - scripts/lib/test-deps.mjs
  - scripts/lib/test-dep-recorder.mjs
  - scripts/lib/git-addon-stage.mjs
  - scripts/run-tests.mjs
  - scripts/test-proof-inventory.mjs
  - test/scripts/test-deps.test.mjs
  - test/scripts/run-tests.test.mjs
  - test/scripts/rust-test-targets.test.mjs
  - docs/platform/git/spec.md
  - docs/how-to/use-fast-test-feedback-commands.md
  - docs/platform/run-supervisor/spec.md
  - .fgos/config.yaml
  - core/skills/_shared/plan-contract.md
  - core/instructions/definition-of-done.md
  - domains/coding/task-specs/implement-item.md
  - domains/coding/instructions/coding-verification-discipline.md
  - domains/coding/skills/fgos-coding-planning/references/verify-sync-and-gap.md
  - domains/coding/skills/fgos-coding-implement/references/return-mechanics.md
  - changelog.d/261213-0816-narrow-test-evidence.md
  - packages/session-host/rust/tests/release.rs
  - packages/git/rust/src/remote.rs
  - apps/fgos/src/wiring/gateway_control.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/mailbox/rust/core/tests/frame.rs
  - test/rust-host/closing-block.test.mjs
  - packages/supervision/rust/tests/**
  - apps/fgos/Cargo.toml
  - apps/fgos/tests/**
  - packages/config/rust/Cargo.toml
  - packages/config/rust/tests/**
  - packages/event-store/rust/Cargo.toml
  - packages/event-store/rust/tests/**
  - packages/git/rust/Cargo.toml
  - packages/git/rust/tests/**
  - packages/run-supervisor/rust/Cargo.toml
  - packages/run-supervisor/rust/tests/**
  - packages/mailbox/rust/store/Cargo.toml
  - packages/mailbox/rust/store/tests/**
  - packages/mailbox/rust/core/Cargo.toml
  - packages/mailbox/rust/core/tests/**
  - packages/execution/engine/Cargo.toml
  - packages/execution/engine/tests/**
  - packages/execution/rust/Cargo.toml
  - packages/execution/rust/tests/**
  - packages/process/rust/Cargo.toml
  - packages/process/rust/tests/**
  - packages/observe/rust/Cargo.toml
  - packages/observe/rust/tests/**
  - packages/identity/rust/Cargo.toml
  - packages/identity/rust/tests/**
  - packages/supervision/rust/Cargo.toml
  - packages/holder-lock/rust/Cargo.toml
  - packages/holder-lock/rust/tests/**
  - packages/yaml-doc/rust/Cargo.toml
  - packages/yaml-doc/rust/tests/**
  - packages/distribution/rust/Cargo.toml
  - packages/distribution/rust/tests/**
  - packages/agent-context-engine/rust/Cargo.toml
  - packages/agent-context-engine/rust/tests/**
  - packages/terminal-control/rust/Cargo.toml
  - packages/terminal-control/rust/tests/**
  - packages/host-runtime/rust/Cargo.toml
  - packages/host-runtime/rust/tests/**
  - packages/session-host/rust/Cargo.toml
  - packages/session-host/rust/tests/**
  - packages/run-result/rust/Cargo.toml
  - packages/run-result/rust/tests/**
  - packages/questions/rust/Cargo.toml
  - packages/questions/rust/tests/**
  - packages/secrets/rust/Cargo.toml
  - packages/secrets/rust/tests/**
  - packages/durable-file/rust/Cargo.toml
  - packages/durable-file/rust/tests/**
  - packages/component-authority/rust/Cargo.toml
  - packages/component-authority/rust/tests/**
  - apps/fgctl/Cargo.toml
  - apps/fgctl/tests/**
  - packages/human-gate/rust/Cargo.toml
  - packages/human-gate/rust/tests/**
  - packages/work-item/rust/Cargo.toml
  - packages/work-item/rust/tests/**
  - packages/execution/checkout/Cargo.toml
  - packages/execution/checkout/tests/**
  - packages/agent-start-context/rust/Cargo.toml
  - packages/agent-start-context/rust/tests/**
  - packages/agent-protocol/rust/Cargo.toml
  - packages/agent-protocol/rust/tests/**
  - packages/documentation/rust/Cargo.toml
  - packages/documentation/rust/tests/**
tags: [test, speed, selector, rust, ci]
---

# Narrow test evidence

Answers the test part of the 2026-12-13 speed audit (`plans/reports/audit-261213-0036-coding-domain-speed-audit.md`
items A5, A8, B6, B7; detail in its `audit-3-tests.md`). Every change here makes an existing mechanism narrower or
cheaper: the measured selector (`scripts/test-affected.mjs`, decision `docs/platform/git/spec.md` §20, 2026-12-10),
the phase and unit verify text, the release recipe, the Rust test layout and CI's existing cargo job. No new verb,
door, config key or tool. Inside the approved goal (RUL104), so no owner question. Mission note: the selector and the
release recipe are fgOS-repo tooling (mission #3); the verify text in the plan contract and the coding domain reaches
every project that uses fgOS (mission #1), and is written so it names "the project's affected-test command" with the
fgOS repo's command as the example.

The planner's own measurements, at `46698287b9`, are in
[reports/baseline-261213-selector-and-suite.md](reports/baseline-261213-selector-and-suite.md), taken with
[reports/measure-selector.mjs](reports/measure-selector.mjs) (read-only; runs no test).

**Prior art reused.** The selector, its recorder, the miss audit, `run --record` and the rerun-once of up to 10 files
(`53c161cdac`, `77019c291b`, `b48babc729`, which already fixed the gateway widening and the release-builder import
chain that `review-261211-2125` found); the run's memory cap `release.gate.memoryPercent` read by
`configuredMemoryPercent` in `scripts/run-tests.mjs`; the work-item crate's one-binary layout
`packages/work-item/rust/tests/render/main.rs` (`#[path = "<file>.rs"] mod <name>;`); the git port's
`pathsAtRevision` (`src/git/inspect.mjs`); the triage of the 62 red tests (`triage-261212-0244`, row `p-5ltd7wkj7v`).
**Missing before this plan:** a precision and recall measure over history (now `reports/measure-selector.mjs`), a
memory-derived concurrency, and any phase text that names the selector (0 of 385 December phase files did).

## Outcome

- A change selects the tests it can really affect. A change only under a crate's `tests/` runs that crate's own
  `cargo test -p` and close to no Node tests; the harness's addon fingerprint walk no longer shows up as every test's
  dependency on every crate; a JavaScript change no longer reaches every test that merely names `bin/fgos.mjs`.
  Recall does not drop against the baseline list of past co-changed tests.
- Phase files, the coding domain's unit verify and the definition-of-done text say: a phase and a unit verify with
  their own tests plus the project's affected-test command (in this repo `node scripts/test-affected.mjs run`); the
  whole `npm test` and `cargo test --workspace` certify trunk at release (D-ADR0086), never inside a phase.
- The release check's Node step runs at a concurrency sized from measured memory instead of a fixed 6, and runs next
  to the Rust step only when the measured peaks of both fit the gate's memory cap.
- The workspace has at most 120 test targets instead of 360, with the same number of tests, and a guard that fails
  when a test file is in no target; the land test binary no longer takes 651 s.
- CI's `cargo (workspace)` job passes `cargo clippy` and reaches `cargo test`; the three known load-flaky Rust tests
  and the stale frame count are fixed, and `closing-block` is fixed or carried by its existing row with a named owner.

## Acceptance criteria

Commands run from the integration worktree unless named otherwise. `M` is
`node plans/261213-0816-narrow-test-evidence/reports/measure-selector.mjs`; `MAP` is the dependency map recorded on
the integrated tree in phase 8 (`.fgos/runtime/tmp/narrow-test-evidence/test-deps.json`).

1. [core] Test-only Rust changes: `$M probe --paths apps/fgos/tests/backlog_door_schema.rs --map $MAP` and
   `$M probe --paths packages/supervision/rust/tests/land.rs --map $MAP` each select at most 20 Node test files and
   name only the owning crate in `cargo test -p` (`fgos`, `fgos-supervision`). Baseline: 377 and 376, two crates for
   the second.
2. [core] Rust source changes: `$M precision --commits 40 --map $MAP` reports a median selected of at most 250 for the
   `rust-src` class (baseline 381); `$M probe --paths packages/process/rust/src/lib.rs --map $MAP --json` lists in
   `readsCrate` (tests selected only for reading a crate path) at most 10 files, each a test that reads Rust source as
   text and named in the phase 8 report (baseline 153).
3. [core] JavaScript changes: `$M precision --commits 40 --map $MAP` reports a median selected of at most 30 for the
   `js-only` class (baseline 10, kept low), and `$M probe --paths src/cli/command-registry.mjs --map $MAP` selects at
   most 140 (baseline 203).
4. [core] Recall does not drop: `$M recall --commits 60 --map $MAP` reports at least 282 of the co-changed tests
   still selected, and every miss not in the baseline list of
   `reports/baseline-261213-selector-and-suite.md` is either fixed or judged in the phase 8 report (why the test
   does not prove that code). Every test file that fails in the phase 8 recording run is selected by
   `$M probe --map $MAP` for the integrated diff against the base (`--paths` = `git diff --name-only <base>...HEAD`
   joined with commas), so the new rules miss none of that run's failures.
5. [core] Owning proofs: `node scripts/run-tests.mjs test/scripts/test-deps.test.mjs test/scripts/run-tests.test.mjs`
   is green, with one named test each for: a crate `tests/` path is a test-only change; a harness fingerprint read is
   not recorded; an importer edge that existed at the map's commit is not followed; concurrency derives from the
   measured peak and the cap.
6. [core] Verify text: `grep -rn "npm test\|cargo test --workspace"` over `core/skills/_shared/plan-contract.md`,
   `domains/coding/task-specs/implement-item.md`, `domains/coding/instructions/coding-verification-discipline.md`,
   `domains/coding/skills/fgos-coding-planning/references/verify-sync-and-gap.md` finds them only in sentences that
   place them at release (or as the fallback of a project with no affected-test command); each of those four files and
   `core/instructions/definition-of-done.md` names the affected-test command; `npm run build:skills` regenerates the
   plugin copies with no other diff.
7. [core] Release recipe: `.fgos/config.yaml` `release.checks` carries no `--test-concurrency`; a run of
   `node scripts/run-tests.mjs test/scripts/run-tests.test.mjs` prints, on the run's existing summary output, the
   concurrency it chose and the numbers it came from (measured per-slot peak, cap, available memory); with the
   per-slot peak of the phase 3 report, 30 GB RAM and `memoryPercent: 60` the chosen value is at least 10.
   `parallelChecks` is `true` only if the phase 3 report shows Node peak plus Rust peak at most the cap; otherwise it
   stays `false` and the report says why.
8. [core] Rust layout: `cargo metadata --no-deps --format-version 1 --offline | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{let n=0;for(const p of JSON.parse(s).packages)for(const t of p.targets)if(t.kind.includes("test"))n++;console.log(n)})'`
   prints at most 120 (baseline 360); `node scripts/run-tests.mjs test/scripts/rust-test-targets.test.mjs` is green
   (every top-level `tests/*.rs` of a crate with `autotests = false` is a declared target or a `#[path]` module of its
   aggregate); for every changed crate,
   `cargo test -p <crate> -- --list 2>/dev/null | grep -c ': test$'` equals its count at the base (the phase reports
   list both), and every `cargo test ... --test <name>` named in `.github/workflows/*.yml` and in doc comments still
   resolves (`cargo test --no-run -p <crate> --test <name>` exits 0).
9. [core] Land test: `cargo test -p fgos-supervision --test land` (or its split targets together) takes at most 300 s
   wall on a machine with load under the core count, measured in phase 5's report against the same measure at the base
   (651 s in the 2026-12-11 clean run); test count unchanged.
10. [core] Clippy: `cargo clippy --locked --workspace --all-targets -- -D warnings` exits 0 at the integrated tree.
11. [core][live-proof: lead] CI: the first CI run of `ci.yml` on main after the land shows job `cargo (workspace)`
    passing step `cargo clippy` and starting step `cargo test` (`gh run view <id> --json jobs`).
12. [core] Flaky tests: `apps/fgos/src/wiring/gateway_control.rs`
    `a_build_that_succeeds_a_build_that_fails_and_a_missing_cargo_are_told_apart` passes 20 of 20 runs of
    `cargo test -p fgos --bin fgos gateway_control` with `--test-threads=16`; `head_request.rs`
    `a_planner_mailing_a_head_outside_its_row_is_refused_recipient_not_allowed` passes on a machine with no
    `head:secretary-miu` session (run with `FGOS_STATE_ROOT` pointed at an empty temp dir); `frame.rs`
    `every_section_and_placeholder_of_the_frame_contract_is_present` passes.
13. [debt-ok] `closing-block`: `node scripts/run-tests.mjs test/rust-host/closing-block.test.mjs` passes 10 of 10
    runs; if the cause is not found inside the phase, the test is left running (not skipped), row `p-5ltd7wkj7v` stays
    open with the evidence added, and the closing report names it under `## Named debt`.
14. [debt-ok] `cargo test --locked --workspace` green on CI. Reds that only appear on CI get one row each through the
    secretary, named in the closing report.

## Non-goals

- No new tool: `cargo-nextest` is not installed and is not added (listed under ideas). No rerun-once for `npm test`
  or the land gate (a new behaviour; ideas). No change to the land gate's test set (`land.gates`) or to `land.rs`
  source.
- No full-suite queue, gate seat or machine-wide serialization change: sibling `261213-0816-stop-self-congestion`
  owns those. This plan owns only what the release check selects and the Node concurrency inside it.
- No change to the lead, secretary or supervisor skills: sibling `261213-0816-fast-lane-and-unblocking` owns
  `core/skills/fgos-lead/SKILL.md` (handoff sentence below).
- No slow-file extraction of Node tests: plan `261020-1757` phase 4 owns it.
- No change to what a Node test does, no assertion removed: moving and merging tests is not weakening (design
  principle 8). No new `scripts/*.mjs` file (`test/node-files-baseline.txt` guard).
- Not making a contract JSON under `packages/<pkg>/contracts/` stop counting as a change of every crate of that
  package (three of the last 40 commits): a crate may embed it; ideas.

## Authority map

No new component, door, contract or config key: every change extends an existing owner in place.

| New thing | Model row | Note |
|---|---|---|
| selector: harness fingerprint reads are not test dependencies; a crate's `tests/`, `benches/`, `examples/` change is a test-only change; an importer edge is followed only when it is new since the map's commit | `git` | holder of the selector decision: `docs/platform/git/spec.md` §20 (2026-12-10); extends `scripts/test-affected.mjs`, `scripts/lib/test-deps.mjs`, `scripts/lib/test-dep-recorder.mjs`, `scripts/lib/git-addon-stage.mjs`; reads blobs through `src/git/inspect.mjs` `pathsAtRevision`; no new verb or flag on the selector |
| phase and unit verify name the affected-test command; whole suites at release | `supervision`, `coding-domain` | text only: the plan-contract fragment (supervision owns `scripts/plan-contract-check.mjs`), the coding task spec and verification discipline; aligns with D-ADR0086, changes no law |
| Node test run sizes its concurrency from measured memory | `session-host` | extends the run's existing cap `release.gate.memoryPercent` (`configuredMemoryPercent`, `cappedRunCommand` in `scripts/run-tests.mjs`); the release recipe drops its fixed 6 |
| one integration-test binary per crate where the files share no process-global state | `host-surface`, `config`, `event-store`, `git`, `run-supervisor` | test layout only, the work-item crate's `tests/render/main.rs` pattern; every other crate of phase 7 likewise under its owner |
| guard: no crate test file outside every target | `packaging-distribution` | one Node test `test/scripts/rust-test-targets.test.mjs` reading `cargo metadata` and each aggregate; it exists only because `autotests = false` would otherwise drop a new file silently |
| two clippy fixes, load-flaky tests, land test long pole | `git`, `session-host`, `run-supervisor`, `agent-mailbox`, `supervision`, `packaging-distribution` | fixes in place; no behaviour of product code changes |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Selector precision](phase-01-selector-precision.md) | - | scripts/test-affected.mjs, scripts/lib/test-deps.mjs, scripts/lib/test-dep-recorder.mjs, scripts/lib/git-addon-stage.mjs, scripts/run-tests.mjs, test/scripts/test-deps.test.mjs, docs/platform/git/spec.md, docs/how-to/use-fast-test-feedback-commands.md | 1 | done |
| 2 | [Verify text names the affected tests](phase-02-verify-guidance.md) | - | core/skills/_shared/plan-contract.md, core/instructions/definition-of-done.md, domains/coding/task-specs/implement-item.md, domains/coding/instructions/coding-verification-discipline.md, domains/coding/skills/fgos-coding-planning/references/verify-sync-and-gap.md, domains/coding/skills/fgos-coding-implement/references/return-mechanics.md, changelog.d/261213-0816-narrow-test-evidence.md | 1 | done |
| 3 | [Release check concurrency from memory](phase-03-release-check-concurrency.md) | 1 | scripts/run-tests.mjs, scripts/test-proof-inventory.mjs, test/scripts/run-tests.test.mjs, .fgos/config.yaml, docs/platform/run-supervisor/spec.md | 2 | done |
| 4 | [Clippy and load-flaky tests](phase-04-clippy-and-flaky-tests.md) | - | packages/session-host/rust/tests/release.rs, packages/git/rust/src/remote.rs, apps/fgos/src/wiring/gateway_control.rs, packages/run-supervisor/rust/tests/head_request.rs, packages/mailbox/rust/core/tests/frame.rs, test/rust-host/closing-block.test.mjs | 1 | done |
| 5 | [Land test long pole](phase-05-land-test-long-pole.md) | - | packages/supervision/rust/tests/land.rs, packages/supervision/rust/tests/land_* | 1 | done |
| 6 | [One test binary: large crates](phase-06-rust-binaries-large-crates.md) | 4 | test/scripts/rust-test-targets.test.mjs, apps/fgos/Cargo.toml, apps/fgos/tests/**, packages/config/rust/Cargo.toml, packages/config/rust/tests/**, packages/event-store/rust/Cargo.toml, packages/event-store/rust/tests/**, packages/git/rust/Cargo.toml, packages/git/rust/tests/**, packages/run-supervisor/rust/Cargo.toml, packages/run-supervisor/rust/tests/** | 2 | done |
| 7 | [One test binary: other crates](phase-07-rust-binaries-other-crates.md) | 4, 5, 6 | packages/mailbox/rust/store/Cargo.toml, packages/mailbox/rust/store/tests/**, packages/mailbox/rust/core/Cargo.toml, packages/mailbox/rust/core/tests/**, packages/execution/engine/Cargo.toml, packages/execution/engine/tests/**, packages/execution/rust/Cargo.toml, packages/execution/rust/tests/**, packages/process/rust/Cargo.toml, packages/process/rust/tests/**, packages/observe/rust/Cargo.toml, packages/observe/rust/tests/**, packages/identity/rust/Cargo.toml, packages/identity/rust/tests/**, packages/supervision/rust/Cargo.toml, packages/supervision/rust/tests/**, packages/holder-lock/rust/Cargo.toml, packages/holder-lock/rust/tests/**, packages/yaml-doc/rust/Cargo.toml, packages/yaml-doc/rust/tests/**, packages/distribution/rust/Cargo.toml, packages/distribution/rust/tests/**, packages/agent-context-engine/rust/Cargo.toml, packages/agent-context-engine/rust/tests/**, packages/terminal-control/rust/Cargo.toml, packages/terminal-control/rust/tests/**, packages/host-runtime/rust/Cargo.toml, packages/host-runtime/rust/tests/**, packages/session-host/rust/Cargo.toml, packages/session-host/rust/tests/**, packages/run-result/rust/Cargo.toml, packages/run-result/rust/tests/**, packages/questions/rust/Cargo.toml, packages/questions/rust/tests/**, packages/secrets/rust/Cargo.toml, packages/secrets/rust/tests/**, packages/durable-file/rust/Cargo.toml, packages/durable-file/rust/tests/**, packages/component-authority/rust/Cargo.toml, packages/component-authority/rust/tests/**, apps/fgctl/Cargo.toml, apps/fgctl/tests/**, `packages/human-gate/rust/Cargo.toml`, `packages/human-gate/rust/tests/**`, `packages/work-item/rust/Cargo.toml`, `packages/work-item/rust/tests/**`, `packages/execution/checkout/Cargo.toml`, `packages/execution/checkout/tests/**`, `packages/agent-start-context/rust/Cargo.toml`, `packages/agent-start-context/rust/tests/**`, `packages/agent-protocol/rust/Cargo.toml`, `packages/agent-protocol/rust/tests/**`, `packages/documentation/rust/Cargo.toml`, `packages/documentation/rust/tests/**` | 3 | done |
| 8 | [Integration and measurement](phase-08-integration.md) | 1, 2, 3, 4, 5, 6, 7 | plans/261213-0816-narrow-test-evidence/reports/** | 4 | done |

Footprint check: `fgos resource-check --plan plans/261213-0816-narrow-test-evidence` and
`node scripts/plan-contract-check.mjs --plan plans/261213-0816-narrow-test-evidence` were run on this draft
(2026-12-13): `resource-check: accept (8 units, 0 findings)`, waves 1: 1, 2, 4, 5; 2: 3, 6; 3: 7; 4: 8; the four
shared paths it lists (1x3, 4x6, 4x7, 5x7) are all ordered by `depends-on`; the plan check answers `ok`.
`fgos resource-check --portfolio --plan plans/261213-0816-narrow-test-evidence` accepts with 0 findings; the sibling
overlaps it reports as advice are under Risks. Re-run all three before `ready`. Wave 1 phases (1, 2, 4, 5) own
disjoint files; phase 3 waits for phase 1 because both may touch `scripts/run-tests.mjs` (phase 1 only if the
addon digest has to reach test processes through the run's environment); phases 6 and 7 wait for phases 4 and 5
because they rewrite the `tests/` trees and `Cargo.toml` of the crates phases 4 and 5 edit; phase 7 also waits for
phase 6, which adds the guard test that keeps a crate with `autotests = false` from dropping a file.

**Handoff to `261213-0816-fast-lane-and-unblocking` (owner of `core/skills/fgos-lead/SKILL.md`).** Exact sentence
proposed for the lead skill's land step (line 71 area, "Land with `fgos land <branch> [--test <path>...]`"):
"Name in `--test` the phase's own test files and the Node files `node scripts/test-affected.mjs plan --base <branch
point>` selects for the branch; never pass the whole suite; the whole `npm test` and `cargo test --workspace` run only
in `fgos release check` and at release." If that plan does not take it, the phase 8 report carries it as a named
follow-up for the secretary.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the integrated tree | fgos release check --worktree <integration worktree> | lead |

The recording run of phase 8 (`node scripts/run-tests.mjs` with `FGOS_TEST_DEP_RECORD_TO` set, then
`node scripts/test-affected.mjs build --from ... --out ...`) is a test run the lead starts outside the unit sandbox,
as the lead skill already allows for Node tests a unit cannot run; it writes only under
`.fgos/runtime/tmp/narrow-test-evidence/` and never the main checkout's map.

### Cleanup

Standing rule.

### Beyond the rule

None. No grant, component, config key, locked law or irreversible step: the recipe change is a value in
`.fgos/config.yaml` that a revert restores, and the text changes align skills with D-ADR0086.

### Split

Smallest parallel pieces (five phases by file boundary, two Rust layout phases by crate group), each a
single revertable merge; no staged compatibility releases, because every piece is a test, script or text change
whose revert is its own merge revert and touches no state outside the worktree.

## Owner questions

None. Scope fixed by the speed audit's items A5, A8, B6, B7 inside the approved goal; new mechanisms are listed
under ideas below and not planned.

### Ideas for the owner (not planned; each needs an owner choice)

1. **Rerun-once of failed files for `npm test` and the land gate.** Problem: 61 of 62 failures on 2026-12-11 passed
   alone; a red gate costs about 35 minutes and happened up to six times a night. The selector already reruns up to
   10 files once and records them as flaky. Benefit: one flake no longer restarts a 35-minute gate. A new behaviour
   on the check of record, so it is the owner's.
2. **`cargo-nextest` for `cargo test --workspace`.** Problem: binaries run one after another (26 min summed on
   2026-12-11). Benefit: per-test parallelism across binaries, probably bounded by the slowest test. A new tool in the
   toolchain and CI.
3. **`cargo clippy` in the land gate for `*.rs` lands.** Problem: two clippy errors reached main and kept CI's cargo
   job from ever running tests. Benefit: the next one is refused at land. Cost: a clippy pass per Rust land (minutes
   on a cold candidate target until the sibling plan warms it).
4. **A contract JSON reaches only the crates that embed it.** Problem: three of the last 40 commits selected 385+
   Node files for a JSON contract edit. Benefit: those drop to tens. Needs a rule for `include_str!` and runtime reads.

## Risks and rollback

- **Recall.** A narrower selection can skip a test that would fail. Guard: criterion 4 (recall at least the baseline
  282/290, every new miss judged) and the existing full-run miss audit; the whole suite still runs at release on the
  trunk tip. Rollback of phase 1 alone is its merge revert; the map in `.fgos/runtime` is run output and needs no
  revert.
- **A new test file silently not built.** With `autotests = false`, a file added later to a crate's `tests/` is built
  only if declared. The guard test of phase 6 turns that into a red test naming the file; the fix is one line in
  `tests/all.rs` or `Cargo.toml`. Sibling plans adding test files (`fast_lane.rs`, `supervise_crash.rs`, question and
  context-engine tests) meet it at their land if ours lands first.
- **Merged Rust binaries run tests of different files in one process at once.** Tests that touch process-global
  state stay in their own target (rule in phases 6 and 7); a new flake after the merge is fixed or that file is put
  back in its own target in the same phase. More tests in parallel adds load; the phase reports wall and the red count
  before and after.
- **Sibling overlaps (advice from `fgos resource-check --portfolio`; met at land, whichever lands second rebases and
  keeps both sides).** Rule for phases 6 and 7: a test file that another `ready` or `running` plan lists in its
  footprint, or names with `cargo test --test <name>`, stays in its own target in this plan (listed for a later pass),
  so no sibling's command or edit breaks.
  - `261213-0816-stop-self-congestion` phase 6 edits `scripts/run-tests.mjs`, `scripts/test-affected.mjs`,
    `test/scripts/run-tests.test.mjs` (heavy runs queue on the full-suite lock) and its phase 7
    `packages/run-supervisor/rust/tests/head_request.rs`, `core/config-standard/release.yaml`,
    `docs/platform/run-supervisor/spec.md`; it also edits `docs/platform/git/spec.md` and git, event-store,
    distribution and fgos test files. Ours: phase 1 (`test-affected.mjs`, `run-tests.mjs`, git spec), phase 3
    (`run-tests.mjs`, its test, run-supervisor spec), phase 4 (`head_request.rs`, one fixture change). Its plan says it
    leaves selector precision and `--test-concurrency` to this plan.
  - `261213-0816-land-and-run-fail-early-visible` edits `packages/git/rust/tests/land.rs` (run as `cargo test -p
    fgos-git --test land`), `packages/supervision/rust/tests/land.rs`, run-supervisor and execution-engine tests,
    `.fgos/config.yaml`, the git and run-supervisor specs. Ours: phase 5 (the supervision land test's long pole: keep
    their new tests as they are, rebase at start and before land), phases 6 and 7 (both land tests stay separate).
  - `261213-0816-fast-lane-and-unblocking` edits `core/skills/_shared/plan-contract.md` (sections 2-3),
    `domains/coding/task-specs/implement-item.md`, supervision, questions, agent-context-engine, execution-engine and
    fgos test files, `.fgos/config.yaml`, and owns `core/skills/fgos-lead/SKILL.md`. Ours: phase 2 changes only
    section 4 item 4 of the plan contract and the Verify-template of the task spec.
  - When two open branches hold the same file, the lead raises
    `fgos supervisor raise --kind coordination-help --ref plan:261213-0816-narrow-test-evidence --reason "<file> overlap"`.
- **Overlap with `261020-1757-test-governance-...`** (footprint `test/rust-host/**`, `apps/fgctl/tests/**`): phase 4
  edits `test/rust-host/closing-block.test.mjs` (its row `p-5ltd7wkj7v`), phase 7 `apps/fgctl/tests/**` (layout only).
  That plan's phase 4 does slow-file extraction in Node files; a conflict is met at land.
- **Definition-of-done text** is always-loaded doctrine (`core/instructions/definition-of-done.md`, regenerated into
  `AGENTS.md` at land). The edit changes the answer to question 5, not L5 itself, and matches D-ADR0086; if a reviewer
  reads it as a law change, phase 2 drops that one file and the closing report names it as a follow-up.
- **Single revert path:** each phase lands as one merge on main; reverting that merge (`git revert -m 1 <merge>`
  through `fgos land`) undoes it. Nothing here writes the event store, a release activation or a remote outside the
  land.
