# Phase 7 report: the host and the execution crates on Windows

Status of the phase: NOT done. Eight crates are green on Windows; two crates keep reds that are another phase's causes
(listed under Hand-overs). Everything below that is stated green was proven on a GitHub Windows run; everything landed was
also run on Linux (`cargo test` of each touched crate, the touched Node tests, `cargo fmt --check`, the git-one-door scan:
0 undeclared sites).

## Proof

| run | branch (deleted afterwards) | what it was |
|---|---|---|
| 50630616905 | `scratch/win-p07-1` | baseline on main before any fix |
| 50635625345 | `scratch/win-p07-2` | first fixes; found the `fgos` build break (`fgos_mailbox::limits` gated) |
| 50638589778 | `scratch/win-p07-3` | after the Config stubs, path helper and the vector adaptations |
| 50640600057 | `scratch/win-p07-4` | after the real-path and fixture fixes |
| 50642731126 | `scratch/win-p07-5` | final measurement of every crate of the phase |
| 50644267062 | `scratch/win-p07-6` | only `fgos-run-supervisor`, after the trust store fixture fix (1 trust store case still red: a `..` resolved by the helper) |
| 50645149552 | `scratch/win-p07-7` | only `fgos-run-supervisor`, on the final tip: 119 pass, 1 red (the capacity floor, hand-over 2) |

Every scratch branch after the first carried one commit that is NOT landed: the one-line CRLF tolerance in
`fgos_config::files::is_tombstone` (hand-over 1), so that `fgos-human-gate` could be proven.

Result of run 50642731126 (the last run of every crate), Windows:

| crate | baseline reds | reds now |
|---|---|---|
| fgos-execution-engine | 67 | 0 (269 pass) |
| fgos-terminal-control | 17 | 0 (named gap, below) |
| fgos-session-host | 4 | 0 |
| fgos-host-runtime | 5 | 0 |
| fgos-execution | 5 | 0 |
| fgos-human-gate | 3 | 0 with the scratch-only tombstone change; 3 without it |
| fgos-process (shared helper, its own tests) | 0 | 0 |
| fgos-run-supervisor | 7 | 1 (run 50645149552, final tip): the capacity floor, hand-over 2 |
| fgos (`apps/fgos`) | 26 | 10 (hand-overs 3 to 7) |

## What was wrong, per cause, and the fix

