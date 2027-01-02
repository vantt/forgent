# Phase 3: tracing measurement harness (`reports/tracing/`)

Prepared for steps 2 to 4 of `plans/261229-2303-faster-verify-by-better-test-selection/phase-03-measure-tracing.md`.

## Files

- `strace-runner.sh` — Cargo target `runner` wrapper (`strace -D -I 1 -f --seccomp-bpf -e trace=%file,%process,getdents64 -ff`). Writes one log per process named by binary and pid under `FGOS_STRACE_LOG_DIR`, skips tracing when already traced (`TracerPid != 0` in `/proc/self/status`), detaches from leftover child/grandchild processes once the test binary exits, and bounds signal wait with `SIGKILL` fallback.
- `common.mjs` — Shared helpers: `cargo metadata` target directory resolution, process-group + `/proc` run-ownership cleanup on timeout, JSONL torn-last-line handling, and Cargo environment construction.
- `compile.mjs` — Compiles all workspace test binaries (`cargo test --workspace --no-run --message-format=json`), records each binary's SHA-256 content hash and Cargo package env metadata, and runs the crate source scan (`process`, `fs`, `net`), writing `binaries.json` under `<cargo_target_directory>/tracing-measure/`.
- `run-batch.mjs` — Resumable batch runner. Runs each binary in turn (`plain-1`, `traced-1`, `plain-2`, `traced-2`), appends each finished measurement immediately to `<cargo_target_directory>/tracing-measure/results.jsonl`, skips measurements already recorded for the same binary content hash, ignores/repairs a torn last line, deletes raw logs immediately after recording sizes, enforces a 10-minute per-run timeout (`SIGTERM` to group + run processes, short grace, `SIGKILL`), records load average at run start, and stops starting new runs after 18 minutes (exiting `0` with done/remaining counts).
- `summarize.mjs` — Reads `binaries.json` and `results.jsonl`, refuses (naming what is missing) while any measurement is absent, writes `result.md` and `result.json`, lists `verify.tests.rust.untraced` candidates (red only when traced — including a new traced-only test failure in an already-red plain binary or a traced-only timeout — or traced mean >20% and >5s slower than plain mean), lists plain runs that disagree separately, and supports `--check`.
- `prove-wrapper.mjs` / `prove-batch.mjs` / `check-wrapper.sh` — Verification suite covering the four wrapper cases, Cargo env parity, F1 plain/traced timeout cleanup, resume after `SIGKILL`, torn last line, stop-at-limit exit, and summary rules.
- `batches.md` — Commit-marker log where `unit-compile` and `unit-batch` workers append one dated line per run so each round has a tracked change before verify runs.
- `units/` — `fgos run --unit` definitions:
  - `units/unit-compile.yaml`
  - `units/unit-batch.yaml` (run repeatedly until 0 measurements remain)
  - `units/unit-summarize.yaml`

## Running steps 2 to 4 (separate units on the host)

From the phase worktree:

1. Check the harness scripts first:
   `plans/261229-2303-faster-verify-by-better-test-selection/reports/tracing/check-wrapper.sh`
2. Compile all workspace test binaries:
   `fgos run --unit plans/261229-2303-faster-verify-by-better-test-selection/reports/tracing/units/unit-compile.yaml --worktree <phase worktree>`
3. Run resumable measurement batches sequentially until `run-batch.mjs` reports `0 remain`:
   `fgos run --unit plans/261229-2303-faster-verify-by-better-test-selection/reports/tracing/units/unit-batch.yaml --worktree <phase worktree>`
4. Summarize into `result.md` and `result.json`:
   `fgos run --unit plans/261229-2303-faster-verify-by-better-test-selection/reports/tracing/units/unit-summarize.yaml --worktree <phase worktree>`
