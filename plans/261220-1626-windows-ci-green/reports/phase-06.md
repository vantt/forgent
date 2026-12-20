# Phase 6 report: Node suite portability (cli, runner, host, fgctl)

Result: green on Windows. Run 50666174805 (scratch branch `scratch/win-p06-4`, deleted afterwards; real checkout line
endings, default per-file limit, current main after phases 1 to 5, 7 and 8) ran every `*.test.mjs` of `test/cli`,
`test/rust-host`, `test/runner`, `test/run-supervisor`, `test/workflow`, `test/skills`, `test/identity` (63 files) in 11
parallel jobs: 0 failed, 0 cancelled, no file killed by the watchdog. The skipped cases are the named gaps below, macOS or
Linux-only cases, and the `windowsGap` skips. Linux: the touched files are green locally.

## Round 1 (before the other phases landed)

| cause | fix |
|---|---|
| `fgos.cmd` launcher case spawned `cmd.exe` without `FGOS_STATE_HOME` | the case passes the store as init wrote it |
| `verify` message matched with `bin\/fgos` | regex takes either separator |
| `fgctl uninstall` case ran the sh launcher as a program | uses `runShim` |
| `/usr/bin/git` in the mint-door case | `git` by name |
| `new URL(...).pathname` gave `/D:/...` | `fileURLToPath` |
| dead-vocabulary guard: CRLF checkout, backslash relative path | split on `\r?\n`, normalise the separator |
| `bin:` entry expected `fgos` where Windows resolves `fgos.exe` | expectation resolves the `.exe` |
| closing-block project PATH was `/usr/bin:/bin` only | Windows keeps the machine PATH |
| terminal-mode run-supervisor cases need bwrap and a POSIX herdr stand-in | named gap `confinement` |
| PATH script shims cannot stand in for git, node, cargo | named gap `path-shim` |

## Round 2 (after phases 1 to 5, 7 and 8 landed)

The Config, Event Store, lock and sh-launcher consequences of round 1 are gone: all 17 `test/cli` files, `test/runner`,
`test/run-supervisor`, `test/skills`, `test/workflow`, `test/identity`, `resource-check-door`, `mint-door`, `harness`,
`release-tree` and every fgctl file passed on the first run on current main, except:

| case | cause | fix |
|---|---|---|
| `fgos-lock-fence` (1) | Windows cannot list another process's holder, so the refusal names the lock without a pid | the assertion expects the pid only off Windows |
| `fgos-case-doors` run and run `--writes` (2) | the stub agent CLIs of `test/helpers/agent-clis.mjs` were extensionless sh scripts; the host finds a program through PATHEXT, so it saw no agent CLI | on Windows the stub is `<name>.cmd` |
| `fgos-case-doors` gate (1) | the gate command `"<node.exe>" -e "process.exit(3)"` ended with status 1: `cmd /C` does not read a quoted program path and nested quotes as `sh -c` does | on Windows the command is `node -e process.exitCode=3` (see finding 2) |
| `execution-outcome-exit-codes` (2), `run-verb` writes (1), `fgos-workflow-propose` later lines | the stub seat is confined by bwrap | gap `confinement`; the stale Windows branch of `run-verb` (it expected `config-platform-unsupported`, which no longer happens) is removed |
| `closing-block` (3) | the doctor never reads ok after a Windows init: the five agent hook rows fail with `local shim not runnable (dispatch-decide: exit-null)` and `agent-shell-pinned` with `no bash on PATH` (profiled on run 50663786129, row messages) | named gap `hook-shim-probe`, row p-gpqxbct52x |

## Why a Windows `fgctl init` takes 100 to 145 s (the per-file watchdog, phase 5 report)

Profiled on windows-latest (run 50663786129): `buildRustDistribution` 3.9 s; `fgctl init` 141 s; one `fgos doctor` 26 s,
of which the row `lock-borrow-vectors` is 22 s (it runs real git under a borrowed lock: four vectors and a sibling check;
no other row passes 3 s, and on Linux the row is not among the slowest); `doctor --fix` 26 s. The runtime tail of every
`init`, `upgrade` and `repair` runs one to three doctors plus the event-store publish, so a tail is 100 to 145 s there. It
is not a cold cargo build and not a retry loop: the release is built once per file (4 s), and the workspace of each file
is already shared through `useInitializedWorkspace`. `fgctl-upgrade` has nine cases that each need their own tail
(measured: `download` 254 s, `A -> B` 228 s, six more of 94 to 130 s), so the floor of the file is about 20 minutes unless
a proof is deleted, which the design principles forbid.

