---
contract: plan-v1
title: "Windows CI goes green and blocks the release like Linux and macOS"
status: draft
priority: P1
blockedBy: []
footprint:
  - plans/261220-1626-windows-ci-green/**
  - packages/config/**
  - packages/event-store/**
  - packages/holder-lock/**
  - packages/execution/node-addon/**
  - packages/git/**
  - packages/land/**
  - packages/distribution/**
  - packages/execution/engine/**
  - packages/run-supervisor/**
  - packages/session-host/**
  - packages/terminal-control/**
  - packages/host-runtime/**
  - packages/observe/**
  - packages/mailbox/**
  - packages/identity/**
  - packages/questions/**
  - packages/process/**
  - packages/durable-file/**
  - packages/yaml-doc/**
  - packages/herdr-fgos-common/**
  - packages/work-state/**
  - packages/supervision/**
  - packages/human-gate/**
  - packages/agent-context-engine/**
  - packages/agent-start-context/**
  - packages/execution/rust/**
  - domains/coding/rust/**
  - apps/fgos/**
  - apps/fgctl/**
  - scripts/**
  - test/**
  - .gitattributes
  - .github/workflows/ci.yml
  - .github/workflows/release.yml
  - docs/platform/packaging-distribution/spec.md
  - changelog.d/261220-1626-windows-ci-green.md
source:
  - p-a34vwxpjom
  - p-olhhatbuox
  - p-5zpg2d67jq
  - p-255ethjzzt
  - p-uaodratg6d
  - p-ffz65fjo6u
  - p-nmhwjv5ymw
created: 2026-12-20
---

# Windows CI goes green and blocks the release like Linux and macOS

## Outcome

The Windows leg of `ci.yml` (`cross-os (windows-latest)`) runs every workspace crate and the whole `npm test` suite with no
failure, and the `Release` workflow treats a red Windows job as it treats a red Linux or macOS job. Today Windows is
advisory (`continue-on-error: true`, 25 crates left out of `cargo test`, and a release candidate publishes Windows assets
although the leg is red). The owner's target is a GitHub release CI that is green on Linux, Windows and macOS; the
macOS third is delivered (`plans/261220-1049-macos-ci-green`). This plan delivers the Windows third, and it is the
larger one: macOS lacked a few platform drivers, Windows lacks the Config and Event Store runtimes themselves.

## Facts this plan rests on

Measured on 2026-12-20 on `windows-latest` at main 9a5b221d72, by a scratch workflow that is not in the repository
(`reports/measurement.md` says how it ran and lists every red). No Windows answer can be known on this Linux machine, so
every phase ends with a push to a scratch branch and a read of its Windows job.

| Fact | Evidence |
|---|---|
| The `npm test` step has never finished inside the job limit: the full leg (cargo test 12 min, release build 12 min, then the suite) was cut at 60 min with the suite at its 35th minute, so no run has a verdict on Windows. | CI run 50560846488 job 156018797880 |
| Sharded in six, five shards finish in 5 to 19 minutes with 29 to 58 red cases each; shard 1 stops at `test/scripts/run-tests.test.mjs`, whose inner runs cannot build the host (`could not determine cache directory`) and then hang. About 230 red cases are visible in shards 2 to 6. | scratch run 50607585923 |
| Config refuses on Windows (`config-platform-unsupported`: `read_beneath` and the write verbs are `cfg(unix)`), so every caller of the host's `config` verbs fails. | `packages/config/rust/src/files.rs`, `provider.rs`; 34 Node cases and 37 Rust tests |
| The Event Store refuses on Windows (`event-store-unsupported-platform`, `EventStoreLockDirInvalid`: no native file identity, no private-directory check). | `packages/event-store/rust/src/lifecycle.rs`, `identity.rs`, `locks.rs`; 11 Node cases and 75 Rust tests (more hide behind Config) |
| The lock driver on Windows is partial: the job-keeper of a borrowed lock does not acknowledge (`borrow-spawn-failed`), and the Node addon has no `holderLock.lockFd`, so the land door, scoped commit, sync and install-git-hooks cases fail. | `packages/holder-lock/rust/src/borrow_windows.rs`, `packages/execution/node-addon/src/holder_lock.rs`; 64 Node cases |
| The rest is portability: ESM imports of a bare `C:\...` path in generated extensions, CRLF checkouts that drift generated files, `/tmp` and `/usr/bin/git` in tests, scripts run as executables, UNIX-socket fixtures, `D:\D:\...` double drives, launcher `fgos.cmd`. | `reports/measurement.md` tables |
| `cargo test` on Windows (all 26 crates the leg leaves out, run one by one) has 284 red tests in 24 crates; 17 more crates are green already. | scratch run 50616681846 |
| `Release` reads Windows as advisory: every job whose name has `windows-latest` or the Windows target is outside the deciding set, and a red Windows build drops the Windows assets from a release candidate. | `.github/workflows/release.yml` (`is_windows`) |

## Acceptance criteria

1. [core] `cargo test --workspace` on `windows-latest` runs every crate with 0 failures: the `--exclude` list in `ci.yml`
   `cross-os-windows` is empty. A test that cannot pass there for a cause outside this plan is named in a gap helper with
   the cause and a backlog row, never skipped silently.
2. [core] `npm test` on `windows-latest` reports 0 failures and no leftover temp directory, inside the job time limit
   (the leg shards the suite, as Linux does, when one job cannot hold it).
3. [core] Config and the Event Store work on Windows: the Windows refusals `config-platform-unsupported`,
   `event-store-unsupported-platform` and `EventStoreLockDirInvalid` are gone, and the doctor registry rows that name
   them are updated.
4. [core] The `cross-os-windows` leg has no `continue-on-error`, and `Release` fails a release candidate when any Windows
   job (build or suite) is red. Proven by reading the gate logic against a red and a green job list in
   `test/scripts/release-packaging.test.mjs`.
5. [core] Linux and macOS are unchanged: the Linux shards, `cargo (workspace)` and the macOS leg stay green; a Unix code
   path is not weakened to make Windows pass.
6. [debt-ok] A Windows platform gap that truly cannot be closed inside the frame (for example a confinement backend) is a
   named gap helper plus a backlog row, listed in the closing report.

## Non-goals

- A Windows confinement or sandbox backend; Windows keeps whatever posture the product already declares.
- New Windows features beyond making the existing doors run there.
- Cutting a release or a release candidate.

## Authority map

No new component, door or contract: the plan completes the Windows implementations of the existing Config, Event Store,
holder-lock and process doors (each already has a Linux and, where it exists, a macOS driver behind one port), fixes
tests and fixtures in place, and edits two workflow files. The doctor registry rows for the Config and Event Store
platform refusals change in their own crates' phases. If a phase finds that a Windows driver needs a new port, it stops
and records an owner question instead of adding one.

## How a phase proves itself on Windows

A scratch workflow (`reports/scratch-windows-workflow.yml`, the one that took the measurement) is copied to
`.github/workflows/scratch-win.yml` on a scratch branch `scratch/win-pN` of the phase, pushed, read, and the branch is
deleted before the final push. It runs, on `windows-latest`, `cargo test -p <crate> --no-fail-fast` per crate and
`npm test -- --shard=k/6` per shard (set `FGOS_TEST_FILE_TIMEOUT_MS` low so a hung file fails fast; this is a runner
setting for the scratch run only). The scratch file never lands on main.

## Risks and rollback

- The Config and Event Store ports are the first Windows write paths of the product: a fault here could corrupt a user's
  store on Windows. Phases 1 and 2 therefore land their Windows driver behind the same port tests Linux uses and a Windows
  run of the crate's whole test target; each is one revert.
- Binding Windows to the release makes a flaky Windows job block a release. Phase 9 binds only after the whole leg has run
  green on main more than once, and one commit restores `continue-on-error: true`, the `--exclude` list and the
  `is_windows` filter.
- Phases 1, 2 and 3 change the cause of many reds in phases 5 to 8: a red that vanishes after they land is counted there, not
  fixed twice. Phase 9 re-measures the whole leg and sends any remaining red back to the phase that owns its directory.
- Shared production files: where a fix lands outside the phase's footprint, the phase stops and names the owning phase
  in its report; the lead sequences it instead of two phases editing one file.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Config runs on Windows](phase-01-windows-config.md) | - | packages/config/**, test/config/** | 1 | draft |
| 2 | [The Event Store runs on Windows](phase-02-windows-event-store.md) | - | packages/event-store/**, test/event-store/**, scripts/event-store/** | 1 | draft |
| 3 | [The lock driver, the addon and the land door run on Windows](phase-03-windows-lock-driver.md) | - | packages/holder-lock/**, packages/execution/node-addon/**, packages/git/**, packages/land/**, scripts/lib/git-ports.mjs, scripts/lib/full-suite-queue.mjs, test/holder-lock/**, test/git/**, test/scripts/full-suite-queue.test.mjs | 1 | draft |
| 4 | [The test runner finishes on Windows](phase-04-windows-test-runner.md) | - | scripts/run-tests.mjs, scripts/lib/test-dep-recorder.mjs, scripts/lib/test-file-cpu.mjs, scripts/lib/test-file-watchdog.mjs, scripts/lib/test-git-config-guard.mjs, scripts/lib/test-shards.mjs, scripts/lib/host-bin.mjs, scripts/lib/dev-host-manifest.mjs, scripts/lib/git-addon-stage.mjs, test/scripts/run-tests.test.mjs, test/helpers/** | 1 | draft |
| 5 | [Node suite portability: setup, hooks, docs, scripts](phase-05-windows-node-portability-a.md) | 1, 2, 3, 4 | test/setup/**, test/docs/**, test/githooks/**, test/e2e/**, test/plugins/**, test/architecture.test.mjs, test/scripts/**, scripts/**, packages/distribution/**, .gitattributes | 2 | draft |
| 6 | [Node suite portability: cli, runner, host, fgctl](phase-06-windows-node-portability-b.md) | - | test/cli/**, test/rust-host/**, test/runner/**, test/run-supervisor/**, test/workflow/**, test/skills/**, test/identity/**, apps/fgctl/** | 1 | draft |
| 7 | [Bring the host and the execution crates back to Windows](phase-07-windows-crates-a.md) | 1, 2, 3 | apps/fgos/**, packages/execution/engine/**, packages/run-supervisor/**, packages/session-host/**, packages/terminal-control/**, packages/host-runtime/**, packages/execution/rust/**, packages/human-gate/** | 2 | draft |
| 8 | [Bring the store, observe and coding crates back to Windows](phase-08-windows-crates-b.md) | 1, 2, 3 | domains/coding/rust/**, packages/observe/**, packages/mailbox/**, packages/identity/**, packages/questions/**, packages/process/**, packages/durable-file/**, packages/yaml-doc/**, packages/herdr-fgos-common/**, packages/work-state/**, packages/supervision/**, packages/agent-context-engine/**, packages/agent-start-context/** | 2 | draft |
| 9 | [Make Windows bind the release and close](phase-09-windows-binds-release.md) | 4, 5, 6, 7, 8 | .github/workflows/ci.yml, .github/workflows/release.yml, test/repo/ci-workflow-advisory-legs.test.mjs, test/scripts/release-packaging.test.mjs, docs/platform/packaging-distribution/spec.md, changelog.d/261220-1626-windows-ci-green.md | 3 | draft |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch | fgos land windows-ci-green/plan | lead |

The Windows runs start by themselves on push of a scratch branch or of main, so no host step dispatches them. A phase
that cannot read its Windows job (an outage, a cancelled run) says so in its report and does not mark itself done.

### Cleanup

Standing rule, plus each phase deletes its `scratch/win-pN` branch on origin and its cargo target directory.

### Beyond the rule

None.

### Split

Wave 1 has five phases with disjoint footprints: 1, 2 and 3 each add one missing Windows driver; 4 makes the runner
finish; 6 fixes the cli, runner and host tests. Wave 2 has 5, 7 and 8. Phase 5 follows 1 to 4 because it owns the broad
`scripts/**` and `test/scripts/**` trees that phases 3 and 4 also edit, and the shared test helpers; it owns
`packages/distribution/**` so its generated-extension fix and that crate's own Windows failures need no second phase.
Phases 7 and 8 fix what the Rust crates still fail after the drivers land, because most of their 284 reds come from Config
and the Event Store refusing. Wave 3 binds the release last, only after the whole leg has run green. A revert of one phase
touches only its own files.

## Owner questions

None open.
