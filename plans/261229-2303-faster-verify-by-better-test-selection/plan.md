---
contract: plan-v1
title: "Each verify runs only the tests its change can affect, side by side, with a result per test"
status: running
blockedBy: []
lead: lead:SUPERVISOR
host: fg-server2-jdp2bv
footprint:
  - domains/coding/**
  - .agents/skills/**
  - .claude/skills/**
  - plugins/fgOS/skills/**
  - core/config-schema/verify.schema.yaml
  - core/config-standard/verify.yaml
  - core/instructions/**
  - core/skills/_shared/coding-worker-contract.md
  - AGENTS.md
  - .fgos/instructions/effective/rules.json
  - .config/nextest.toml
  - Cargo.lock
  - packages/agent-context-engine/shipped/core-rules.json
  - packages/host-runtime/rust/**
  - packages/host-runtime/contracts/**
  - packages/session-host/rust/src/release.rs
  - packages/session-host/rust/tests/**
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/**
  - packages/execution/engine/src/unit_run/verify.rs
  - packages/holder-lock/contracts/lock-registry.v1.json
  - packages/component-authority/model/**
  - packages/distribution/contracts/doctor-registry.v1.json
  - apps/fgos/src/wiring/unit_run_host/verify.rs
  - apps/fgos/src/wiring/doctor/packaging.rs
  - apps/fgos/src/wiring/doctor/mod.rs
  - scripts/run-tests.mjs
  - scripts/lib/test-dep-recorder.mjs
  - scripts/lib/full-suite-queue.mjs
  - scripts/lib/git-one-door-declarations.v1.json
  - apps/**/tests/**
  - packages/**/tests/**
  - test/**
  - docs/how-to/use-fast-test-feedback-commands.md
  - docs/how-to/install-fgos-in-a-project-and-use-doctor.md
  - docs/platform/component-authority/spec.md
  - docs/platform/run-supervisor/spec.md
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
  - docs/reading-map.md
  - changelog.d/261229-2303-faster-verify-by-better-test-selection.md
  - plans/261229-2303-faster-verify-by-better-test-selection/**
base: 914dae38727755d174686f913be5881110c14699
source:
  - plans/discussions/ds-manamp7ukt-land-queue/DISCUSSION.md
  - p-ly3lpnt4xk
  - p-wml7z4k6zz
  - p-4kherrsc7g
  - p-tvljgdrmqy
  - p-cgys5qk6a2
keepOpen:
  - p-4kherrsc7g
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
- Unit, phase, branch and release can go through one action, `fgos coding verify`, at a named moment (D15). This project
  switches to it after activation, by the follow-up below.
- Any project sets this up in its own configuration, also one with neither Rust nor Node (D10, D20).
- A test already proven green still runs. What skipping it would save is recorded for the owner's later decision (D21).

## Facts checked on 2026-12-29

| Fact | Evidence |
|---|---|
| 206 runs since 2026-12-20 on fg-server: 115 ran every crate, 76 some, 15 none; cargo p50 1,547 s, p90 3,010 s; Node p50 260 s, p90 923 s. 40 of 145 Node runs went green only after a rerun | `.fgos/runtime/test-affected-runs.jsonl` |
| Cargo's `.d` file names a file embedded from outside the package. An integration test's own `.d` does not name what a linked crate, or a binary it starts, embeds. A build script's inputs are only in its `rerun-if-changed` lines | probe crates; `packages/store/rust/core/build.rs` |
| `strace -f --seccomp-bpf` as Cargo's target `runner` names files read and directories listed. A test that itself traces fails under it, and it waits for processes a test leaves behind | probe crates; `packages/git/rust/tests/land_crash_matrix.rs` |
| nextest honours that runner, one process per test. It wrote its report under `<workspace root>/target/nextest`, not under `CARGO_TARGET_DIR`, and left the old report in place after a compile error | probe, nextest 0.9.154 |
| Node's own `junit` reporter gives no failure for a parent test that fails after a green child, nor for a failing suite hook. Its event stream does | probe |
| `cargo-nextest` and `sccache` are not installed on fg-server. A worker's sandbox sets Cargo offline on purpose | `resolver.rs` `toolchain_cache_resources` |
| The harness runs a unit's verify outside the sandbox, within `runner.timeoutMs` (35 minutes). The worker also runs the same command inside, where the main checkout is read-only | `unit_run/run.rs` `verify_unit`; `coding-worker-contract.md` |
| Plain `fgos` runs the activated release. `verify.*` is read from the main checkout, never from the branch | AGENTS.md; `verify.schema.yaml` |
| A red whose merge base is its own commit is marked `inherited`, which `coding verify` counts as passed | `release.rs` `mark_origins` |
| Release checks, the daily whole run and `release check` count on "no change against the base runs everything" | `plan.rs`; `.fgos/config.yaml`; `scripts/nightly-full-suite.mjs` |
| Main is shared by several machines, each with its own active release | `.fgos/config.yaml` notes |

**Prior art.** Reused: the `Toolchain` port, the crate graph and its package rule, the Node recorder, `junit.rs`, the
`full-suite` seats, `mark_origins`, the check and moment reader. Replaced and deleted: `test-deps.json` with its lock,
`refresh`, `--record`, the reading of failing names from logs. The reuse of green checks was built and taken out
(`8440da2a6c`); its lessons are P9, and nothing here skips a green test.

impact-analysis: degraded. GitNexus answers but its index was not checked against HEAD; callers were read with `rg`.

## Approach

1. **One adapter contract** (F7). The core asks an adapter for its tests, their run as JUnit, and optionally their inputs
   and what a change reaches. What an adapter leaves out makes the core run more. Rust, Node and one adapter declared in
   configuration implement it.
2. **Which tests a change affects.** The union of three sources, so a new source can only add tests:
   - today's rules: a path in a crate, or beside it in its package, changes that crate and everything that links it; the
     import graph for Node;
   - compile inputs: a crate, library or binary, whose `.d` files or build script name the path counts as changed;
   - every input list kept for the test, whichever branch recorded it (F1). A test that starts a workspace binary depends
     on that binary's crate.
3. **When a list can be trusted** (D7: not sure means run). A list is complete only when it comes from a green,
   unfiltered run of the whole unit. Any other list may add tests but is not complete. A test runs on every change when it
   has no complete list, or when no complete list was recorded with the same inputs (code, content of files read,
   names in listed directories) as the merge base.
4. **No change against the base runs everything**, as today.
5. **Rust runtime reads** are seen by running test binaries under `strace` through Cargo's `runner`. The fallback is per
   binary: one that is much slower, goes red or uses tracing itself runs untraced, its runtime reads are unknown, and it
   runs on every change (criterion 17). Without `strace` the same holds for every binary where the test or
   any workspace crate it links starts programs, reads files or opens sockets.
6. **Results** go to one SQLite file per main checkout, append only, written once at the end of a run by the harness. A
   sandboxed run cannot write it, gets no new way to, and says so in one line.
7. **Reds** are compared by full test identity from a report each check writes, never from its log. A check that writes
   none is red without names, so it counts against the branch.
8. **Two releases live side by side** from the land until every machine has activated the new one. So this land changes no
   project configuration, and the new code still speaks the old forms: `run-tests.mjs` also writes the failed-files list,
   the Node adapter reads that list when a tree has no JUnit, the report keeps `testsRun` on the same line as the new
   fields, `land` is read as the old name of `before-land`, and the old scope variable is still read.

Rejected: running Rust test binaries ourselves instead of nextest (a second runner to own); an eBPF tracer (needs root);
the newest input list only (F1); lists instead of the package rule (a red team showed tests that start `fgos` would be
missed); a wider sandbox so agents can record results; letting agents install tools by switching off the sandbox's
offline setting; changing project configuration in the same land.

| Risk | Level | What proves it |
|---|---|---|
| A test the change affects is not chosen | high | criterion 1 fixtures; the daily whole run names each red the selector had left out |
| A red is read as green in the move to JUnit | high | criterion 4: one test per broken-report case |
| A release passes on red | high | phases 8 and 10: named tests for "no change runs everything" and "no branch to compare means every red counts" |
| Old release with new files, or new release with old trees, turns branches red | high | criterion 10 mix tests; phase 12 runs the active release on the branch |
| Tests go red when run side by side | high | phase 11 finds and fixes them; nextest is turned on only by its measured rule |
| Tracing costs too much or breaks tests | medium | phase 3 measures the whole set before the adapter is written |
| Lists are out of date after other machines land code | medium | the test then runs; the metrics count how often |
| Seats block one another | medium | criterion 12 with real processes, nested runs included |

Estimate: about 3,500 lines of source added and 1,500 removed, 2,500 of tests. No basis for a time estimate.

## Acceptance criteria

`T` stands for `cargo test -p fgos-coding --test all` in the plan-branch worktree. Every filter must report at least one
test run by this plan; zero tests is a red. Numbers 1 to 17 are the discussion's; 18 to 20 are the parts of 10, 15 and 16
that need the activated release.

1. [core] For each sample case (a file embedded from outside the package, a file read at run time, a listed directory, an
   edited and uncommitted file) changing it chooses the test that uses it. Also: a file embedded in a binary the test
   starts, a build script's input, and a new file found through `git ls-files`. A tracked file in no list chooses nothing
   and the reason is printed. `T select_inputs_`
2. [core] Rust adapter: `Cargo.lock` changing only links, or a file outside any package, does not run the whole
   workspace; an added or upgraded external package does. `T rust_adapter_`
3. [core] For each test of every adapter the selector answers both questions with a reason, and the reason is in the
   metrics. `T both_answers_`
4. [core] Results come from JUnit in five kinds. A missing file, a cut file, a missing test, a duplicate name and an exit
   code that contradicts the file are never green. `T outcomes_`
5. [core] The verify evidence gives the number and names of tests skipped, deferred, flaky and missing.
   `T evidence_names_`
6. [core] The four rules of D7 have tests. With the writer killed, 20 runs writing at once, or a damaged result file, the
   verify answer is the same as with an empty one. `T result_store_`
7. [core] The two-branch case of F1: a list recorded by branch B does not replace the list of branch A's green run.
   `T two_branches_`
8. [core] Each run records which tests could have been skipped and their time, and still runs every affected test.
   `T would_skip_`
9. [core][live-proof: supervisor] Once tests run side by side, the owner has a report: share of time skipping would save,
   p50 test time, number of same-input reruns and of contradictions. `fgos coding test report --json`
10. [core] Unit, phase, branch and release run through one verify action with the moment names of D15, shown in fixture
    projects by the built binary; the names read from logs are gone. Old release with new files and new release with old
    trees both judge a red correctly. `T moments_by_name_`; `T release_mix_`
11. [core] The run at the branch point runs only the languages with a red test and uses results already there. A flaky test
    does not shift blame. It still runs only the crates the branch chose, and a red guard is not cleared by a rerun.
    `T compare_at_base_`
12. [core] Three sample projects run on one fgOS build: two configured differently, one with neither Rust nor Node using
    only the declared adapter, with a result per test. No project passes the machine ceiling, also with two verifies at
    once; the numbers of section 3 row 36 are read from configuration. `T sample_projects_`; `T limits_`
13. [core] The core names no language or language tool; a test keeps it so. `T core_is_language_neutral`
14. [core] The harness records input lists on every test run; nobody runs `refresh`. `T records_inputs_`
15. [core] The number of tests at once is configuration for every adapter, passed to nextest as well. Tests with hard
    deadlines are found and handled before anything is turned on. `T parallel_setting_`; `reports/parallel-census.md`
16. [core] Rust: sccache is chosen per check; a worker editing code does not get it; without sccache the run goes on and
    says why. `T compile_cache_per_check_`
17. [debt-ok] Files read at run time are tracked for the Rust tests that are hard to track; until then those tests run on
    every change. `T runtime_reads_`
18. [core][live-proof: supervisor] Criterion 10 in this project: `unitVerify` and `release.checks` use the moments, and
    the old names and formats are removed.
19. [core][live-proof: supervisor] Criterion 15: nextest measured before and after on the same tests, turned on when test
    time drops at least 30% with no new red.
20. [core][live-proof: supervisor] Criterion 16: sccache measured on a new build directory.

## Non-goals

- Skipping a test already proven green (D21; row p-geotwljkx4).
- A land queue (p-cafuievjnm), faster compiling itself, own adapters for Go or Python, results shared between machines,
  automatic revert.
- Narrowing the Node tests that start the `fgos` binary (A5): any linked crate changes that binary, so choosing them is
  right today. The lead opens a row with the measured share.
- Retiring `fgos release check`: heads called it 47 times on fg-server, last on 2026-12-28.
- A second gate seat, or tickets without one: the seat also guards the machine's free disk and memory.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Adapter contract and the declared adapter | coding-pack | at: domains/coding/rust/src/test/adapter.rs; survivor: coding-pack; retired: domains/coding/rust/src/test/toolchain.rs |
| Result store, fingerprint, five outcomes | coding-pack | at: domains/coding/rust/src/test/store.rs (no row in the SQL door, whose scan skips `test/` directories); survivor: coding-pack; retired: domains/coding/rust/src/test/depmap.rs |
| SQL in the coding pack | sql-on-store-data | one more allowed path with its reason: test results are a cache, not store data |
| Failing tests in the check report | host-runtime | at: packages/host-runtime/rust/src/verify_contract.rs; survivor: `mark_origins`; retired: the log readers of `release.rs` |
| Moments and their default orders | coding-pack | at: domains/coding/rust/src/checks.rs; extends the existing reader |
| Test seats | holder-lock | a row in the lock registry beside `full-suite`; no new lock kind |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Split code and tests by language](phase-01-split-by-language.md) | - | domains/coding/rust/**, scripts/lib/git-one-door-declarations.v1.json | 1 | done |
| 2 | [Contracts and configuration keys](phase-02-contracts.md) | 1 | domains/coding/**, core/config-schema/verify.schema.yaml, core/config-standard/verify.yaml, packages/host-runtime/rust/**, packages/execution/engine/src/unit_run/verify.rs, packages/component-authority/model/**, scripts/lib/git-one-door-declarations.v1.json, test/architecture.test.mjs, Cargo.lock | 2 | parked |
| 3 | [Measure tracing](phase-03-measure-tracing.md) | - | plans/261229-2303-faster-verify-by-better-test-selection/reports/tracing/** | 1 | done |
| 4 | [Rust adapter: complete inputs](phase-04-rust-adapter.md) | 2, 3 | domains/coding/rust/src/test/adapters/rust/**, domains/coding/rust/tests/rust_adapter.rs, packages/distribution/contracts/doctor-registry.v1.json, apps/fgos/src/wiring/doctor/packaging.rs, apps/fgos/src/wiring/doctor/mod.rs, docs/platform/packaging-distribution/contracts/setup-doctor-registry.md, docs/how-to/install-fgos-in-a-project-and-use-doctor.md | 3 | done |
| 5 | [Node adapter: inputs and JUnit](phase-05-node-adapter.md) | 2 | domains/coding/rust/src/test/adapters/node/**, domains/coding/rust/tests/node_adapter.rs, scripts/run-tests.mjs, scripts/lib/test-dep-recorder.mjs, test/scripts/run-tests.test.mjs, test/scripts/test-dep-recorder.test.mjs, plans/261229-2303-faster-verify-by-better-test-selection/reports/node-recording.md | 3 | done |
| 6 | [Adapter declared in configuration](phase-06-declared-adapter.md) | 2 | domains/coding/rust/src/test/adapters/declared.rs, domains/coding/rust/tests/declared_adapter.rs, domains/coding/rust/tests/fixtures/declared/** | 3 | done |
| 7 | [Outcomes, fingerprint and result store](phase-07-results.md) | 4, 5, 6 | domains/coding/rust/** | 4 | parked |
| 8 | [Selection, reasons and the end of the old map](phase-08-selection.md) | 7 | domains/coding/rust/**, domains/coding/pack.yaml, packages/holder-lock/contracts/lock-registry.v1.json, scripts/lib/git-one-door-declarations.v1.json | 5 | parked |
| 9 | [Machine limits and sccache per check](phase-09-limits.md) | 8 | domains/coding/rust/**, packages/holder-lock/contracts/lock-registry.v1.json, scripts/lib/full-suite-queue.mjs, scripts/run-tests.mjs, test/scripts/full-suite-queue.test.mjs, test/scripts/run-tests.test.mjs, packages/distribution/contracts/doctor-registry.v1.json, docs/platform/packaging-distribution/contracts/setup-doctor-registry.md, docs/how-to/install-fgos-in-a-project-and-use-doctor.md, apps/fgos/src/wiring/doctor/packaging.rs | 6 | parked |
| 10 | [One verify for every moment](phase-10-one-verify.md) | 9 | domains/coding/**, packages/host-runtime/**, packages/session-host/rust/src/release.rs, packages/session-host/rust/tests/**, packages/run-supervisor/rust/src/head_request.rs, packages/run-supervisor/rust/tests/**, apps/fgos/src/wiring/unit_run_host/verify.rs, scripts/run-tests.mjs, test/scripts/run-tests.test.mjs | 7 | parked |
| 11 | [Tests that hold side by side](phase-11-side-by-side.md) | 1 | .config/nextest.toml, apps/**/tests/**, packages/**/tests/**, plans/261229-2303-faster-verify-by-better-test-selection/reports/** | 4 | parked |
| 12 | [Integrate, document, hand over the follow-up](phase-12-integrate.md) | 10, 11 | domains/coding/**, core/instructions/**, core/skills/_shared/coding-worker-contract.md, AGENTS.md, .fgos/instructions/effective/rules.json, packages/agent-context-engine/shipped/core-rules.json, .agents/skills/**, .claude/skills/**, plugins/fgOS/skills/**, docs/**, changelog.d/261229-2303-faster-verify-by-better-test-selection.md, plans/261229-2303-faster-verify-by-better-test-selection/** | 8 | parked |

**What a phase runs.** Plain `fgos` is the active release, so a phase proves its own code with `cargo test` and with
`npm run fgos:dev -- coding test ...`, and proves it broke nothing with the active `fgos coding test run --base <plan
branch>`. Whole-set and timing runs are the `verify` of a unit, which the harness runs outside the sandbox.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| tracing measurement (phase 3) and side-by-side census (phase 11), each run its own unit under 35 minutes | fgos run --unit <unit file in reports/> --worktree <phase worktree> | lead |
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <plan-branch worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| Parts of criteria 10, 15 and 16 are proven after activation (criteria 18 to 20), through backlog rows the supervisor owns | q-p7iwnbrvq2 |
| Someone with a shell installs `cargo-nextest` and `sccache` on each verify machine, after activation. Until then runs fall back and say so | q-p7iwnbrvq2 |

### Split

Two lands for the code, with no configuration change (owner, 2026-12-30): land 1 after phase 8 (phases 1-8, the first
usable state), land 2 after phase 12. Before land 1: the old-release compatibility check of phase 10 (`release_mix_`), a
full recording run on this repository showing verify is not slower, and a full `fgos coding verify`; a failed gate means no
land. The owner approved (2026-12-30 22:45) activating the release on this machine right after a clean land 1.

One follow-up after every machine has activated the release. The old and new release share main in between, and only old
forms kept in the code make that safe.

## The follow-up, after activation

Two backlog rows, opened at close. Steps 1 to 3: due 24 hours after the release is activated here, waiting on the
supervisor. Step 4 is a small code change, so its row becomes a plan of its own. In order:

1. Every machine that shares this origin runs the new release: each one's supervisor confirms by mail with its
   `fgos --version`. Before that, nothing below may land.
2. Land the prepared configuration (`reports/config-after-activation.yaml`): the four moments, their checks, `unitVerify`,
   `release.checks`, `verify.tests.rust.untraced`; `land` and the old `tests` check go.
3. When the tools are installed: measure nextest and sccache, turn nextest on by the 30% rule, write the owner's report of
   criterion 9.
4. When no live branch and no merge base in use is older than this plan's land: remove the old forms of Approach 8.

## Owner questions

- q-p7iwnbrvq2, approved 2026-12-29: run this plan on fg-server once the review is done.

## Reality check

Reader: three fresh agents that did not write the plan, on the draft at `e34ad7c353`: a reality-check reader, a red team and
a cold reader in the lead's place. A fourth fresh agent rechecked every fix on `5bf41a6e43`; its findings are the last rows. It then
checked the result on `6cc19614df` and said the plan may go ready once its last two findings were fixed as it worded them.
Worst case: right after a land from another machine, the lists of the tests that use the changed files no longer match, so
those tests run until one green run here records them again; at the limit that is a whole Rust set, p50 26 minutes of cargo, which
115 of 206 runs already do today. The longest cargo run on record is 70 minutes, but a waiting
run gets test seats after about five minutes, except behind a command that can only run everything.
Not checked: tracing cost and nextest or sccache gain on this repo (phase 3 and the follow-up measure them); macOS and
Windows; configuration of projects on other machines; the state of fg-server2.

| finding | disposition |
|---|---|
| A file embedded in the `fgos` binary, or read by a build script, no longer reaches the tests that start it | accepted: today's package rule stays; lists and compile inputs only add (Approach 2, criterion 1) |
| Removing the failed-files list breaks the old release with the new runner, and old branches with the new release | accepted: both forms are written and read until the follow-up (Approach 8, criterion 10) |
| The branch's own red could be reused as the branch point's result | accepted: only a result recorded on a clean tree at that commit counts (phase 10) |
| The follow-up waits for one machine, main is shared by several | accepted: every machine confirms first (follow-up step 1) |
| Tracing breaks tests that trace, waits for processes left behind, and logs can overwrite each other | accepted: per-binary fallback, one log per process, whole set measured first (phases 3 and 4) |
| Dropping tracing would run every Rust test on every change, against criterion 2 | accepted: fallback is per binary, and source scan where `strace` is missing |
| Partial or outdated lists counted as full | accepted: Approach 3 |
| "No change runs everything" was not carried over | accepted: Approach 4, a named test in phase 8 |
| Seats held while compiling, no bound for sandboxed or `npm test` runs, nested runs could wait for their parent | accepted: phase 9 fixes order, inheritance and each of these cases |
| Half the ceiling as default slows Node | accepted: default is three quarters |
| Tickets without a gate seat lose the free disk and memory check | accepted: that step is dropped, the seat stays |
| Old supervisors reject new report lines and still set the old scope variable | accepted: same line as `testsRun`, old variable still read |
| New files seen only through `git ls-files` are missed | accepted: phase 5 |
| Verify on the branch does not test the branch's configuration, and `.fgos/config.yaml` is dirty in the main checkout | accepted: configuration moved to the follow-up, proven in a fixture project |
| Workers cannot write evidence when they run the unit's verify themselves | accepted: for `after-unit` and `after-phase` that is a note, not a refusal (phase 10) |
| Installing tools and whole-set runs do not work in the sandbox | accepted: no agent installs tools; whole-set runs are host-run units |
| Verification commands used the active release | accepted: "What a phase runs" |
| nextest's report is elsewhere, and an old one survives a compile error | accepted: phase 4 |
| Bridge between old core and new adapters, files missing from footprints, phases 6 and 7 colliding | accepted: phases split and put in sequence, footprints widened |
| "Missing" needs test names; ignored tests; Node's reporter loses failures | accepted: phases 2, 4, 5 |
| Reports shared by checks; evidence for an uncommitted tree under the committed tree's key | accepted: phase 10 |
| Declared adapter's registration and `inputs` shape open | accepted: phase 2 |
| Test filters matched existing tests; the grep matched test names | accepted: new prefixes, a count above zero, grep dropped |
| Phases 1 and 5 too large | accepted: nine phases became twelve |
| Criteria 10, 15, 16 lacked the live mark | accepted: criteria 18 to 20 |
| Authority row for moments | accepted: `coding-pack` |
| Recheck: tests that trace go red between activation and the follow-up | accepted: red under the trace runs again untraced, and is remembered (phase 4) |
| Recheck: "newest list" let another branch's run push a test back to "always run" | accepted: any list recorded with the same inputs counts |
| Recheck: a scan of the test's own sources misses reads in linked crates | accepted: linked crates are scanned too |
| Recheck: old runner's file-level red could read as trunk red | accepted: it is a red without names (phases 5 and 10) |
| Recheck: new wording of existing keys breaks the committed-config test | accepted: wording stays until follow-up step 4 (phase 2) |
| Recheck: files missing from phases 2, 4 and 9 | accepted: footprints widened |
| Recheck: a long wait for seats can end a unit's 35 minutes | accepted: work in batches, seats given back (phase 9) |
| Recheck: a dirty tree on its own merge base; old supervisors reading logs | accepted: phase 10 steps 5 and 6 |
| Recheck: removing old forms is code, not configuration | accepted: its own row; the closing report tells the owner |
| Second recheck: every red would have switched tracing off for good | accepted: only red traced and green untraced, for that compiled binary (phases 4 and 7) |
| Second recheck: a list with the same code misses files another machine added | accepted: all inputs must match (Approach 3, phase 8) |
| Second recheck: batches drop the Node runner's whole-run guards | accepted: a whole run is one batch (phase 9) |
| Recheck: scan does not write, inline tests, a filter, plain test commands | accepted: phases 1, 8, 9, 11, 12 |

## Risks and rollback

- Before the follow-up: revert the land commit; both releases read the reverted tree. The result file is a cache.
- After follow-up step 2: revert the configuration on main and let every machine take it before any of them goes back to an
  older release.
- After follow-up step 4: an older release can no longer judge new trees; go back only by reverting step 4 first.
- On the plan branch, phase merges are reverted in reverse order.

## Delivered 2026-12-31: option A (owner approval)

The speed investigation replaced phase 8 as the way to speed: Rust tests run side by side under nextest at 24 on the released
selection. Landed 381b7a0dd9 (code) and 0426a768fe (config); release e0cfa37602e3 activated here; fg-server activated by the
owner. Full Rust suite on this machine: 837 s with nextest, 2583 s with cargo test in the same day release check. Phases 7-8
are stopped and kept on the local branches p07 and p08; 9 and 10 are deferred. Next (not yet approved): option B of
reports/speed-investigation/result.md.

## Owner decisions, 2027-01-01

- Finish the plan in full (all 20 criteria).
- Phase 8 (answer "A" in chat): input lists are recorded only by the nightly full run, not by every run; a test with no list is selected by the rule in use today. This narrows criterion 14 ("the harness records input lists on every test run") to the nightly full run. Reason: recording with strace made verify slower (full 1,919 s to 3,208 s; documentation only 210 s to 3,174 s).
