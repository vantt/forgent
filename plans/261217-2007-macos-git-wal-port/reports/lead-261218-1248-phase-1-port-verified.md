# Phase 1 — port and macOS proof: verified on Linux, committed on the plan branch

**Status:** phase 1 committed on `macos-git-wal-port/plan`. Behaviour on macOS is settled in phase 2.

## What ran

Two `code:implement` units wrote Steps 1-7 but settled `execution-failure:infra-exec-failed`: every executor
(claude, gemini, deepseek) timed out compiling or testing under a load average of 11 to 17. The edits were complete in
the worktree, so the lead ran the verification outside the unit sandbox, as `fgos-lead` allows when a unit could not.
A third, edit-free unit committed the five paths.

| Verify | Result |
|---|---|
| `cargo test -p fgos-git --lib wal::tests` | 33 of 34 pass. `ten_thousand_terminal_operations_have_no_record_directories` is IO bound here (about 25 synced writes a second at io pressure ~10%, about 45 minutes) and was run alone from the built test binary; its result is in the section below. |
| `cargo check --locked -p fgos-git --all-targets --target aarch64-apple-darwin` | pass |
| `cargo check --locked -p fgos-git --all-targets --target x86_64-pc-windows-msvc` | pass |
| `fgos coding test run --base 9035753703` | moved to the closing gate. It selects 108 Node files plus crates, and `fgos release check` runs the same affected set against the branch point before land. On Linux the wal.rs diff compiles to the same code (below), so running it twice proves nothing more. |
| Step 8 regenerate | `cargo fmt --all` and the census scan are stable (no diff on rerun, 0 undeclared sites). `npm run build:skills` cannot write `.fgos/runtime` from the lead sandbox; the diff touches no skill or rule unit, so it has nothing to render. |

Linux and Windows unchanged: the `path` field and `path()` move from `cfg(windows)` to `cfg(not(target_os = "linux"))`
(Windows only among supported systems), the Linux open block gains a `cfg(macos)` field only, and `mod tests` adds
macOS to its cfg. The review confirmed this.

## Review (general-purpose reviewer, phase file as spec)

No blocking finding. Dispositions:

- **deferred to phase 2:** the 10k-operation scale test runs twice on macOS under `F_FULLFSYNC` (step `WAL unit tests`
  and the full run) and may press the 40-minute job limit; a job timeout cancels the evidence step. Phase 2 reads the
  run's timing and, if needed, lowers the count on macOS as Windows does.
- **deferred to phase 2:** the `cross-os-macos` comment in `ci.yml` still calls the journal Linux-only; `ci.yml` is
  phase 2's (criterion 6).
- **deferred to phase 2:** the workflow sets up no Node, so a Node-backed `fgos-git` test fails as plain noise in step
  `No Git door refuses the WAL`; phase 2 reads those failures.

## 10k scale test

Passed on Linux, run alone from the built test binary: `1 passed; 0 failed; 0 ignored`, 1726 s under the load above.
So all 34 Linux WAL tests pass. On macOS the same test passed in run 50235629051, and the whole `WAL unit tests` step
took 311 s, so the 40-minute job limit is not at risk; that deferred finding is closed with no change.
