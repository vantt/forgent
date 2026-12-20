# Windows measurement, 2026-12-20

How it was taken. No completed Windows run of the real leg exists: since `FGOS_FULL_SUITE_QUEUE=off` (12191307de) the
leg's `npm test` starts, and the job is cancelled at its 60-minute limit with the suite at minute 35 (runs 50560846488
and 50569004876, job `cross-os (windows-latest)`). So the suite was measured on a scratch branch with
`scratch-windows-workflow.yml` (in this directory) on `windows-latest` at main 9a5b221d72:

- `npm test -- --shard=k/6`, six jobs: run 50607585923. Shards 2 to 6 finished (5 to 19 minutes); shard 1 did not
  finish inside 90 minutes.
- `cargo test -p <crate> --no-fail-fast` for each of the 26 crates the leg excludes today, six jobs: run 50616681846.
  Every crate compiles on Windows.
- The helper scripts `scratch-parse-tap.py` and `scratch-parse-cargo.py` turn the logs into the tables below.

Reds are classified by the first error line of each failing case. `other` includes cases whose first line names a
consequence (a missing file, a JSON that never arrived) of a cause listed beside it; a phase re-measures its own directory
before it fixes anything.

## Cause groups

| group | evidence line | Node cases (shards 2-6) | Rust tests | phase |
|---|---|---|---|---|
| Config refuses | `config-platform-unsupported`, `config show ... Command failed`, `the config patch window is available on Unix only` | 34 | 37 | 1 |
| Event Store refuses | `event-store-unsupported-platform`, `EventStoreLockDirInvalid`, `EventStoreUnsupportedPlatform` | 11 | 75 | 2 |
| Lock driver | `borrow-spawn-failed: job-keeper did not acknowledge`, `holderLock.lockFd is not a function`, `lock-driver-unavailable`, `git-lockscope-unavailable-windows` | 64 | - | 3 |
| Runner does not finish | shard 1: `run-tests.test.mjs` inner runs: `could not determine cache directory`, then a hang | 17 visible | - | 4 |
| ESM import of a bare `C:\...` path | `Only URLs with a scheme in: file, data, and node are supported` (generated omp and pi extensions) | 10 | - | 5 |
| CRLF checkout drift | generated files and anchors differ (`drifted from scripts/project-agents.mjs output`, `must hold the line once`, dead-vocabulary guards) | about 12 | - | 5 |
| Test and fixture portability | `/tmp/fgos-*-XXXXXX`, `/usr/bin/git`, `D:\D:\a\...`, `D:\bin`, scripts run as executables (`host-exec-error: spawnSync ...blocking-host.mjs`), UNIX sockets (`listen EACCES ... herdr.sock`), `fgos.cmd` launcher | about 60 | - | 5, 6 |
| Rust crate tests | verbatim `\\?\C:\` paths, `InvalidFilename` (os error 123), JSON fixtures with backslashes, hook-fact contract parse, driver `Unsupported` for herdr | - | 172 (includes consequences of the groups above) | 7, 8 |

## Node: red cases per test file (shards 2 to 6)

| test file | red | causes |
|---|---|---|
| test/git/land.test.mjs | 21 | lock driver 16, other 5 |
| test/git/scoped-commit.test.mjs | 20 | lock driver 20 |
| test/setup/agent-hooks.test.mjs | 15 | ESM bare path 8, other 7 |
| test/run-supervisor/terminal-cutover.test.mjs | 8 | other 8 |
| test/config/config-door.test.mjs | 7 | config 6, other 1 |
| test/event-store/verbs.test.mjs | 7 | event store 7 |
| test/git/land-recovery.test.mjs | 7 | lock driver 5, other 2 |
| test/git/sync.test.mjs | 7 | lock driver 7 |
| test/runner/dispatch.test.mjs | 7 | config 7 |
| test/cli/execution-outcome-exit-codes.test.mjs | 6 | config 3, other 3 |
| test/e2e/root-file-guard-hook.test.mjs | 6 | other 6 |
| test/cli/fgos-case-doors.test.mjs | 5 | config 3, other 2 |
| test/runner/worktree-ports.test.mjs | 5 | lock driver 5 |
| test/cli/fgos-workflow.test.mjs | 4 | config 4 |
| test/git/native-load.test.mjs | 4 | other 2, event store 1, lock driver 1 |
| test/git/safe-restore.test.mjs | 4 | lock driver 2, other 2 |
| test/rust-host/harness.test.mjs | 4 | other 4 |
| test/scripts/install-git-hooks.test.mjs | 4 | lock driver 4 |
| test/scripts/project-agents.test.mjs | 4 | other 4 |
| test/setup/instruction-projections.test.mjs | 4 | other 4 |
| test/cli/dir-differs-from-cwd.test.mjs | 3 | other 2, config 1 |
| test/helpers/config-fixture.test.mjs | 3 | config 2, other 1 |
| test/plugins/terminal-skill-attach.test.mjs | 3 | other 3 |
| test/rust-host/closing-block.test.mjs | 3 | other 3 |
| test/scripts/doc-health.test.mjs | 3 | other 2, config 1 |
| test/setup/checks-doctor-config.test.mjs | 3 | other 3 |
| test/setup/outside-labels.test.mjs | 3 | other 3 |
| test/cli/fgos-workflow-propose.test.mjs | 2 | config 2 |
| test/docs/agents-doctrine-anchors.test.mjs | 2 | other 2 |
| test/event-store/facade.test.mjs | 2 | event store 2 |
| test/event-store/triggers.test.mjs | 2 | other 2 |
| test/git/e2e-consumer-noncoding.test.mjs | 2 | config 2 |
| test/git/one-door.test.mjs | 2 | other 2 |
| test/git/recovery.test.mjs | 2 | lock driver 2 |
| test/helpers/fixture-dir.test.mjs | 2 | ESM bare path 2 |
| test/runner/dead-vocabulary-guard.test.mjs | 2 | other 2 |
| test/rust-host/fgctl-init-download-sources.test.mjs | 2 | other 2 |
| test/rust-host/fgctl-upgrade.test.mjs | 2 | other 2 |
| test/rust-host/release-tree.test.mjs | 2 | other 1, config 1 |
| test/scripts/full-suite-queue.test.mjs | 2 | lock driver 1, other 1 |
| test/scripts/prepare-release.test.mjs | 2 | other 2 |
| test/setup/doctor-registry.test.mjs | 2 | other 2 |
| test/architecture.test.mjs | 1 | other 1 |
| test/cli/fgos-lock-fence.test.mjs | 1 | other 1 |
| test/cli/fgos-setup.test.mjs | 1 | other 1 |
| test/config/committed-config-render.test.mjs | 1 | config 1 |
| test/event-store/door-fixtures.test.mjs | 1 | other 1 |
| test/githooks/census-drift.test.mjs | 1 | other 1 |
| test/git/repository-config.test.mjs | 1 | lock driver 1 |
| test/identity/mint-door.test.mjs | 1 | other 1 |
| test/runner/dispatch-runtime-inspect.test.mjs | 1 | other 1 |
| test/runner/execution/committed-config-login-stores.test.mjs | 1 | other 1 |
| test/runner/herdr-claude-invocations.test.mjs | 1 | other 1 |
| test/runner/herdr-provider-invocations.test.mjs | 1 | other 1 |
| test/run-supervisor/terminal-crash-matrix.test.mjs | 1 | other 1 |
| test/rust-host/fgctl-init-preflight-tail.test.mjs | 1 | other 1 |
| test/rust-host/fgctl-init.test.mjs | 1 | other 1 |
| test/rust-host/fgctl-uninstall.test.mjs | 1 | other 1 |
| test/rust-host/help-routes.test.mjs | 1 | other 1 |
| test/rust-host/resource-check-door.test.mjs | 1 | other 1 |
| test/scripts/build-domain-registry.test.mjs | 1 | other 1 |
| test/scripts/run-rust-dev-host-staging.test.mjs | 1 | other 1 |
| test/scripts/test-dep-recorder.test.mjs | 1 | other 1 |
| test/scripts/test-git-config-guard.test.mjs | 1 | other 1 |
| test/setup/capability-catalog-doctrine.test.mjs | 1 | other 1 |
| test/setup/dir-resolution.test.mjs | 1 | other 1 |
| test/setup/git-mutation-census.test.mjs | 1 | other 1 |
| test/setup/skill-wrappers.test.mjs | 1 | other 1 |
| test/setup/yaml-parse-failures.test.mjs | 1 | other 1 |
| test/skills/fgos-coding-knowledge.test.mjs | 1 | event store 1 |
| test/workflow/guide-schema.test.mjs | 1 | config 1 |

## Rust: red tests per crate (the 26 crates the leg excludes today)

| crate | red tests | causes |
|---|---|---|
| fgos-execution-engine | 67 | other 67 |
| fgos-event-store | 38 | event store 36, other 2 |
| fgos-questions | 38 | event store 37, other 1 |
| fgos | 35 | other 27, config 8 |
| fgos-coding | 20 | config 17, other 3 |
| fgos-terminal-control | 17 | other 17 |
| fgos-observe | 13 | other 13 |
| fgos-run-supervisor | 8 | other 7, config 1 |
| fgos-mailbox | 7 | other 7 |
| fgos-config | 6 | config 5, event store 1 |
| fgos-identity | 6 | other 6 |
| fgos-execution | 5 | other 5 |
| fgos-host-runtime | 5 | other 5 |
| fgos-session-host | 4 | config 3, other 1 |
| fgos-agent-start-context | 4 | other 4 |
| fgos-human-gate | 3 | config 3 |
| fgos-process | 2 | other 2 |
| fgos-work-state | 1 | event store 1 |
| fgos-supervision | 1 | other 1 |
| fgos-agent-context-engine | 1 | other 1 |
| fgos-durable-file | 1 | other 1 |
| fgos-yaml-doc | 1 | other 1 |
| herdr-fgos-common | 1 | other 1 |

Crates already in the Windows leg (run and green on 9a5b221d72): every other workspace crate, among them `fgos-git`, `fgos-holder-lock`, `fgos-land`, `fgos-workflow`, `fgctl`, `fgos-checkout`.

Crate with no red test but a stopped target: `fgos-distribution` ended with `install::a_sweep_never_fails_when_a_writer_renames_its_temporary_into_place_under_it` failing and no result line.
