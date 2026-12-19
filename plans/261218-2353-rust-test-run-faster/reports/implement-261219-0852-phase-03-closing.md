# Phase 3 closing note: merged test binaries (p-rqwepjefce)

Criterion 4: met. Criterion 5: met (CPU-s 67.6 -> 40.6 on the `four` arm, below phase 1's 74.6 baseline too).

## What moved

The four crates build 19 test binaries instead of 34. Each file below joins its crate's `tests/all.rs` as a module
named after the file, so `cargo test -p <crate> <file name>` still selects one file's tests.

| crate | joined the aggregate | kept apart (reason now written over its `[[test]]`) |
|---|---|---|
| fgos-supervision | fast_lane, portfolio, wake, watcher (stale "running plan" reason) | none |
| fgos-workflow | admission, definition, handoff, ledger_write, projection, propose, proposer (new `autotests = false`, new `tests/all.rs`) | case_state: re-executes itself with `--exact` |
| fgos-execution-engine | confinement_policy (pins the same 002 umask the aggregate shares) | confinement_cleanup (umask 022), settlement, transport_round, unit_run (`set_var`; unit_run's stale reason replaced) |
| fgos-run-supervisor | controller_launch, head_relay, head_request, supervise_crash | controller_lease (the one target that needs only `lease`), controller_trust_store, release_slot_step, steps_portable (`set_var`), steps_runner (re-exec), windows_cancel_on_ctrl_break (signal handler, re-exec, named by `--test` in release-assets-check.yml) |

Step 1 checks per file: grep for `set_var|current_exe|set_current_dir|umask|--exact|bind(` and signal handlers, and
`--test <name>` in `.github`, `scripts`, `test`, `domains`. Findings that did not keep a file apart:
- `head_request`: the phase file says a workflow names it by `--test`; none does. process-containment.yml runs the
  whole crate and only mentions it in a comment. Its `current_exe` finds the sibling `fgos` host, not a re-exec, and
  that path resolves the same from `deps/all-*`.
- `controller_launch`: `current_exe --list` is a throw-away child to get a dead pid; a longer list does not matter.
- `supervise_crash`: its `current_exe` (in `support`) finds the example harness, the same as the aggregated
  `supervise_lifecycle`.
- `controller_lease` stays apart for its feature set, not for state: it is the only target that builds with
  `--no-default-features --features lease`, and the aggregate requires `supervise`.

Moved proofs only (design principle 8): no test or assertion changed. Three files changed lines, all module wiring:
`mod common;` / `mod shared; mod support;` became `use crate::...`.

## Test count

`cargo test -p <4 crates> -- --list`, normalized to `file::test` (a standalone binary's tests get its file name as a
prefix, unit tests the lib name): 1286 before, 1286 after, identical lists.

## Measurement (protocol of `measure-protocol.md`, section 5 there has every repeat)

| `four` arm, median of 3 | before | after | change |
|---|---|---|---|
| wall s | 82.2 | 22.2 | -73 % |
| CPU-s (user+sys of cargo) | 67.6 | 40.6 | -40 % |
| test executables | 34, 5247 MB | 19, 2885 MB | -45 % bytes |
| disk written per rebuild | about 2.9 GB | about 0.8 GB | about -70 % |

Load: repeats started at 1-minute load at most 6 (protocol says 4; two other agents were building). A second
before/after pair overlapped another agent's workspace build; it is recorded and points the same way. The `ws` arm was
not re-run: expected about 2.4 GB less written of about 17.9 GB per workspace rebuild.

## Gates (worktree `mb13`, rebased on origin/main 15c3f01e8a)

| gate | exit | note |
|---|---|---|
| `cargo fmt --all --check` | 0 | |
| `cargo clippy -p fgos-supervision -p fgos-workflow -p fgos-execution-engine -p fgos-run-supervisor --all-targets -- -D warnings` | 0 | |
| `cargo test -p fgos-supervision --no-fail-fast` | 0 | 16 + 299 |
| `cargo test -p fgos-workflow --no-fail-fast` | 0 | 87 + 34 (case_state) |
| `cargo test -p fgos-execution-engine --no-fail-fast` | 101 | 2 load reds, green on rerun (below) |
| `cargo test -p fgos-run-supervisor --no-fail-fast` | 101 | 2 environment reds, green with the host built (below) |
| `node --test test/scripts/rust-test-targets.test.mjs` | 0 | |
| `node scripts/git-one-door-scan.mjs --root . --write-census` | 0 | census regenerated |
| census tests (3 files, 15 tests) | 0 | |
| `fgos coding plan check plans/261218-2353-rust-test-run-faster` | 0 | |
| `fgos coding test run --base <branch point>` | not run | the host step is the lead's; the four crates' suites above are this phase's proof |

## Reds, classified

- engine `all`: `assignment_runner::the_attempt_lock_is_lent_...` ("the handover waited on the supervisor", a time
  bound). Load: green alone, green in the full aggregate at load 10, red again at load 38-114 together with four
  `assignment_runner::end_to_end` cases. These modules were already in the aggregate; the merge added only
  confinement_policy. Pre-existing timing proof, not this change.
- engine `unit_run`: `run_loop::a_batch_throws_the_failure_that_came_first_in_time_...`, the known run_loop flake;
  green alone. Its binary did not change.
- run-supervisor `all`: `head_request::a_forwarded_raise_...` and `head_request::a_real_git_status_ticket_read_...`:
  "build the host first: cargo build -p fgos --bin fgos". Environment; both pass once the host is built (the census
  scan builds it).
- run-supervisor `head_request` under load (4 to 21 reds per run at load 10-114: "a REPLY frame: Closed", "the release
  run did not settle"). A/B on the same machine, same minutes: the pre-merge `head_request` binary failed 30 in the
  same round (same messages), and the merged aggregate run whole was green except the 2 host reds in both rounds. The
  known head_request load flake, not made worse by sharing the process.

## Outside the phase footprint

`packages/git/contracts/mutation-census.v1.json` (regenerated: the moved test files change its digests; it also picks
up the drift phase 1 left in `run.rs` / `facts.rs` and phase 2's `run.rs`).

## For phases 4 and 5

- Phase 4: run `ws` with this commit as the base; the 15 fewer test links should show as less written and less wall,
  so record written GB beside CPU-s per arm. The second before-set shows how much another build on the same disk
  moves wall (80 -> 250 s) while CPU-s moves little (68 -> 85): keep CPU-s and bytes as the deciding numbers.
- Phase 5: execution-engine still builds 5 integration binaries; settlement, transport_round and unit_run stay apart
  only for `set_var`. Moving their env reads behind a parameter would let them join the aggregate (a code change in
  production modules, so its own row). The same holds for run-supervisor's three `set_var` files.
- Timing-bound proofs (`assignment_runner` handover, head_request settle waits) go red under load whatever the
  binary layout; they are worth a row of their own if the gate keeps tripping on them.