| cause | cases | fix |
|---|---|---|
| `cfg(not(unix))` stubs answering `config-platform-unsupported` and `#[ignore]` tests "Config is not supported on Windows" (doctor config, init, head session, doctor terminal/execution/supervision, gate level, supervision, run-supervisor doctor) | about 20 tests and 10 stubs | stubs and ignores deleted, the real code path is ungated; `wiring::mailbox_config` and `fgos_mailbox::limits` (the limits loader, which only reads the Config snapshot) built on every platform |
| `resource-check` refused every plan (`input-unsupported-platform`) | 22 unit cases ran only on Unix, plus the Node door case | reads through `fgos_durable_file::open_beneath` on every platform; the three symlink and fifo cases stay Unix only (a symlink needs a privilege on Windows) |
| Event Store doctor fix text said "mode 0700" | 1 string | says "private (no write access for other accounts)" on Windows |
| forwarder `config patch` window "available on Unix only" | 4 | `read_patch_file` is the no-follow door of Durable File on every platform, `stage_patch` creates the private file with the platform's own mode; `libc` dependency dropped from session-host |
| host-runtime activation fixtures named a directory `sha256:<hex>` (os error 123) and a python grandchild used `os.fork` | 5 | `release_dir` helper (`sha256-<hex>` on Windows); `subprocess.Popen` instead of fork |
| cwd lock path carried the verbatim `\\?\` prefix while the registry spells it plain | 1 (production) | `plain_path` on the lock directory |
| a program the OS refuses to run: a text file named `*.exe` is "not a valid Win32 application" (126), a name without `.exe` is "not found" (127) | 1 | the fixture file gets the `.exe` suffix on Windows |
| recordings made on Linux (POSIX roots, `/` joins) compared with what Windows spells (`D:\r\run`, `\`, drive letters) | about 60 across engine, execution, run-supervisor, apps/fgos | one shared test helper `fgos_process::vector_paths` (`native`, `native_abs`, `native_text`, `posix`, `posix_str`, `json_escaped`; identity on Linux and macOS), used on the Windows side of the comparison; the recordings themselves stay untouched |
| JSON or TOML text built with `format!` or `replace` from raw Windows paths ("invalid escape") | 8 | `json_escaped` on every path put into such text |
| verify and syntax commands written for `sh` | 6 | `cmd` forms on Windows (`echo ... & exit 3`, `ping -n 31`, `if defined`) |
| real paths came back verbatim (`\\?\C:\...`) or as `RUNNER~1` short names and were persisted or compared with plain ones | 9 (production) | one `real_path` in the engine (canonicalize then `plain_path`), used by the unit run record, input pinning, hand-off roots, legality, terminal args and login homes; test scratch roots built the same way |
| run record and credential tree digest wrote `\` into a portable record | 2 (production) | `workerResultPath` and the tree digest name files with `/` on every platform |
| `resolve_task_spec_path` joined `a/b` onto a Windows root | 1 (production) | joins name by name |
| node aborted while initialising because the syntax check passed it only `PATH` | 1 (production) | `SystemRoot` is kept with the narrowed search path on Windows |
| portfolio read tracked-file lists and wrote index links with `\` | 5 tests, 1 production | one `slashed` spelling of repository-relative paths in `wiring/portfolio.rs` |
| doctor fixtures put stub programs on PATH without `.exe` | 8 | stubs named with the platform's executable suffix (also the bwrap stub); the config path assertions join name by name |
| home directory in tests set through `HOME` only | 3 | `USERPROFILE` set too |
| `/usr/bin/git` in a CLI test | 1 | `git` by name |
| fake-herdr shell script tests | 16 | named gap (below) |
| bwrap cage vectors (confinement policy, driver, request, the prepare op) | about 34 engine cases and 1 app case | named gap (below) |

## Named gaps (each has a backlog row)

1. **Confinement policy, driver and request vectors do not run on Windows** (row p-g4wltf3zwd). The bwrap cage has no Windows
   form; a seat that needs confinement is refused by name (`posture-unavailable`). Gated in `packages/execution/engine/tests/all.rs`
   (`confinement_driver`, `confinement_policy`, `confinement_request`), `src/confinement/policy/resolver.rs` (`seat_target_tests`)
   and `apps/fgos/src/wiring/execution_routes.rs` (`prepare_confinement_op_tests`), like `confinement_cleanup` already was.
2. **The herdr driver runs only on Unix** (row p-wjowxyjj5f). Herdr has no Windows build: the driver declares no capability there and
   refuses every operation by name. The 16 fake-herdr shell script tests are Unix only; `windows_declares_nothing` proves the
   refusal on Windows (three operations, the exact refusal text).
3. **The Claude config-dir grant is joined with `:` and cannot carry a Windows drive path** (row p-olugf3oz6s). One test of
   `citation_config_dirs` is Unix only.

One sub-assertion is not provable on Windows for a reason of the platform, not a gap in fgOS: `syntax_check` "no `node` on the search
path is `writes-unchecked`". Windows starts a program it did not find on the given path from the parent's own search, so a missing
`node` cannot be staged. The assertion stays for Unix; the parse-failure and pass cases run on both.

## Hand-overs (not my footprint, symptom and proposed fix)

1. **`packages/config/rust/src/files.rs::is_tombstone` (phase 1's crate).** A Windows checkout turns the tracked 41 byte tombstone
   `.fgos/config.json` into CRLF, so it reads as a live legacy config (`config-legacy-shadowed`). It reds the three `fgos-human-gate`
   cases and is the same family as phase 8's hand-over 2. Fix proved on every scratch run after the first: also accept
   `TOMBSTONE` followed by `\r\n` (`bytes.len() == text.len() + 2 && ends_with(b"\r\n")`). Alternative: `.gitattributes` `eol=lf` for
   `.fgos/config.json` (phase 5). A user's own Windows checkout of a fgOS project meets the same read, so tolerance is worth having.
2. **`packages/process/rust/src/facts.rs::memory_available_bytes` (phase 8).** No Windows reader, so "unknown" never holds a seat start
   and `controller_launch::a_seat_start_is_held_below_the_configured_floor...` stays red (1 case). Fix: `GlobalMemoryStatusEx`
   (`ullAvailPhys`, windows-sys feature `Win32_System_SystemInformation`). `disk_space` has no Windows reader either
   (`GetDiskFreeSpaceExW`, `Win32_Storage_FileSystem`).
3. **Lock and git-door causes (phases 3 and 4), red in `apps/fgos`:** `main_checkout_reset` 3 cases (`main-checkout-authority-mismatch`,
   `held by another process`), `supervision::done_is_refused_naming_the_ticket_only_while_the_heads_own_release_run_lives_with_its_lock_held`
   (the held lock is not seen), `git_incidents::a_ticket_read_returns_record_log_tail...` (`find_ticket` does not find a ticket whose
   runner is this process). Not diagnosed further.
4. **Git driver (`packages/git`):** `plan_branch_push` 2 cases fail with `remote-advertisement-failed: fatal: transport 'file' not
   allowed` against a local bare remote. Not diagnosed further.
5. **`outside_text::a_session_start_lists_the_changed_and_unheld_outside_units...` (1 case):** the SessionStart hook prints nothing.
   The test now sets `USERPROFILE`; the remaining cause is probably phase 8's hand-over 2 (CRLF of `.fgos/instructions/outside/**`),
   not confirmed.
6. **`doctor::workflow` 2 cases** (`a_project_definition_of_a_shipped_id_is_the_blind_unit_judged`,
   `..._is_the_one_bound_and_the_message_names_it`): after the stub fix the blind pool still binds the mistral executors through the
   herdr and cli transports, and a dry bind reports `runner.loops.reviewed.maxRounds` undefined. Both read the effective config of a
   fixture project; not diagnosed further (probably the Windows read of a legacy `config.json` beside the fixture).
7. **`apps/fgos/tests/windows_borrow.rs`** (job-keeper) is phase 3's; the reds that carry `borrow-spawn-failed` or `job-keeper did not
   acknowledge` were ignored as instructed.
8. **Footprint exception, for the lead:** `packages/process/rust/src/vector_paths.rs` (new, feature `test-support`) and one line in
   `packages/process/rust/src/lib.rs`; `packages/execution/rust/Cargo.toml` gains `fgos-process` as a dev dependency;
   `packages/mailbox/rust/store/src/lib.rs` loses one `#[cfg(unix)]` (the limits loader). All are low-conflict and were rebased on main.

## Doctor and spec rows

- `docs/platform/git/spec.md` (the "Writing runs native" paragraph) no longer lists `config-platform-unsupported` as a Windows
  refusal: changed in this phase. The `docs/platform/config/spec.md` line already said it is no longer a failure id.
- `event-store-lock-dirs` fix message: "private" on Windows (done). The Event Store spec already says it.
- After hand-overs 1 and 2 land, the Windows doctor rows `git-component-compatible`, the Config rows and the capacity rows should be
  re-measured by phase 9.

## Follow-up round: the hand-overs closed

Scratch run 50649276738 (`fgos`) is green on Windows; run 50646877713 had `fgos-run-supervisor` (120), `fgos-human-gate` (35),
`fgos-process` (85) and `fgos-config` (125) green with real checkout line endings, `fgos` red only on the cases below.

| Hand-over | Cause | Fix |
|---|---|---|
| 1 `config-legacy-shadowed` on a CRLF checkout | `is_tombstone` accepted one `\n` only | accepts `\r\n` too; case added to `files_select.rs` |
| 2 memory and disk readers | no Windows reader | `GlobalMemoryStatusEx` and `GetDiskFreeSpaceExW` in `platform/windows.rs`, feature `Win32_System_SystemInformation` |
| `main_checkout_reset` authority mismatch | verbatim trusted root against a plain lock path | compared in the plain spelling in `scoped_commit.rs` |
| `plan_branch_push` x2 | already fixed by the drive-path remote classification; green on current main | none |
| `doctor::workflow` x2 | tests built `core/workflows/x.yaml` with a `/`; the doctor prints `\` | tests join by component |
| `main_checkout_reset` held-lock message | holders are not listable on Windows, so no pid | the test expects the pid only on Unix |

Named gaps (rows): p-sxjkhfvguz (head tickets need the Unix head request socket: `git_incidents` ticket read, `supervision`
done-while-release-runs), p-nltemxpxeu (session-start hook is a stub on Windows: `outside_text` session start), p-qsirjkysny (the unit
harness cannot serve the borrow helper: two reset tests and the tail of the held-lock test).

## Addendum: the detached sync child on Windows

Cause: every `fgos init` on Windows recorded the fault `event-store-end-trigger: event-store-sync-child: no detached spawn on
this platform` (5 cases of `test/observe/invocation-fault-log.test.mjs`, run 50678577510 shard 4/6). `spawn_sync_child` in
`apps/fgos/src/invocation_doors.rs` was a Unix-only function with a `cfg(not(unix))` stub that still said the Event Store
does not run off Unix, while the Windows Event Store driver has landed.

Fix (one commit):
- `fgos_process::detached::spawn_detached` (Windows) has the signature and contract of `fgos_process::mapped::spawn_detached`
  (Unix): `DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP` (no console or window of the caller, own process group), stdin null,
  stdout and stderr to the log (append, create) or null, the caller's environment minus the containment watch token and
  `env_remove`, plus `env`; the handle is dropped at once so the child outlives the caller. `CREATE_BREAKAWAY_FROM_JOB` is not
  set: it fails with access denied where the parent's job forbids breakaway.
- `fgos_process::spawn_detached` is the one name on both platforms (re-export); the stub and the `cfg(unix)` gates on
  `spawn_sync_child` and `sync_child_args` are deleted.
- The same stub pattern in `wiring/workflow.rs` (a non-Unix `spawn_detached` that used a bare `Command` with no detach flags)
  now goes through the same door; its Unix body is unchanged.
- Unix (Linux and macOS) code paths are byte-identical.

Not changed on purpose (Unix-only features, not the Event Store): `rotate.rs` `spawn_executor`, `gateway_control.rs`
`spawn_gateway`, `head_relay.rs` `spawn_host_detached` (head sockets and gateway are Unix-only by their own contracts).
`mutation-census.v1.json` regenerated (the new Windows spawn site is counted, 0 undeclared).

Proof: Windows scratch runs 50683744750 (`cargo test -p fgos -p fgos-process`: all result lines ok, no failure; `test/observe/*`:
12 of 12 pass including all 7 invocation-fault-log cases) and 50686368748 (the final tip). Linux: `cargo fmt --check`,
`cargo clippy --locked -p fgos -p fgos-process --all-targets -- -D warnings`, `cargo test -p fgos -p fgos-process` green,
`test/observe/invocation-fault-log.test.mjs` 7 of 7, git-one-door scan 0 undeclared.

## Addendum 2: the detached child on Windows must not keep the caller's pipes

Symptom (lead): `test/rust-host/harness.test.mjs` R5 "host-against-host passes all coverage-floor cases" timed out at 15 s
on Windows for `fgos questions --json` (exit code null, stdout complete).

Cause: the first Windows detached driver used a plain `Command`, which starts the child with `bInheritHandles = TRUE`, so a
child that outlives `fgos` inherited every inheritable handle of the caller, among them the caller's stdout and stderr pipe.
A reader waiting for the end of the stream then waited for the sync child instead of for `fgos`.

Fix: `fgos_process::detached::spawn_detached` goes through the existing Windows spawn port
(`platform::windows_spawn::spawn`), which hands the child only the handles of its own three streams (an explicit handle
list); one door instead of a second spawn path. Test `windows_spawn::a_detached_child_does_not_hold_a_handle_the_parent_owns`:
an inheritable handle of the parent is not open in the detached child (the old driver fails it).
`test/rust-host/harness.mjs` removes its scratch directories with retries: on Windows a just-ended process (or a scanner)
keeps a directory busy for a moment, and one earlier run failed with EPERM there (no `fgos` process alive at that moment, the
removal succeeded after about 20 s).

Proof (Windows scratch run 50722620797, three parallel copies of the harness file): R5 passes in 2 of 3 and no copy shows the
pipe hold or an EPERM; `cargo test -p fgos-process` green (new test included). Linux: clippy `-D warnings`, fmt,
`cargo test -p fgos-process` green; `cargo check --target x86_64-pc-windows-gnu` of the crate with all targets clean.

Not closed: the third copy failed `coverage-dir-flag-override` (A and B both `TIMEOUT`, stdout empty, 15 s), i.e. the
process itself did not answer in the case's 15 s on a loaded runner (cold machine home, git floor probe). That is not the
pipe hold (nothing was printed, nothing to hold) and is a separate cause: the case timeout against a cold start.

## Addendum 3: the R5 case timeout on Windows

Symptom: `coverage-dir-flag-override` (A and B) ended `TIMEOUT` at 15 s with empty stdout in about one run of three.

Measured (Windows runs 50727178136 and 50728697977, the harness file five times on five machines):
- The host itself is not slow. A cold `questions --json` in a fresh machine home (the git floor probe, about fourteen
  contained git runs) took 1.15 s alone, about 2.0 s with six cold homes at once; a warm call took 0.09 s. The floor
  verdict is already recorded in the state root and reused (`git-floor-verdict.json` was written by the first call).
- The suite starts both entries of six cases at once, twelve host processes, and every case is slow on a loaded runner even
  when it passes: `read-version` 4 to 7.5 s, `unknown-verb` 6 to 10 s, `stderr-status` 8 to 12 s, and the slowest passing case
  of one run, `distinct-caller-cwd`, took 14.98 s against a bound of 15 s. The failing machine's cases ran 42 to 65 s.
- So the 15 s bound sat at the edge of the normal duration on every machine. No git probe or lock wait in production code was
  found to be the cause (nothing printed, nothing recorded), so there is no production fix to make.

Fix: the default case bound of the parity harness is 60 s on Windows (15 s elsewhere, a case's own `timeoutMs` still wins).

Proof: Windows scratch run 50730931416, the harness file on five machines: 5 of 5 green (17 pass, 0 fail each), no TIMEOUT and
no other failure. Linux behaviour is unchanged (the bound is the same there).
