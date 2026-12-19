# Phase 1 closing note (p-rqwepjefce)

Criterion 1: met. `cargoCpuSeconds` on the run line, read through `fgos_process::facts::children_cpu_seconds`
(`getrusage(RUSAGE_CHILDREN)` delta around the cargo spawn; null off unix). Proof: the owning run-line test
`a_heavy_run_holds_the_full_suite_lock_across_node_and_cargo_and_marks_the_node_child` (domains/coding/rust/tests/test_run.rs)
now spawns a real CPU-spending child for the cargo spec and asserts the field; it fails with the field write removed.

Criterion 2: met. `reports/measure-protocol.md`: protocol, baseline (`ws` 542 s wall / 303 CPU-s median; `four`
44.5 s / 74.6 CPU-s), critical-path units, owner of the numbers.

Outside the phase footprint (one door for a process fact, design principle 2): `packages/process/rust/src/facts.rs`
(the reader), `docs/platform/process/spec.md` (the fact listed), `changelog.d/261219-0557-cargo-cpu-seconds-on-test-run-line.md`.

## Gates (worktree, branch point 248dedbb78)

| gate | exit | note |
|---|---|---|
| `cargo fmt --all --check` | 0 | |
| `cargo clippy -p fgos-coding -p fgos-process --all-targets -- -D warnings` | 0 | |
| `cargo test -p fgos-coding -p fgos-process` | 0 | 151 + 100 + 85 + 51 + 11 tests |
| one-door scan; census tests (3 files, 15 tests) | 0; 0 | no census change needed |
| `fgos coding plan check` | 0 | |
| `fgos coding test run --base 248dedbb78` | 1 | node and cargo red, all environment (below) |
| same 27 crates, `cargo test --no-fail-fast ... -- --skip ten_thousand` | 101 | 197 binaries, 3 red tests in 2 binaries, all environment |

Reds, all environment of a provisioned worktree (no `.fgos/config.yaml` / `.fgos/project.json`), none touched by
this change; the same node files were red on trunk's last recorded run (ab4d797bf9):
- node, red on rerun: `committed-config-render` (ENOENT `.fgos/config.yaml`), `verify-regenerate-formats-rust`
  (`config.verify` undefined), `instruction-projections` (2 tests).
- node, red in the loaded run, green on rerun (load flakes): `run-doors-doctrine`, `door-fixtures`, `project-agents`.
- cargo: `fgos` bin `session_rotation_hook::...hand_opened...` ("the project has no name", reads `../../.fgos`);
  fgos-human-gate `risk::every_former_module_rules_path...` and `facts::every_class_pattern_in_use...` (read the
  repository config).

## For later phases

- The plan's host-step row `fgos coding test run --base origin/main` cannot give a `--no-run` compile: the runner
  args after `--` go to the Node runner, not cargo. The measure protocol runs cargo directly after checking the
  `full-suite` queue is free; no door holds that queue around an arbitrary command from a shell (the Node door needs
  the addon the activated channel does not ship). The lead should rewrite the row to the protocol's commands.
- The compile is disk-write bound here (about 18 GB of test binaries per rebuild, iowait 97-99 %); judge phases 3-4 by
  wall and bytes written as well as CPU-s. Details: measure-protocol.md section 3.
- The fail-fast stop is visible in this very run: the gate's cargo stopped at the `fgos` bin (an environment red) and
  never ran the crates after it; the `--no-fail-fast` rerun found two more red binaries (phase 2's case).
- The spawn port inherits stdout, so phase 2 cannot read cargo's `error: test failed, to rerun pass ...` lines
  without changing the port.
- A git-one-door scan run without `CARGO_TARGET_DIR` builds `fgos` into the main checkout's `.cargo/config.toml`
  target dir (happened once here, additive only).
