# Phase 4 report: the test runner finishes on Windows

Scratch proof run (all six shards plus shard 1 with the default per-file timeout): GitHub run 50641731367, branch
`scratch/win-p04-11` (deleted). Earlier measurement runs: 50618529317, 50621462100, 50624016868, 50626869065,
50629515193, 50630360891, 50634124936, 50638810603.

## What was wrong, per cause

1. **No per-file time limit on Windows.** `startFileWatchdog` returned a no-op on win32 ("needs `ps`"), so a hung test
   file held the shard for ever. This is why shard 1 never ended. Fix: the watchdog reads the process table through
   PowerShell (`Get-CimInstance Win32_Process`, same line shape as `ps`), matches a test file's quoted, backslashed command
   line, stops the tree with `taskkill /PID <pid> /T /F`, checks the launcher's liveness with a pid probe, and refuses
   to start (`ready` never written, the run fails by name) when `powershell.exe` or `taskkill.exe` is not on PATH.
   Linux and macOS paths are unchanged. Proof: the case "a hung test file is killed with its whole process tree, named,
   and the rest of the suite still runs" runs and passes on Windows (detached grandchild killed too); hung files are named
   in every shard log ("timed out after 15xs").
2. **`could not determine cache directory` (ort-sys), then a hang.** The nested runners of `run-tests.test.mjs` build the
   host with an env that carries only `PATH`/`TMPDIR`. Cargo and rustup then resolved their homes from the test's scratch
   `USERPROFILE` (installing the toolchain and fetching every crate again) and ort-sys had no profile folders. Fix, once for
   every platform: `cargoToolchainEnv` (git-addon-stage.mjs) adds `CARGO_HOME`/`RUSTUP_HOME` from the account's own home
   (the user database, not `HOME`) and, on Windows, `USERPROFILE`, `HOMEDRIVE`, `HOMEPATH`, `APPDATA`, `LOCALAPPDATA`,
   `SystemRoot`, only where the caller env has no such name (compared without case on Windows). Used by the three cargo
   spawn sites (`ensureHostBin`, `ensureGitAddon`, `ensureReleaseArtifacts`). `HOMEDRIVE`/`HOMEPATH` also join the
   suite env keys.
3. **Test portability inside `run-tests.test.mjs` and `test/helpers/**`.** Scripts imported a bare `C:\...` path (an ESM
   specifier is a URL): now `new URL(...).href` (fixture-dir.test.mjs and five cases of run-tests.test.mjs; this
   was the second hang: a child that crashed before printing `ready`, awaited for ever). `os.tmpdir()` reads
   `TMP`/`TEMP` on Windows: the private-root case sets them. `sleep` as a child became `node -e setTimeout`.
   config-fixture.test.mjs read a POSIX mode on Windows (hand-over from phase 1): guarded.
4. **Named gaps** (all four skipped only on win32, listed in `test/cli/helpers/windows-gaps.mjs`):

   | gap | cases | cause | row |
   |---|---|---|---|
   | `stray-scan` | 2 (stray named and stopped; stray that cannot be stopped) | the process door cannot scan Windows processes, `stopStrays` has nothing to look at | p-j2xqktybbx |
   | `signal-delivery` | 3 + 3 (SIGTERM cleanup, SIGTERM keeps signal status, own SIGINT handler; gate killed by SIGTERM/SIGINT/SIGHUP) | Windows has no signals; a killed process runs no handler | p-oeoakl474h |
   | `door-kill` | 1 (journal read while the door kill is held open) | the Windows watchdog kills with taskkill, not the door signal the case hooks | p-hb7pdnuqut |
   | `confinement` (existing) | 1 (fixture root) | `/var/tmp` fixture root exists only for confined workers | p-5pyfijglea |

## Proof

Windows scratch run 50641731367 (windows-latest, `FGOS_FULL_SUITE_QUEUE=off`):

- shard 1 with the DEFAULT per-file timeout (`s1-default`): ends by itself with its own verdict, 74 pass, 0 fail,
  12 skipped (the named gaps), no file timed out, 170 s runner wall; no temp directory left.
- Shards 1 to 6 with the scratch cap `FGOS_TEST_FILE_TIMEOUT_MS=150000` all end by themselves (see times below). Their
  remaining reds belong to the other phases (config, event store, lock driver, portability, crates); the hung files
  the watchdog now names are: closing-block, fgctl-uninstall (shard 3), fgctl-init-activation, fgctl-upgrade,
  full-suite-queue (2), fgctl-init (4), install-ps1, fgctl-init-download, checks-doctor-config, dir-resolution (5),
  fgctl-init-download-sources (6). Shard 1 under the 150 s scratch cap times out because its nested cold cargo build
  takes longer than the cap on a loaded runner; it passes with the default (see above).
- Linux: `npm test -- test/scripts/run-tests.test.mjs test/cli/helpers/windows-gaps.test.mjs test/helpers/*.test.mjs
  test/scripts/test-dep-recorder.test.mjs test/scripts/test-git-config-guard.test.mjs`: 108 pass, 0 fail. macOS paths
  untouched (every Windows branch is `process.platform === 'win32'`).

## Time budget for phase 9 (Windows, cold cache, GitHub-hosted windows-latest)

"runner wall" is the `suite:` line (the `node --test` run); "step" is the whole `npm test` step including staging and the
nested release build, measured with the scratch cap of 150 s per file (a hung file costs 150 s here and 600 s with
the default limit, so each unfixed hung file adds up to 450 s per shard).

| shard | runner wall | step total | hung files named at the cap |
|---|---|---|---|
| 1 (default timeout) | 170 s | 338 s | 0 |
| 2 | 236 s | 433 s | 3 |
| 3 | 240 s | 492 s | 2 |
| 4 | 197 s | 385 s | 1 |
| 5 | 365 s | 620 s | 4 |
| 6 | 194 s | 445 s | 1 |

Before a shard step, a cold `cargo build --locked --release --workspace` took 20 to 35 minutes with the runner pool
busy (the rust-cache did not restore for a scratch branch). The step times above exclude it. Size the job at the
cold build plus ~10 minutes per shard today; every hung file other phases fix returns up to 7.5 minutes.

## Not done / for other phases

- Shard 1 needs ~150 s of nested cold cargo build inside `run-tests.test.mjs` (inner runners build the debug host with
  a bare env). A warm target dir (a `cargo build -p fgos` step beforehand) removes it; phase 9 can add it. Not a
  hang.
- `test/helpers/config-fixture.test.mjs` other cases (Config refuses on Windows): phase 1 (landed).
- No doctor or spec row changes.

## Hand-overs

None required. Hung files listed above belong to phases 2, 3, 5 and 6 by cause.