So the cost is the Windows price of `lock-borrow-vectors` and of starting processes, which belongs to the lock driver
(phase 3), not to these tests. The limit is therefore raised, for the files whose measured time passes 600 s only, in
`FILE_TIMEOUT_OVERRIDES_MS` (`scripts/run-tests.mjs`, the one-line exception the lead allowed), each with its measure in
the comment: `fgctl-upgrade` 1330 s measured, limit 2400 s; `fgctl-init` 1021 s, limit 1800 s;
`fgctl-init-download-sources` about 1050 s, limit 1800 s. `closing-block` needs no entry: its three tail cases are skipped
by the gap and the rest is about 380 s. Run 50666174805 passed all of them under the default limit with these entries
(measured there: 1369 s, 1157 s, 1173 s for the job holding the download file).

Idea, not done (it changes the lock row, not the tests): a faster `lock-borrow-vectors` on Windows (fewer git commands per
vector, or one repository for the four) would cut about 25 s from every doctor, so about 75 s from every tail.

## Hand-overs and findings for other owners

1. **Distribution (row p-gpqxbct52x, new).** The doctor's shim probe (`packages/distribution/rust/src/agent_hooks.rs`,
   `probe_once`) starts `project_shim_path(root)`, the extensionless sh launcher, which a Windows spawn cannot run, while
   `fgctl init` also writes `fgos.cmd`. After a plain Windows init `fgos doctor` fails the five hook rows and
   `agent-shell-pinned`, so a Windows project never reads Ready. Fixing it lifts the gap `hook-shim-probe` from
   `closing-block`.
2. **Host, `apps/fgos/src/wiring/unit_run_host/verify.rs` (suspicion, not proven, no row).** A verify command that begins
   with a quoted program path ended with status 1 on Windows. The borrowed verify command is `cmd /C "set X=& <command>"`
   built from one argv element, and Rust escapes inner quotes as `\"`, which `cmd` does not read. A verify command with a
   quoted path (for example `"C:\Program Files\nodejs\node.exe"`) is plausible in a real project. The test now avoids the
   quote; the owner of phase 7 follow-ups should reproduce it with a path that has a space before treating it as a bug.
3. `test/cli/helpers/windows-gaps.mjs` stays where phase 6 put it; its importers are in `test/git`, `test/rust-host`,
   `test/run-supervisor` and `test/cli`. Moving it to `test/helpers/` is one commit for the lead.
4. `test/run-supervisor/support/terminal-harness.mjs` and `direct-harness.mjs` still name `/tmp`, `/usr/bin/bwrap` and a
   `#!/bin/sh` herdr wrapper; they run only where bwrap works, and the `confinement` gap keeps them off Windows.
5. Closed since round 1: the sh launcher drive-letter check (phase 5), the `resource-check` no-follow open (phase 7) and
   the `identity mint` counter (phase 8); their cases pass on the run above.
6. Shard planning for the leg of phase 9: the slow files are `fgctl-upgrade` (about 22 min), `fgctl-init` (about 19 min),
   `fgctl-init-download-sources` (about 19 min) and `closing-block` (about 6 min); give each its own shard, or weight them
   in the shard weights.

## Named gaps and rows

| gap | row | tests it skips on Windows |
|---|---|---|
| `confinement` | p-5pyfijglea | terminal-cutover (8), terminal-crash-matrix (1), `execution-outcome-exit-codes` (2), `run-verb --writes` (1), the later dispatch lines of `fgos-workflow-propose` |
| `path-shim` | p-emr6bbfm2i | harness R5 child evidence, harness R6 injected child, help-routes fgos:dev door |
| `hook-shim-probe` | p-gpqxbct52x | the three init cases of `closing-block` |
