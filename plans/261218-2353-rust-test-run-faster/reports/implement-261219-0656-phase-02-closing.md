# Phase 2 closing note (p-jiyel5iw52)

Criterion 3: met on merge. `fgos coding test run` spawns `cargo test --no-fail-fast <selector args>`; the run line
gains `cargoFailedTargets` (array of the arguments cargo prints to rerun each red binary, e.g. `-p one --test all`;
`[]` on green or on a red before any test ran, such as a compile error; null when cargo did not run). The CI linux leg
runs `cargo test --locked --workspace --no-fail-fast`. Criterion 10 (live proof on the activated release) stays the
lead's named follow-up.

## Design: how the failed targets are read

The spawn port inherited stderr, so cargo's `error: test failed, to rerun pass `<target>`` lines never reached the
runner. Smallest honest change: one optional field on the existing port, `ChildSpec.stderr_copy: Option<PathBuf>`.
When set, `spawn_child` pipes the child's stderr, and a thread copies every chunk to the caller's stderr and to that
file (the file protocol the Node side already uses for failed files). The port's signature (`Fn(&ChildSpec) -> i32`)
and every other caller stay as they were (`stderr_copy: None`). Rejected: returning captured output from the port
(changes every caller and fake), and recording only a count (needs the same capture, gives less).
After the child exits, the copy drains for at most 5 s: a process a test left behind holding the pipe can never hang
the gate. Cost: on a terminal, cargo now sees a pipe on stderr, so its progress bar and compile-output colours are gone
in `fgos coding test run` (test output is on stdout, unchanged). Probed format with cargo 1.99.

Proof (design principle 8): `a_red_cargo_run_runs_every_binary_and_its_run_line_names_every_failed_target` (argv
carries `--no-fail-fast`, the line names both red targets, the scratch copy is removed) and
`a_child_with_a_stderr_copy_writes_its_whole_stderr_to_the_file` (real child through `spawn_child`); the three argv
assertions of the owning heavy-run test now expect `--no-fail-fast`. No retry added (plan non-goals).

Outside the phase footprint: `domains/coding/rust/src/verify.rs` (one `stderr_copy: None`, the port's other caller) and
`docs/how-to/use-fast-test-feedback-commands.md` (one paragraph: the user-facing doc of the run line). The changelog
fragment is `changelog.d/261219-0646-cargo-test-reports-every-red-target.md` (own clock), not the `0900` name in the
plan's footprint.

## Gates (worktree, branch point 3ad320c43c)

| gate | exit | note |
|---|---|---|
| `cargo fmt --all --check` | 0 | |
| `cargo clippy -p fgos-coding --all-targets -- -D warnings` | 0 | |
| `cargo test -p fgos-coding` | 0 | 100 + 153 tests; fgos-coding has no Rust dependents |
| one-door scan; census tests (3 files, 15 tests) | 0; 0 | no census change |
| `fgos coding plan check` | 0 | |
| `node --test test/repo/ci-workflow-advisory-legs.test.mjs` | 1 | environment: `git-addon-not-shipped`, same in the main checkout; ci.yml parses (python yaml) |
| `fgos coding test run --base 3ad320c43c` | 1 | cargo 0; node 379/382, 3 red, all trunk red (below) |

Reds, none new: `verify-regenerate-formats-rust` (config, environment), `run-doors-doctrine` and `project-agents`
(`start-rule-set-invalid: rule-set-malformed`, red on rerun). All three were red on trunk's recorded run ab4d797bf9 and
on phase 1's run (909f38c63f), in `.fgos/runtime/test-affected-runs.jsonl`.

## For phase 4

- `run.rs` cargo spawn now takes `stderr_copy` and puts `--no-fail-fast` first; a gate-only env goes in that spawn's
  `env` (today empty).
- A red `--no-fail-fast` run is longer than a fail-fast one; for the protocol, compare green runs only, or note it.
