---
contract: plan-v1
title: "A Rust test run (fgos coding test run, release check, land gate) is smarter and faster: measured first, a red run reports every red, fewer test binaries, a cheaper gate compile"
status: draft
priority: P1
blockedBy: []
footprint:
  - plans/261218-2353-rust-test-run-faster/
  - domains/coding/rust/src/test/run.rs
  - domains/coding/rust/tests/
  - .github/workflows/ci.yml
  - Cargo.toml
  - packages/supervision/rust/
  - packages/workflow/rust/
  - packages/execution/engine/
  - packages/run-supervisor/rust/
  - changelog.d/261219-0900-cargo-test-reports-every-red-target.md
source:
  - p-rqwepjefce
  - p-jiyel5iw52
  - owner request 2026-12-18 (Rust test run takes 11-20+ minutes)
base: 1419d2807ac6c3fcf399fb679d639223b9162f3c
created: 2026-12-18
---

# A Rust test run is smarter and faster

## Outcome

`fgos coding test run`, `fgos release check` and the land gate spend less CPU and wall on the Rust half, and a red
run shows every red test binary in one pass instead of one per fix cycle. Every claimed saving has a before and
after number from one protocol, recorded on the existing run line. Node-side items stay out (Node tests are being
retired); they are named follow-ups only.

