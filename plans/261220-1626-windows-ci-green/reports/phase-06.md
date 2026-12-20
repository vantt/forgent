# Phase 6 report: Node suite portability (cli, runner, host, fgctl)

Proof: Windows scratch run 50619026020 (branch `scratch/win-p06-1`, deleted afterwards) ran every `*.test.mjs` of
`test/cli`, `test/rust-host`, `test/runner`, `test/run-supervisor`, `test/workflow`, `test/skills`, `test/identity` in four
jobs. It carried one extra commit that is NOT landed: the one-line sh launcher fix below. Linux: the touched files
(65 cases) green locally, 1 pre-existing skip.

## What was wrong, per cause, and the fix

| cause | cases | fix |
|---|---|---|
| `fgos.cmd` launcher case spawned `cmd.exe` without `FGOS_STATE_HOME`, so the launcher read the default store ("active release entry not found"). The cmd launcher itself is right. | 1 | the case passes the store through the environment as init wrote it (`fgctl-init-download-sources.test.mjs`) |
| `verify` message matched with `bin\/fgos`; Windows prints `bin\fgos` | 1 | regex takes either separator |
| `fgctl uninstall` case ran the sh launcher as a program | 1 | uses `runShim`, like the other launcher cases |
| `/usr/bin/git` in the mint-door case | 1 | `git` by name |
| `new URL(...).pathname` gave `/D:/...` and then `D:\D:\...` | 1 | `fileURLToPath` |
| dead-vocabulary guard: CRLF checkout hid the decision-history headings, and a backslash relative path missed the recorded-vectors exemption | 2 | split on `\r?\n`, normalise the separator |
| `bin:` entry expected `fgos` where Windows resolves `fgos.exe` | 1 | expectation resolves the `.exe` beside the program |
| closing-block project PATH was `/usr/bin:/bin` only, so git was not found | 3 (see below) | Windows keeps the machine PATH |
| terminal-mode run-supervisor cases: `mkdtemp('/tmp/...')`, bwrap, a POSIX herdr stand-in | 9 | named gap `confinement` (row p-5pyfijglea), helper `test/cli/helpers/windows-gaps.mjs` (+ its own test) |
| PATH script shims cannot stand in for git, node, cargo: a Windows spawn finds `.exe` only. Harness child-process evidence (2 cases) and the fgos:dev door with a stub cargo (1 case) | 3 | named gap `path-shim` (row p-emr6bbfm2i); the harness stdin case, which never needed the shim, is its own test again |

Result of the run: `test/rust-host` first half: 53 pass, 9 skipped (named gaps and macOS/Linux-only), 3 red. `test/rust-host`
second half: 4 red. `test/cli` 22 red, `test/runner` etc. 18 red. Every one of the 47 reds is a consequence or a hand-over, below.

## Consequences of phases 1 to 3 (not touched here)

- Config (`config-platform-unsupported`): cli/dir-differs-from-cwd (3), execution-outcome-exit-codes (6), fgos-case-doors (5),
  fgos-workflow (4), fgos-workflow-propose (2), runner/dispatch (7), herdr-claude-invocations, herdr-provider-invocations,
  committed-config-login-stores (each fails at import reading the committed config), workflow/guide-schema (1),
  rust-host/release-tree "coding pack" (1).
- Event Store (`event-store-unsupported-platform`): skills/fgos-coding-knowledge (1), cli/fgos-setup (the store `locks`
  directory is never created), rust-host/harness "host-against-host" (6 inner cases exit 2) and release-tree R3 (same).
- Lock driver: runner/worktree-ports (5: `holderLock.lockFd`, `borrow-spawn-failed`), cli/fgos-lock-fence (the refusal
  carries no holder pid on Windows).
- rust-host/closing-block (3) needs a doctor that is ok. The doctor on the run listed 26 rows, most of them Config, Event
  Store and lock-borrow-vectors; after phases 1 to 3 phase 9 must re-measure it. Rows that may still stay on Windows after
  that and need a decision there: `project-fgos-launcher` (the case installs the POSIX `launcher.sh` as `fgos`),
  `agent-shell-pinned` (the case pins `/bin/bash`, so no bash is pinned on Windows), `bwrap-available` and the confinement rows.

