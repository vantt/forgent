---
contract: plan-v1
title: "Each verify runs only the tests its change can affect, side by side, with a result per test"
status: draft
blockedBy: []
footprint:
  - domains/coding/**
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - core/config-schema/verify.schema.yaml
  - core/config-standard/verify.yaml
  - core/instructions/**
  - AGENTS.md
  - .fgos/instructions/effective/rules.json
  - .fgos/config.yaml
  - .config/nextest.toml
  - Cargo.lock
  - packages/agent-context-engine/shipped/core-rules.json
  - packages/host-runtime/rust/src/verify_contract.rs
  - packages/host-runtime/contracts/**
  - packages/session-host/rust/src/release.rs
  - packages/session-host/rust/src/permissions.rs
  - packages/session-host/rust/tests/**
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/**
  - packages/holder-lock/contracts/lock-registry.v1.json
  - packages/component-authority/model/doors/sql-on-store-data.yaml
  - packages/distribution/contracts/doctor-registry.v1.json
  - apps/fgos/src/wiring/unit_run_host/verify.rs
  - apps/fgos/src/wiring/doctor/packaging.rs
  - scripts/run-tests.mjs
  - scripts/lib/test-dep-recorder.mjs
  - scripts/lib/full-suite-queue.mjs
  - apps/**/tests/**
  - packages/**/tests/**
  - test/**
  - docs/how-to/use-fast-test-feedback-commands.md
  - docs/platform/component-authority/spec.md
  - docs/platform/run-supervisor/spec.md
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
  - docs/reading-map.md
  - changelog.d/261229-2303-faster-verify-by-better-test-selection.md
  - plans/261229-2303-faster-verify-by-better-test-selection/**
base: 4a6bb03a1e571325307e81fd66c12ec898372da4
source:
  - plans/discussions/ds-manamp7ukt-land-queue/DISCUSSION.md
  - p-ly3lpnt4xk
  - p-wml7z4k6zz
  - p-4kherrsc7g
  - p-tvljgdrmqy
  - p-cgys5qk6a2
created: 2026-12-29
---

# Each verify runs only the tests its change can affect, side by side, with a result per test

Mode: high-risk (it decides which tests prove a change, how a red is judged, and what a release runs). A smaller lane
would leave out either the missed tests or the callers of the old path.

"D", "P", "F" and "A" ids below are those of the discussion in `source` (sections 3 and 4).

## Outcome

- A verify runs every test its change can affect, and says why each one was chosen. Files a test embeds, reads or lists
  outside its own package count.
- Tests run side by side within one machine-wide ceiling. Every test has a result: green, red, flaky, deferred or
  skipped, missing. No verdict is guessed from printed text.
- Unit, phase, branch and release go through one action, `fgos coding verify`, at a named moment (D15).
- Any project sets this up in its own configuration, also one with neither Rust nor Node (D10, D20).
- A test already proven green still runs. What skipping it would save is recorded for the owner's later decision (D21).

## Facts checked on 2026-12-29

| Fact | Evidence |
|---|---|
| 206 runs since 2026-12-20 on fg-server: 115 ran every crate, 76 some, 15 none; cargo p50 1,547 s, p90 3,010 s; Node p50 260 s, p90 923 s | `.fgos/runtime/test-affected-runs.jsonl` |
| Cargo's `.d` file names a file embedded from outside the package, and does not name one a test reads while running | a probe crate, cargo 1.99.0 |
| `strace -f --seccomp-bpf`, set as Cargo's target `runner`, names the files read and the directories listed, also inside this sandbox | the same probe |
| Node 24's `junit` reporter gives name, suite, file, skipped and failure | a probe file |
| `cargo-nextest` and `sccache` are not installed on fg-server; the sandbox reaches crates.io and cannot write `~/.cargo` or the main checkout's `.fgos/runtime` | probed |
| A red whose merge base is its own commit is marked `inherited`, which `coding verify` counts as passed. A release checked that way would pass on red | `release.rs` `mark_origins`, `verify.rs` |
| The config schema refuses unknown keys under `verify.tests` and in a check, and accepts any moment name. The active release reads main's config | `core/config-schema/verify.schema.yaml` |
| Of the projects on fg-server only this one writes `verify.moments` or reads `FGOS_VERIFY_SCOPE`. Other machines: not checked | `~/projects/*/.fgos/config.yaml` |
| `fgos release check` was still called 47 times by heads, last on 2026-12-28 | head tickets |

**Prior art.** Reused: the `Toolchain` port, the crate graph, the Node recorder, `junit.rs`, the `full-suite` seats,
`mark_origins`, the check and moment reader. Replaced and deleted: `test-deps.json` with its lock, `refresh`, `--record`,
the reading of failing names from logs. The reuse of green checks was built and taken out (`8440da2a6c`); its lessons are
P9, and nothing here skips a green test.

impact-analysis: degraded. GitNexus answers but its index was not checked against HEAD; callers were read with `rg`.

## Approach

1. **One adapter contract** (F7). The core asks an adapter for its tests, their run as JUnit, and optionally their inputs
   and what a change reaches. What an adapter leaves out makes the core run more. Rust, Node and one adapter declared in
   configuration implement it.
2. **Which tests a change affects.** A test is chosen when a changed path is in any input list kept for it, or when the
   current import or crate graph reaches it. Using every kept list means a list from another branch can add a test and
   never drop one (F1). A test with no list, or whose runtime reads were not seen, always runs.
3. **Rust runtime reads** are seen by running test binaries under `strace` through Cargo's `runner`. Where it is missing,
   or costs more than 20% wall time on the measured set, those tests are marked "runtime reads unknown" and run on every
   change (criterion 17), unless the project declares their inputs.
4. **Results** go to one SQLite file per main checkout, append only, written once at the end of a run by the harness.
   A confined agent cannot write it and gets no new way to: the harness's own verify of the same unit records it.
5. **Reds** are compared by full test identity from a report the check writes, never from its log. A check that writes
   none is red without names, so it counts against the branch.
6. **Limits.** Test seats are machine-wide, so two verifies together stay under the ceiling (P17).

Rejected: running Rust test binaries ourselves instead of nextest (a second runner to own); an eBPF tracer (needs root);
the newest input list only (F1); a wider sandbox so agents can record results (a trust boundary for little gain);
switching `release.checks` in the same land (the active release would judge it by its old rule and pass on red).

| Risk | Level | What proves it |
|---|---|---|
| A test the change affects is not chosen | high | criterion 1 fixtures; the daily whole run lists each red the selector had left out |
| A red is read as green in the move to JUnit | high | criterion 4: one test per broken-report case |
| A release passes on red through the new path | high | phase 6: no branch to compare means every red counts, tested before any config uses it |
| Tests go red when run side by side | high | phase 8 fixes them first; nextest is turned on only by its measured rule |
| Tracing costs too much | medium | measured first in phase 2, with the fallback fixed above |
| The active release cannot read the new config | medium | phase 9 lands only what the old schema accepts, checked with the active `fgos config check` |
| The result file is damaged or two runs write at once | medium | criterion 6 |

Estimate: about 3,000 lines of source added and 1,500 removed, 2,000 of tests. No basis for a time estimate.

## Acceptance criteria

Commands run in the plan-branch worktree. `T` stands for `cargo test -p fgos-coding --test all`.

1. [core] For each sample case (a file embedded from outside the package, a file read at run time, a listed directory, an
   edited and uncommitted file) changing it chooses the test that uses it. A tracked file in no list chooses nothing and
   the reason is printed. `T selects_`
2. [core] Rust adapter: `Cargo.lock` changing only links, or a file outside any package, does not run the whole
   workspace; an added or upgraded external package does. `T rust_adapter_`
3. [core] For each test of every adapter the selector answers both questions with a reason, and the reason is in the
   metrics. `T both_answers_`
4. [core] Results come from JUnit in five kinds. A missing file, a cut file, a missing test, a duplicate name and an exit
   code that contradicts the file are never green. `T outcome_`
5. [core] The verify evidence gives the number and names of tests skipped, deferred, flaky and missing. `T evidence_`
6. [core] The four rules of D7 have tests. With the writer killed, 20 runs writing at once, or a damaged result file, the
   verify answer is the same as with an empty one. `T store_`
7. [core] The two-branch case of F1: a list recorded by branch B does not replace the list of branch A's green run.
   `T two_branches_`
8. [core] Each run records which tests could have been skipped and their time, and still runs every affected test.
   `T would_skip_`
9. [core][live-proof: supervisor] Once tests run side by side, the owner has a report: share of time skipping would save,
   p50 test time, number of same-input reruns and of contradictions. `fgos coding test report --json`
10. [core] Unit, phase, branch and release go through one verify action with the moment names of D15; the old paths are
    gone. `T moment_`; `git grep -nE 'FGOS_VERIFY_SCOPE|test-deps\.json|failing_tests' -- domains packages apps scripts`
    finds nothing.
11. [core] The run at the branch point runs only the languages with a red test and uses results already there. A flaky test
    does not shift blame. It still runs only the crates the branch chose, and a red guard is not cleared by a rerun.
    `T branch_point_`
12. [core] Three sample projects run on one fgOS build: two configured differently, one with neither Rust nor Node using
    only the declared adapter, with a result per test. No project passes the machine ceiling, also with two verifies at
    once; the numbers of section 3 row 36 are read from configuration. `T sample_projects_`
13. [core] The core names no language or language tool; a test keeps it so. `T core_is_language_neutral`
14. [core] The harness records input lists on every test run; nobody runs `refresh`. `T records_inputs_`
15. [core] The number of tests at once is configuration for every adapter. Rust: nextest measured before and after on the
    same tests, turned on when test time drops at least 30% with no new red; tests with hard deadlines are found and
    handled first. `reports/measure-nextest.md`
16. [core] Rust: sccache is chosen per check; a worker editing code does not get it; without sccache the run goes on and
    says why; measured on a new build directory. `T compile_cache_`; `reports/measure-sccache.md`
17. [debt-ok] Files read at run time are tracked for the Rust tests that are hard to track; until then those tests run on
    every change. `T runtime_reads_`

## Non-goals

- Skipping a test already proven green (D21; row p-geotwljkx4).
- A land queue (p-cafuievjnm), faster compiling itself, own adapters for Go or Python, results shared between machines,
  automatic revert.
- Narrowing the Node tests that start the `fgos` binary (A5): any linked crate changes that binary, so choosing them is
  right today. The lead opens a row with the measured share.
- Retiring `fgos release check`: heads still use it.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Adapter contract and the declared adapter | coding-pack | at: domains/coding/rust/src/test/adapter.rs; survivor: coding-pack; retired: domains/coding/rust/src/test/toolchain.rs |
| Result store, fingerprint, five outcomes | coding-pack | at: domains/coding/rust/src/test/store.rs; survivor: coding-pack; retired: domains/coding/rust/src/test/depmap.rs |
| SQL in the coding pack | sql-on-store-data | one more allowed path with its reason: test results are a cache, not store data |
| Failing tests in the check report | host-runtime | at: packages/host-runtime/rust/src/verify_contract.rs; survivor: `mark_origins`; retired: the log readers of `release.rs` |
| Moments and their default orders | coding-domain | at: domains/coding/rust/src/checks.rs; extends the existing reader |
| Test seats | holder-lock | a row in the lock registry beside `full-suite`; no new lock kind |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Settle the contracts](phase-01-contracts.md) | - | domains/coding/rust/**, domains/coding/pack.yaml, core/config-schema/verify.schema.yaml, core/config-standard/verify.yaml, packages/host-runtime/rust/src/verify_contract.rs, packages/component-authority/model/doors/sql-on-store-data.yaml, Cargo.lock | 1 | draft |
| 2 | [Rust adapter: complete inputs](phase-02-rust-adapter.md) | 1 | domains/coding/rust/src/test/adapters/rust/**, domains/coding/rust/tests/rust_adapter.rs, packages/distribution/contracts/doctor-registry.v1.json, apps/fgos/src/wiring/doctor/packaging.rs | 2 | draft |
| 3 | [Node adapter: inputs and JUnit](phase-03-node-adapter.md) | 1 | domains/coding/rust/src/test/adapters/node/**, domains/coding/rust/tests/node_adapter.rs, scripts/run-tests.mjs, scripts/lib/test-dep-recorder.mjs, test/scripts/run-tests.test.mjs, test/scripts/test-dep-recorder.test.mjs | 2 | draft |
| 4 | [Adapter declared in configuration](phase-04-declared-adapter.md) | 1 | domains/coding/rust/src/test/adapters/declared.rs, domains/coding/rust/tests/declared_adapter.rs, domains/coding/rust/tests/fixtures/declared/** | 2 | draft |
| 5 | [Selection, outcomes and the result store](phase-05-results.md) | 2, 3, 4 | domains/coding/rust/src/test/**, domains/coding/rust/src/cli.rs, domains/coding/rust/tests/**, packages/holder-lock/contracts/lock-registry.v1.json | 3 | draft |
| 6 | [One verify for every moment](phase-06-one-verify.md) | 5 | domains/coding/rust/src/verify.rs, domains/coding/rust/src/checks.rs, domains/coding/rust/src/branch_point.rs, domains/coding/rust/src/cli.rs, domains/coding/checks.yaml, domains/coding/pack.yaml, domains/coding/rust/tests/verify.rs, domains/coding/rust/tests/test_verbs.rs, packages/host-runtime/**, packages/session-host/rust/src/release.rs, packages/session-host/rust/src/permissions.rs, packages/session-host/rust/tests/**, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/**, apps/fgos/src/wiring/unit_run_host/verify.rs | 4 | draft |
| 7 | [Machine limits and sccache per check](phase-07-limits.md) | 5 | domains/coding/rust/src/test/**, domains/coding/rust/tests/limits.rs, packages/holder-lock/contracts/lock-registry.v1.json, scripts/lib/full-suite-queue.mjs, test/scripts/full-suite-queue.test.mjs, apps/fgos/src/wiring/doctor/packaging.rs | 4 | draft |
| 8 | [Tests that hold side by side, and the measurements](phase-08-parallel.md) | 6, 7 | .config/nextest.toml, apps/**/tests/**, packages/**/tests/**, test/**, plans/261229-2303-faster-verify-by-better-test-selection/reports/** | 5 | draft |
| 9 | [Integrate, configure, document](phase-09-integrate.md) | 8 | .fgos/config.yaml, AGENTS.md, core/instructions/**, domains/coding/**, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/**, docs/**, changelog.d/261229-2303-faster-verify-by-better-test-selection.md, plans/261229-2303-faster-verify-by-better-test-selection/** | 6 | draft |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <plan-branch worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| Part of criteria 10, 15 and 16 is provable only after the release is activated. The plan lands the code, the new moments beside `land`, and the nextest keys. After activation one follow-up change points `unitVerify` and `release.checks` at the new moments and removes `verify.moments.land` and the old `tests` check. Owner of the live proof: supervisor, one backlog row | asked with the approval |
| Someone with a shell on each verify machine installs `cargo-nextest` and `sccache`, after activation. No fgOS door installs a tool. Without them runs fall back and say so | asked with the approval |

### Split

One land for all code. The project's configuration has a second, small step because the active release judges main's
config with its own schema and rules; the follow-up is written and tested in phase 9.

## Owner questions

The approval question carries both items above.

## Reality check

Pending: the draft lands first, then a fresh reader and a red team read it.

## Risks and rollback

- Revert the merge commit and activate a release without it. The result file is a cache and can be deleted.
- After the follow-up config change, revert that change before activating an older release: the older one cannot read it.
- Turn nextest off by removing the three `verify.tests.rust` keys; turn sccache off by dropping the flag from the checks.