Evidence base (measured 2026-12-18, owner's brief; the points this plan leans on were re-read in the tree):
- 50 recorded runs in `.fgos/runtime/test-affected-runs.jsonl`: cargo median 13.2 min, p90 21.5 min; exit 101 in 35 of 44
  cargo runs. The cargo child is spawned as `cargo test <args>` with no `--no-fail-fast`
  (`domains/coding/rust/src/test/run.rs` ~509, `env: Vec::new(), scrub: true`); the CI linux leg `ci.yml:297` lacks it,
  the macOS/Windows legs have it (`ci.yml:430`, `:502`).
- Compile and link is the cost, not test execution: `cargo test --workspace --no-run` 11-21 min; execution about
  100-200 s. CORRECTION 2026-12-19: the earlier "10838 CPU-s, test units 78%" figures were `--timings` unit durations
  (wall seconds under load 40-60), not CPU. Measured with `time -v`, a full workspace build is about 585 CPU-s but
  17 wall minutes, because other agents' builds starve it (load 65-225 on 24 cores). Contention, not compile work, is
  the main cost (phase 8). The critical path ends in fgos-execution, fgos-execution-engine, then the `fgos` bin test
  unit; its unit durations are inflated by the same load, so order of the chain holds but seconds do not.
- Prior art: `d218f347f9` ("one test binary per crate for 19 more crates") built the `tests/all.rs` pattern and the guard
  `test/scripts/rust-test-targets.test.mjs`. What is left apart in supervision and run-supervisor carries the comment "in
  the footprint of a running plan (261213-0816-fast-lane-and-unblocking)"; that plan is `done`, so the reason is stale.
  `fgos-workflow` was never converted (no `autotests = false`, 8 auto binaries). The Node rerun of failed files exists
  (`run.rs` ~597 sets `rerun.flaky`); nothing reads it.
- One-crate experiment (fgos-observe, user CPU-s): baseline 71.2; `CARGO_INCREMENTAL=0` 61.6 (-13%, target dir -43%);
  `debug=line-tables-only` 70.1 CPU but test binaries 368 -> 169 MB. Full-workspace effect NOT measured. Wall was
  unusable (load 36-60 from other agents), so CPU-s is the measure.

## Acceptance criteria

1. [core] The run line in `.fgos/runtime/test-affected-runs.jsonl` carries `cargoCpuSeconds` (user+sys of the cargo child tree) beside `cargoSeconds`; proven by the run.rs test that already owns the run-line shape.
2. [core] `reports/measure-protocol.md` fixes one protocol (what is run, under which queue, how many repeats, what is recorded) and holds a baseline for `cargo test --workspace --no-run` and the critical-path units, with a named owner for the number.
3. [core] A red cargo run through `fgos coding test run` runs every selected test binary (`--no-fail-fast`) and the run line names every failed binary; the CI linux leg passes `--no-fail-fast` too. Proven by a run.rs test over the spawn port asserting the argv.
4. [core] Test binaries with no state reason to be separate in supervision, workflow, execution-engine and run-supervisor are loaded by that crate's `tests/all.rs`; their old `[[test]]` entries and stale "running plan" comments are gone in the same change; `test/scripts/rust-test-targets.test.mjs` stays green and `cargo test -p <crate> <file name>` still selects one file's tests.
5. [core] After the merge (4), the protocol's `--no-run` CPU-s for those four crates is not higher than baseline; the measured delta is recorded. If it saves nothing, the phase reverts and says so.
6. [core] The gate-only compile environment is decided on the full workspace by the protocol: adopted (through the spawn port, or Cargo.toml only if the cache split in Risks argues for it) only if CPU-s falls and a dev/gate alternation does not force full recompiles; otherwise dropped with the numbers recorded.
7. [debt-ok] Critical-path report for fgos-execution and fgos-execution-engine (what the json! heavy tests and inline `cfg(test)` blocks cost, measured) with a go/no-go per candidate; each recommended change opens its own backlog row.
8. [debt-ok] apps/fgos lib split spike (`reports/spike-fgos-lib-split.md`): worth doing only if the spike shows more than 400 CPU-s saved on the protocol; the move itself is a follow-up row, never done here.
9. [core] Phase 7 (owner chose B, `q-tj56npvbns`): an opt-in, local, off-by-default sccache env (0.21.0 or later) through the spawn port; measured on the full workspace 2026-12-19: warm fresh-path build 381 vs 526 CPU-s (-28%), 206 of 257 Rust units hit; a concurrent-build stress check is recorded first; with the switch off the run is identical to today.
10. [core] Phase 8: every fgOS cargo spawn (test run, release check, land gate) takes a slot from one machine-wide limit and runs with a bounded job count; the before and after wall under comparable load is recorded, and the phase reverts if wall does not improve.
11. [debt-ok] Agents' raw `cargo` outside the fgOS doors stays uncontrolled; one backlog row names the options (PATH wrapper, sandbox rule).
12. [core] Phase 9: the cost of `cargo check`, `check --all-targets`, `clippy` and `test --no-run` is measured on two crates and after a one-line edit (CPU-s, protocol), and the coding domain's procedure unit `domains/coding/instructions/coding-verification-discipline.md` (cited by the implement skill; not `core/instructions`, not AGENTS.md) carries a short ladder "check while editing, test once when done; no hand-run `--workspace` or `--release`", with an anchor phrase asserted by name by an automated check.
13. [debt-ok] The hook that blocks `cargo build|test --workspace` and `cargo build --release` in agent shells is one backlog row with its owner question (shared configuration, trust boundary); not done here.
14. [core][live-proof: lead] After the next activated release, the protocol re-run on the activated `fgos` shows `--no-fail-fast` behaviour on `fgos coding test run`; recorded as one named follow-up, never a blocker.

## Non-goals

- A shared cross-machine compile cache, or sccache on by default: the owner chose the local opt-in option (phase 7).

- Any Node-side change (selector dependency map 1212 commits stale, node rerun, readers of node `rerun.flaky`): named follow-ups for the Node retirement work.
- Automatic retry of a red cargo run, and flaky-test visibility for cargo. Decision: not now. `--no-fail-fast` plus the failed-binary list on the run line is the smaller change that removes the repeated-compile cost; a retry would add a mechanism with no evidence yet (RUL104). If the failed-binary lists show one binary flipping between runs, that is the evidence for a follow-up row.
- Splitting apps/fgos into lib plus bin (spike only, criterion 8).
- Merging tests that call `std::env::set_var` or re-exec `current_exe` (they stay separate binaries).
- Changing the selector's reverse-dependency closure.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `cargoCpuSeconds` on the run line | runner | extends the existing run line, no second metrics mechanism; survivor: runner; retired: none |
| `--no-fail-fast` and gate-only env on the cargo child | runner | through the existing spawn port in `run.rs`; survivor: runner; retired: none |
| merged test binaries (`tests/all.rs`) | runner | the layout is the existing all.rs pattern (`d218f347f9`); survivor: the per-crate `all.rs`; retired: the per-file `[[test]]` entries listed in phase 3 |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Measurement: CPU-s on the run line and one protocol](phase-01-measure.md) | - | domains/coding/rust/src/test/run.rs, domains/coding/rust/tests/, plans/261218-2353-rust-test-run-faster/reports/measure-protocol.md | 1 | draft |
| 2 | [A red cargo run reports every red binary](phase-02-no-fail-fast.md) | 1 | domains/coding/rust/src/test/run.rs, domains/coding/rust/tests/, .github/workflows/ci.yml, changelog.d/261219-0900-cargo-test-reports-every-red-target.md | 2 | draft |
| 3 | [Merge test binaries with no state reason to be apart](phase-03-merge-binaries.md) | 1 | packages/supervision/rust/, packages/workflow/rust/, packages/execution/engine/, packages/run-supervisor/rust/ | 2 | draft |
| 4 | [Gate-only cargo compile environment, decided by measurement](phase-04-gate-env.md) | 2, 3, 8 | domains/coding/rust/src/test/run.rs, domains/coding/rust/tests/, Cargo.toml | 4 | draft |
| 5 | [Critical-path report: fgos-execution and engine](phase-05-critical-path.md) | 3 | plans/261218-2353-rust-test-run-faster/reports/critical-path.md | 3 | draft |
| 6 | [apps/fgos lib split spike](phase-06-fgos-lib-spike.md) | 1 | plans/261218-2353-rust-test-run-faster/reports/spike-fgos-lib-split.md | 2 | draft |
| 7 | [Content-addressed compile cache (sccache): opt-in local cache, owner chose B; dev profile line tables](phase-07-content-addressed-cache.md) | 4, 8 | plans/261218-2353-rust-test-run-faster/phase-07-content-addressed-cache.md, Cargo.toml, domains/coding/rust/src/test/run.rs, domains/coding/rust/tests/, packages/distribution/contracts/doctor-registry.v1.json, changelog.d/261219-1400-opt-in-local-compile-cache.md | 5 | draft |
| 8 | [Cap concurrent cargo builds on the machine (contention, the measured bottleneck)](phase-08-cap-concurrent-builds.md) | 2 | domains/coding/rust/src/test/run.rs, domains/coding/rust/tests/, changelog.d/261219-1400-cargo-builds-wait-for-a-slot.md | 3 | draft |
| 9 | [A cheap compile loop for coding agents: check before build or test (domain doctrine)](phase-09-compile-loop-ladder.md) | 1 | domains/coding/instructions/coding-verification-discipline.md, domains/coding/skills/fgos-coding-implement/SKILL.md, domains/coding/task-specs/implement-item.md, plans/261218-2353-rust-test-run-faster/reports/compile-loop.md, changelog.d/261219-1500-coding-compile-loop-ladder.md | 3 | draft |