## Hand-overs

1. **Phase 5 (`packages/distribution/rust/src/shim.rs`, sh launcher body): the sh launcher rejects a Windows state root.**
   Git Bash gets `C:\Users\...` from `FGOS_STATE_HOME`, the launcher rewrites `\` to `/` and then requires `/*`, so it
   refuses `C:/Users/...` with exit 3 ("the state root ... is not an absolute path"). Four cases are red on main for this
   alone: fgctl-init (R11), fgctl-init-preflight-tail, fgctl-upgrade (2).
   Fix (proved by run 50619026020, where all fgctl init/upgrade/repair/uninstall cases went green):
   `case $_fgos_store in /*|[A-Za-z]:/*) ;;` in `sh_body`. The `fgos.cmd` body needs no change. The golden for the sh body
   and the `launcher.rs` tests that quote the line must be regenerated with it.
2. **Phase 7 (`apps/fgos/src/wiring/resource_check.rs`, around line 160): `resource-check` refuses every plan on Windows with
   `input-unsupported-platform ... no no-follow open on this platform`.** Proved by a probe of the staged host in the run. The
   case `rust-host/resource-check-door.test.mjs` stays red until the no-follow open exists on Windows
   (`FILE_FLAG_OPEN_REPARSE_POINT` plus a reparse-point check on the opened handle).
3. **Phase 8 (`packages/identity`): `fgos identity mint d-adr` fails on Windows with `the counter could not be read or
   written (Access is denied. (os error 5))`** in a fresh repository without a remote (`test/identity/mint-door.test.mjs`
   passes `git` by name now and reaches that error). Probably the counter ref is replaced over an open file.
4. **Phase 4 / 5 (`test/helpers/terminal-host-harness.mjs`, used by `test/plugins/terminal-skill-attach.test.mjs`):**
   `listen EACCES ...\herdr.sock`. Node on Windows listens on a named pipe (`\\.\pipe\...`), never on a file path; the harness
   needs the pipe name for the fake herdr's socket, and the code under test must accept it as `HERDR_SOCKET_PATH`.
5. **Lead: consolidate the gap helper.** `test/cli/helpers/windows-gaps.mjs` (API of `macos-gaps.mjs`) lives in this
   phase's footprint because `test/helpers/**` is phase 4's. Other phases that need a named Windows gap can import it, or the
   lead can move it to `test/helpers/` in one commit (importers: `test/rust-host/harness.test.mjs`, `help-routes.test.mjs`,
   `test/run-supervisor/terminal-cutover.test.mjs`, `terminal-crash-matrix.test.mjs`).
6. `test/run-supervisor/support/terminal-harness.mjs` and `direct-harness.mjs` still name `/tmp`, `/usr/bin/bwrap` and a
   `#!/bin/sh` herdr wrapper. They only run where bwrap works, so they were left alone; they are what the `confinement` gap
   (row p-5pyfijglea) removes when a Windows backend exists.

## Named gaps and rows

| gap | rows | tests it skips on Windows |
|---|---|---|
| `confinement` | p-5pyfijglea | terminal-cutover (8), terminal-crash-matrix (1) |
| `path-shim` | p-emr6bbfm2i | harness R5 child evidence, harness R6 injected child, help-routes fgos:dev door |

## Not done

Phase stays NOT done: the sh launcher fix (hand-over 1) is outside this footprint, so four launcher cases stay red on main
until phase 5 lands it, and `closing-block`, `resource-check-door`, `mint-door` wait on phases 1 to 3, 7 and 8.
The first half of `test/rust-host` (fgctl init, upgrade, closing-block) took about 95 minutes on a Windows runner, with the
closing-block cases alone at about 3 minutes each; a leg that shards by file weight should give these files their own shard.
