# Phase 3: tracing measurement harness (`reports/tracing/`)

Prepared for step 2 of `plans/261229-2303-faster-verify-by-better-test-selection/phase-03-measure-tracing.md`.

## Files

- `strace-runner.sh` — Cargo target `runner` wrapper (`strace -D -I 1 -f --seccomp-bpf -e trace=%file,%process,getdents64 -ff`). Writes one log per process named by binary and pid under `FGOS_STRACE_LOG_DIR`, skips tracing when already traced (`TracerPid != 0` in `/proc/self/status`), and detaches from leftover child/grandchild processes once the test binary exits.
- `prove-wrapper.mjs` — Small-case proof via Cargo's `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER` covering all four cases (file read, directory list, self-tracing + `TracerPid`, leftover process).
- `compile.mjs` — Compiles all workspace test binaries (`cargo test --workspace --no-run`), partitions them evenly into 16 parts, and runs the crate source scan (`process`, `fs`, `net`), writing `binaries.json`.
- `run-part.mjs` — Runs one part (`--part 1..16`) in four alternating rounds (`plain-1`, `traced-1`, `plain-2`, `traced-2`) within a 30-minute budget (`--budget-ms 1800000` default), recording per binary wall time, exit code, failing tests, and strace log count/bytes to `runs/part-XX.json`. Raw strace logs are placed under `${CARGO_TARGET_DIR}/tracing-measure-logs/` outside git.
- `summarize.mjs` — Reads `binaries.json` and all `runs/part-*.json`, computes `result.md` and `result.json`, and lists `verify.tests.rust.untraced` candidates (red only when traced, or >20% and >5s slower).
- `units/` — Ready-to-run `fgos run --unit` definitions:
  - `units/unit-compile.yaml`
  - `units/unit-part-01.yaml` .. `units/unit-part-16.yaml`
  - `units/unit-summarize.yaml`

## Running step 2 (separate units on the host)

From the phase worktree:

1. Compile and partition:
   `fgos run --unit plans/261229-2303-faster-verify-by-better-test-selection/reports/tracing/units/unit-compile.yaml --worktree <phase worktree>`
2. Run each part (each stays well under 30 minutes; run sequentially so parts do not contend for CPU/disk during timing):
   `fgos run --unit plans/261229-2303-faster-verify-by-better-test-selection/reports/tracing/units/unit-part-01.yaml --worktree <phase worktree>`
   ... through `unit-part-16.yaml`
3. Summarize into `result.md`:
   `fgos run --unit plans/261229-2303-faster-verify-by-better-test-selection/reports/tracing/units/unit-summarize.yaml --worktree <phase worktree>`
