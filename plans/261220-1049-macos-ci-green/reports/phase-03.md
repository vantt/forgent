# Phase 3 report: fgos, fgos-distribution and fgos-workflow on macOS

Proof: scratch workflow on a macOS runner (`macos-latest`, `TMPDIR=/private/tmp`, after `cargo build -p fgos --bin fgos`,
`cargo test --locked --no-fail-fast -p <crate>`, one job per crate), run on the final tree
(the seven fix commits only, on main 3b73b96786). `fgos-distribution` was also run six more times in the same job.

| run | tree | result |
|---|---|---|
| 50596915670 | final tree | fgos green, fgos-distribution green (7 of 7 runs), fgos-workflow green |
| 50596039752 | same fixes, before the distribution fix | fgos, fgos-workflow green; fgos-distribution red in 1 of 7 runs (the flake) |
| 50589301813 | main as it was (first look) | fgos-workflow green, fgos-distribution green (7 of 7), fgos 65 failing tests |

Linux on the final tree: `cargo fmt --check`, `cargo clippy -p fgos -p fgos-git -p fgos-mailbox -p fgos-distribution --all-targets`
and `cargo test -p fgos -p fgos-distribution -p fgos-mailbox -p fgos-git` all clean.

## Crates now green on macOS (for phase 4 to take off the exclusion list)

- `fgos`
- `fgos-distribution`
- `fgos-workflow` (was green already: its lock tests and the status-reader loop that the exclusion comment names no longer fail
  or hang; nothing was changed in the crate)

Phase 4 notes:

- The macOS leg must compile the host first: `cargo build --locked -p fgos --bin fgos` before `cargo test`. Two
  run-supervisor tests read `target/debug/fgos`, and the `fgos` crate itself needs it for some process tests.
- The comment above the exclusion list names causes that are now stale (hook facts, `/bin/true`, the git journal, the lock
  tests); phase 4 rewrites it when it empties the list.
- The leg must find a git at or above the floor (2.53.0). On `macos-latest` the Homebrew git (2.56.1) comes before Apple's
  (2.50.1) on `PATH`; no install step is needed.

## Causes and fixes (one commit each)

First look: `fgos` 65 failing tests (7 in the library, 58 in the integration binary).

| crate | tests | cause | fix |
|---|---|---|---|
| fgos | ~50 (`mailbox_routes`) | the hook facts are measured on Linux and the product uses them only there, so every hook and verb process ran "untested" and registered no head | `TestedClis::embedded()` reads a contract file named by `FGOS_MAILBOX_ADAPTERS_CONTRACT` when set; the tests write the contract stated for the running platform (hook shell `/bin/dash` where macOS's `/bin/sh` is bash, no `headComm`: macOS keeps no self-set command name) and hand it to every process they spawn. Heads built from a copy of the shell use `/bin/dash` (a copy of macOS's `/bin/sh` is reported as `/bin/bash`), and the omp head shell no longer execs its last command. Product behaviour on macOS is unchanged: still quiet as untested |
| fgos | 6 (`doctor::workflow`) | the doctor's registry named `/usr/bin/bwrap`, which only exists on Linux runners, so no seat could carry its posture | the registry names a stub executable the test creates |
| fgos | 6 (`cli_tests` run) | the config named `/bin/true`; macOS keeps `true` under `/usr/bin` | the test picks the existing one |
| fgos | 2 (`doctor::git`, `lock_status`) | the tests still said the Git journal and the Event Store end-trigger exist on Linux only | both run on Linux and macOS |
| fgos | 1 (`init`) + 1 retired | `init_on_macos_installs_and_names_the_event_store_unsupported` asserted a behaviour that was removed when the Event Store came to macOS (the fake-step unit test in `init.rs` still owns the unsupported answer); five Linux-only init and events cases whose stated reason no longer held now run on macOS too | test retired, five gates lifted |
| fgos | 1 (`init_without_node_on_path_runs_every_step`) | the helper dropped every `PATH` directory holding `node`, and Homebrew keeps `git` there, so the run fell back to Apple's git 2.50 and the git floor refused | the tools next to `node` stay reachable through links in one directory placed where the first such directory stood, minus `node` |
| fgos-git | (diagnosis) | `git-floor-unsupported` said nothing about why | the refusal now names the git version, the floor and the failed probes |
| fgos-distribution | 1 in about 30 runs | `a_head_target_is_listed_and_trimmed_to_its_own_budget_unless_a_process_uses_it`: its scratch directory was named from the process id and the clock, and macOS's clock ticks in microseconds, so two tests starting in the same tick shared a directory and one removed the other's files | a counter in the name |

Nothing was skipped or weakened: every test that failed runs and passes on macOS, and Linux still runs every case. The one
retired test is named above and its behaviour is gone.

## Flake rate (fgos-distribution)

Before the fix: 1 red run in 28 macOS runs (three jobs of seven runs each, one of them red once). Cause found and fixed
(name collision above), so no row is needed. After the fix: 7 of 7 green in run 50596915670; a rate that low cannot be
proven gone by seven runs, so a later red is worth a look at the `Scratch` helpers of
`packages/distribution/rust/tests` first (other test helpers there still name directories from the clock alone; only the
one with a measured red was changed).

## Decision for the owner

`FGOS_MAILBOX_ADAPTERS_CONTRACT` is a test seam inside the product binary. It does not skip any check (the same logic runs
over facts the test states) and a user can only set it for their own process, but it is the one place where an
environment variable changes which hook facts the product believes. The alternative is to gate the `mailbox_routes`
process tests to Linux, which loses the wiring proof on macOS. Kept the seam; say so if the gate is preferred.

## Not done / watch

- About 45 `apps/fgos` test files and cases are still gated to Linux for a reason that no longer holds (row p-ioqxauopot).
  Lifting them is a separate round of macOS runs, so green here proves less than green on Linux until it lands.
- Hook facts for macOS are still not measured (the same remark as phase 2).
- `cli_tests::fresh_dir` and a few other helpers name directories from the clock without a counter; the same collision is
  possible there but was never seen.
