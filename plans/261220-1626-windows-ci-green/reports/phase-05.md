# Phase 5 report: Node suite portability: setup, hooks, docs, scripts

Every file of the phase footprint, and `cargo test -p fgos-distribution`, is green on a Windows runner (a default
`core.autocrlf` checkout, as the real leg has it), or skips by a named gap with a backlog row. Linux: the touched Node
files (236 cases in two runs) and `cargo test -p fgos-distribution` (274 + the integration targets) are green; macOS has no
file of its own touched (every change is a platform-neutral rewrite or is guarded to Windows).

## What was wrong, per cause, and the fix

| cause | cases | fix |
|---|---|---|
| CRLF checkout drift: a Windows checkout turned byte-exact text into CRLF (vendored `packages/yaml-doc/third-party/**`, held text `.fgos/instructions/outside/**`, `core/instructions/head-*.md`, generated `docs/platform/**` blocks, the supervision golden plan, the retired `.fgos/config.json` tombstone) | 6 Rust crates red (yaml-doc 1, agent-context-engine 1, agent-start-context 4, supervision 1, human-gate 3, coding ~20) | ONE mechanism: `* text=auto eol=lf` at the top of `.gitattributes`. Later rules (`-text` under `packages/*/contracts/**`, `*.sh`) still win. It also fixes a user's own checkout of this repo. The index already held LF, so Linux and macOS bytes do not change; the 6 index files that hold CRLF (captured terminal output) stay as they are |
| sh launcher refused a Windows state root (`C:/Users/...` is not `/*`, exit 3) | 4 fgctl cases (init, init-preflight-tail, upgrade x2) | `case $_fgos_store in /*\|[A-Za-z]:/*) ;;` in `sh_body`; a unit case runs the launcher with `C:/...` and `C:\...` roots and expects it to go on to name the release instead of refusing the root |
| the generated omp and pi extensions imported a bare `C:\` path | 10 | it was the TESTS: the extension itself imports only `node:` builtins (the test asserts it). The tests now import the file through `pathToFileURL` |
| `/bin/sh` named in hook tests | 3 | the platform's `sh` (Git for Windows puts it on PATH) |
| census drift test used a PATH-shim `git` script | 1 | counts `cat-file` children through Git's own `GIT_TRACE` file (same assertion, portable) |
| doctor and timer tests that still expected the Config refusal | 1 (`timer`) | the refusal case is deleted (the behaviour is gone); the real-config-read case owns it and runs everywhere |
| door rows of the architecture test were red on trunk, on Linux too | 1 test, 3 rows | `fsync` row: Windows backend of the door named, a call that is gone dropped; `process control` row: the watchdog's signal-0 liveness probe named |
| mutation census stale and one undeclared spawn site (the host executable of the lock semantics probe) | 1 | declared as `configured-binary` and the census regenerated |
| scripts printed backslash relative paths (`core\agents\x.yaml`, `git add plugins\...`) | 4 | `prepare-release` and `project-agents` spell repository paths with `/` (also makes the generated stamp identical on every host) |
| `doc-health` put every document on one command line: `ENAMETOOLONG` on Windows (32767 characters) | 1 | classify and placement go to the host in calls that each fit a 24000-character budget and the answers are joined (`inArgvChunks`) |
| test dependency recorder recorded `data\note.txt` and missed a Windows path used as a started or passed binary | 1 | records `/` paths; the wrapper and `bash -c` binary detection read a drive-lettered or backslash path |
| fixtures: `new URL().pathname`, `/etc/hosts`, `/bin/sleep` | 3 | `fileURLToPath`, `process.execPath`, an executable copy of that name |
| doctor comparison embeds each process's own id; token file mode is 0666 on Windows | 2 | the comparison normalises the writer row's pid; the mode is read only where modes exist |
| mode of an existing AGENTS.md | 1 | mode asserted only where modes exist |

## Proof (Windows scratch runs, branches deleted)

| run | what | result |
|---|---|---|
| 50643700308 | cargo of the six CRLF crates, `fgos-distribution`; four npm jobs over the footprint (before the later fixes) | 6 CRLF crates: 0 red (was ~30); `fgos-distribution`: 1 red (the timer case, fixed below) |
| 50647191928 | `fgos-distribution`, same files, after the first fixes | `fgos-distribution`: 217 + 70 + 3 + ... pass, 0 red, the install sweep case passes |
| 50653688671 (final) | `fgos-distribution`; setup shard (14 files), scripts shard (36 files; `run-tests.test.mjs` excluded, phase 4 owns it), docs/githooks/e2e/plugins/architecture, fgctl init, fgctl stage/activation/download/preflight-tail, per-file limit 20 min | setup 124 pass, 0 fail, 16 skipped by named gaps; docs/e2e/plugins/arch/githooks 149 pass, 7 skipped; fgctl init 8 pass; fgctl rest 27 pass; scripts 419 pass and the 2 fixed afterwards: doc-health and test-dep-recorder |
| 50654380976 | doc-health + test-dep-recorder; fgctl-upgrade; fgctl-uninstall (limits 15 and 55 min) | doc-health green; fgctl-upgrade 18 pass, 1 skipped (the holder-lock gate case, a pre-existing gap); fgctl-uninstall pass. test-dep-recorder had 2 further spellings (fixed after, below) |
| 50656917453 | `node --test test/scripts/test-dep-recorder.test.mjs` | pass |

Reading the table: every file of the footprint has a green Windows run, but not all on one commit: the last code
commits (`doc-health` chunking, the recorder) were each proven by their own small run, and nothing else changed after run
50653688671. The scratch workflow was never normalised for line endings.

## Named gaps (never silent skips)

| gap (helper `test/cli/helpers/windows-gaps.mjs`) | row | tests it skips on Windows |
|---|---|---|
| `script-executable`: a Windows spawn runs only an executable image, so a `.mjs` or extensionless sh script cannot be the host or the project shim | p-ydahg7epbc | root-file-guard-hook 6, agent-hooks omp/pi 7, instruction-projections 2, outside-labels 3 |
| `mailbox-record`: `mailbox status` answers no record on Windows, so the doctor `mailbox-hook` row says `no answer` | p-ha5c5pogm6 | doctor-registry 1 |
| `argv-backslash`: Git Bash started from Node halves a run of backslashes in a `-c` argument, so the delete guard glob `*\\[bfnrt]sh*` does not match the escaped-newline vector `ls\nsh` | p-4zil3e3yjs | one vector inside the three delete-guard cases (the other vectors still run) |
| `confinement` (existing, p-5pyfijglea) | | terminal-skill-attach 1 (the herdr port case; the file scan case runs) |

The `script-executable` row also records the real defect behind the omp and pi cases: the generated extensions spawn the
extensionless sh shim, and the Windows shim form is `fgos.cmd`, so those two agents' hooks do not run on Windows. The
`argv-backslash` row records measured variants that survive the halving (`*[\\][bfnrt]sh*` and `*[!A-Za-z0-9][bfnrt]sh*`), and
that changing the text makes installed hook rows drift once: an owner call, so it is not done here.

## Hand-overs

1. **CRLF tolerance in `fgos_config::files::is_tombstone` (packages/config, closed to this phase).** `.gitattributes` fixes
   THIS repository's checkout. A user's own fgOS project on Windows has no such file, so a CRLF `.fgos/config.json` tombstone
   reads there as a live legacy config (`config-legacy-shadowed`). Proposal: compare after dropping `\r`. Owner's choice (phase 1's crate).
2. **Phase 4 / 9: `test/rust-host/fgctl-upgrade.test.mjs` runs 1294 s on a Windows runner** (18 cases, five of them 95 to 250
   s each because every case builds and verifies a real release). `FILE_TIMEOUT_OVERRIDES_MS` is empty, so the default limit
   kills the file. It needs an override of about 30 minutes, or a shard of its own. fgctl-init (8 cases of about 100 s each) and the doctor
   files (`checks-doctor-config`, `dir-resolution`: over 150 s each) are the next heaviest.
3. **Phase 4: `test/helpers/terminal-host-harness.mjs`** (`listen EACCES herdr.sock`): the Windows listen needs a named pipe
   AND the host's herdr driver refuses on Windows; the case is held by the `confinement` gap, so nothing is left to do in the helper
   until that row lands.
4. **Phase 7 / 8:** the `mailbox-record` gap needs a measurement of what `fgos mailbox status --json` answers on Windows
   (`apps/fgos/src/wiring/doctor/mailbox.rs`, `mailbox_verbs::status_for_root`).
5. `scripts/lib/test-dep-recorder.mjs` is phase 4's file; phase 4 had landed, so the two fixes went in here (one commit each).
6. The hand-over about `a_sweep_never_fails_when_a_writer_renames...` belongs to `fgos-durable-file` (phase 8); in
   `fgos-distribution` the install sweep case passes on Windows (run 50647191928 and later).

## Doctor and spec rows

- `packages/distribution/contracts/doctor-registry.v1.json`: no edit. Neither `config-platform-unsupported` nor a row text of
  `event-store-lock-dirs` lives there (rows carry only id and owner); phase 7 already changed the judging text of
  `event-store-lock-dirs` (a848eaf6a1).
- `changelog.d` (phase 9): "Windows checkouts keep text files LF", "the sh launcher accepts a Windows state root".

## Owner questions

None blocking. One decision waits in row p-4zil3e3yjs: whether to change the generated delete-guard glob (and so every
installed hook row once) to survive Git Bash argument handling, or accept the gap on Windows.

## Addendum: dir-resolution doctor comparison (run 50708959051, shard 5/6)

Symptom: the test "fgos doctor run bare from a linked worktree reports the same checks as running directly at the main
checkout" failed on Windows; the two check lists differed in exactly one row.

Cause (measured; not a path-spelling problem): the row was `lock-borrow-vectors`. The bare run answered "the borrow
vectors did not finish within 30 s" (fail) while the run at the main checkout answered green. Path spelling, verbatim
paths, case and main-checkout detection agree between the two runs; every other row was identical. The 30 s bound in
`apps/fgos/src/wiring/doctor/holder_lock.rs` is a hang guard whose comment claimed the vectors take "well under a
second". They start dozens of git children and write thousands of loose objects. A Windows runner measured (per-row
`elapsedMs`, probe run 50720659601) 30 s (timed out), 27 s and 18 s for three consecutive doctors, so the verdict
depended on which of the two runs was slower. Reproduced 2 of 2 before the fix (run 50717933947).

Fix: `BORROW_VECTORS_TIMEOUT` is 120 s. It is still a hang guard and still fails the row on a real hang; its comment now
states the measured Windows cost. No test was changed. Linux and macOS behaviour is unchanged (about a second there).

Proof: Windows scratch run 50723390132 (the test file alone, three parallel jobs): 2 pass, 0 fail in each of the three.
The cold first doctor of a job took the vectors 30 to 40 s (the old bound would have failed all three), the warm ones 17
to 21 s. Linux: cargo fmt --check, clippy --locked -D warnings -p fgos --all-targets, cargo test -p fgos
and `npm test -- test/setup/dir-resolution.test.mjs` (2 pass) green.

Not fixed, no row: a doctor run costs 30 to 45 s on Windows, mostly `lock-borrow-vectors` (18 to 30 s),
`seat-binding-dry-bind` and `blind-steps-use-proven-pools` (about 6 s each); the file's 110 s is three such runs.
Shared file touched: `holder_lock.rs` only (the doctor lock rows).