Phase 9 touches no Rust source: it measures and writes the rule into the coding domain's procedure unit and implement
skill (placement: the rule only matters while coding work runs, so not core; and it is an implementer step, so not
AGENTS.md prose).

Phase 8 is the highest-value phase after the 2026-12-19 measurement (a 585 CPU-s workspace build took 17 wall minutes
at load 65-225); it runs in wave 3, after phase 2 on `run.rs` (one writer per wave: phase 2, then 8 in wave 3, then 4 in wave 4, then 7
in wave 5).

Order is (saving)/(effort): phase 2 is the cheapest and removes whole repeated compiles (35 of 44 runs red); phase 3 is
mechanical with an existing pattern; phase 4 is the largest per-build saving but needs the protocol and phase 3's
binaries settled first (one authority for the number); phases 5 and 6 are reports. `run.rs` has one writer per wave:
phase 1 (wave 1), phase 2 (wave 2), phase 4 (wave 3). Shared files: root `Cargo.toml` only phase 4; `ci.yml` only
phase 2; the per-crate `Cargo.toml` files only phase 3. Phase 6 runs in wave 2 but is an experiment on a throw-away
branch and a report, so it adds no tree collision.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| baseline and after-measure of the workspace compile under the full-suite queue | fgos coding test run --base origin/main | lead |
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |

The phase 1 author confirms with `fgos coding test run --help` which flag gives the full workspace compile under the
queue; if the first row's argv cannot do it, the row is rewritten with the one that can before `ready`.

### Cleanup
Standing rule.

### Beyond the rule
None. The gate-only env is a trust-neutral tooling choice, decided by the phase 4 measurement and reported. If the
measurement shows dev/gate alternation forces recompiles and only a workspace-wide `Cargo.toml` change helps, that
changes developers' debugging; the lead then asks one batched owner question in the five-part form and parks only
phase 4.

### Split
Small reversible phases (cost of being wrong is low, each is one revert), run in the waves above because phases 2 and 3
touch disjoint files; no staged-release shims: the old `[[test]]` entries are removed in the same change as the merge (L10).

## Owner questions

One, answered: `q-tj56npvbns` (phase 7, sandbox boundary), owner answer B (local opt-in cache), 2026-12-19. Nothing parked.

## Risks and rollback

- Merging binaries shares a process, so hidden global state (env, cwd, umask, ports) can make a test flaky. Mitigation:
  grep each file for `set_var`, `current_exe`, `set_current_dir`, `umask`, fixed ports before merging; keep those apart.
  Rollback: revert phase 3's commit (Cargo.toml and tests move together).
- `CARGO_INCREMENTAL=0` or a changed debug level in the gate only changes cargo fingerprints, so a dev run and a gate
  run in the same target dir recompile each other's workspace crates. Mitigation: measure alternation in phase 4.
  Rollback: revert phase 4.
- `--no-fail-fast` makes a red run longer (it runs everything). Accepted: it removes the repeated compiles, and the CI
  macOS/Windows legs already do it.
- The cargo CPU number comes from child rusage: a unix field, absent elsewhere.
- Single revert path: each phase is one commit on the plan branch.
