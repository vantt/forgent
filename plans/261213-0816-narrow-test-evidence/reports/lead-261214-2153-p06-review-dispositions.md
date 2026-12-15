# Phase 6 review dispositions

Review of `d7674813b3` (branch `narrow-test-evidence/p06`) against `phase-06-rust-binaries-large-crates.md`, by an
independent reviewer subagent, 2026-12-14 21:50.

What held: no test file dropped (each top-level `tests/*.rs` of the five crates is exactly one of a declared target
or an `all.rs` `#[path]` module), every set_var/re-exec/signal file and every externally named `--test` target stays
separate, the `.rs` diff only rewrites `mod X;` into `use crate::X`, workspace test targets 360 -> 259.

| # | Finding | Disposition |
|---|---|---|
| 1 | `clippy::duplicate_mod` in the fgos, event-store and run-supervisor aggregates (helper loaded twice in one binary: `sync_support` loads `common`; `portable` declared by three joined files and loads `support/wait.rs`; fgos `migrate_portfolio.rs` and `portfolio_check.rs` both load `src/wiring/{authority_model_dir,portfolio}.rs`) | accepted, blocking; fix unit: declare each once in `all.rs`, joined files `use crate::...` |
| 2 | `cargo fmt --all -- --check` fails on 40 changed test files (`use crate::common as common;`, double blank lines, import order) | accepted, blocking; fix unit runs `cargo fmt` on the touched `tests/` |
| 3 | Step 7 clippy cannot have passed as reported | accepted; the lead re-runs clippy, fmt and per-crate `-- --list` counts after the fix, not the worker's claim |
| 4 | `head_role_binding.rs` joined the aggregate gated on `supervise` though it had no `required-features` | rejected: `supervise` is a default feature and the file uses supervise-only helpers, so nothing it ran before stops running |
| 5 | Guard test assertion at `rust-test-targets.test.mjs:80` is an OR that always matches | accepted; fix unit asserts the exact fix line and the `autotests = false` detection |
| 6 | Guard skips any file named `all.rs` even when undeclared | accepted; fix unit skips only an `all.rs` that is itself a declared target |
| 7 | Done plan `stop-self-congestion` phase files name `--test sync_review` etc., now joined | rejected: that plan is `done` and no workflow, doc comment or active plan runs them |

Phase 7 runs on top of `d7674813b3` and may repeat 1 and 2; one fix unit after phase 7 covers both phases' crates.

## Phase 6+7 review (`d218f347f9`, 2026-12-15 00:33)

Prior 1, 2, 5, 6 fixed (reviewer read the files; the lead re-ran: clippy `-D warnings` exit 0, `cargo fmt --check` 0,
guard test 1 pass, 145 targets, `-- --list` counts mailbox-core 168, supervision 450, execution-engine 434 = worker's).

| # | Finding | Disposition |
|---|---|---|
| 8 | `release-assets-check.yml:92` (Windows) runs `cargo test -p fgos-identity --test attempt_writer_id --test golden --test machine`; all three joined `all` | accepted, blocking; fix unit keeps the three as their own targets (externally named rule) |
| 9 | process `common::helper_argv` (Windows) re-execs `--exact helper_role`; callers `containment_windows.rs`, `containment_conformance.rs` joined, so the child runs zero tests | accepted, blocking; fix unit keeps both separate |
| 10 | `apps/fgos/tests/sleeping_lead_worktree.rs` joined; its checkout fixture calls `set_var("HOME", ...)` process-wide | accepted, blocking; fix unit keeps it separate and declares the fixture there only |
| 11 | engine `confinement_request.rs` pins aggregate umask 002 | rejected: no joined test depends on umask (modes set explicitly), Cargo.toml documents it |
| 12 | draft plans name joined targets (`sleeping_lead_worktree`, `sources`, `discussion_source`, `definitions`, `core_loops`) | deferred: drafts are not `ready`/`running`; named in the closing report |
| 13 | guard: `autotests = false # comment`, attribute between `#[path]` and `mod`, declared-and-joined file | deferred: no instance today, the second fails safe; ideas list |

## Fix of 8, 9, 10 (`dcfeb796cd`, lead re-run 2026-12-15 01:00)

Read the diff: identity `attempt_writer_id`, `golden`, `machine` are their own targets again (aggregate removed);
process `containment_conformance` and `containment_windows` are their own targets and load `common` themselves; the
joined process files that re-exec use module-prefixed `--exact` names; fgos `sleeping_lead_worktree` is its own target
and loads the checkout fixture itself. Lead re-ran: `cargo fmt --all -- --check` 0; `cargo clippy --offline --locked
--workspace --all-targets -- -D warnings` 0; guard test 1 pass; workspace test targets 150 (criterion 8's 120 is
phase 8's gate); `--test attempt_writer_id --test golden --test machine` builds; `-- --list` identity 133, process 143,
fgos 1138; `cargo test -p fgos-process` and `-p fgos-identity` green; `sleeping_lead_worktree` 2 pass; `#[test]` count
across every crate `tests/` tree 4261 at base `a509fc7c0a` and at tip. A plain `cargo` build of the `fgos` binary needs
`ORT_LIB_LOCATION` (`scripts/ort-static.mjs` archive dir); without it the link fails on `OrtGetApiBase`.

Land `c-48135-1797271134353` failed at sync, `fast-forward main: git-output-limit`, before the merge; phases 6 and 7
parked on the supervisor (events `28ce49e21523a3ca`, `0929fdbde5a30a35`).

## Integration branch review (`b9a49a614a`, 2026-12-15 13:08)

Independent reviewer; the lead confirmed 14 and 16 in source. Lead re-ran: fmt 0, clippy 0, guard test green, 132 targets.

| # | Finding | Disposition |
|---|---|---|
| 14 | run-supervisor `all` and `steps_portable`, event-store `all` load unix-only helper modules without a cfg gate, so they cannot compile on Windows (`ci.yml:462`, `process-containment.yml:72`; jobs are continue-on-error, so nothing turns red) | accepted, blocking; fix unit |
| 15 | 132 test targets against criterion 8's 120 | accepted; does not block this land, blocks `done`; follow-up join unit (holder-lock re-exec files, human-gate, process `containment_conformance`, targets held only by our own spec text), else an owner question |
| 16 | engine `assignment_runner`/`confinement_driver` hold two separate `SCRIPT_EXEC` locks in one process; mailbox `nudge` `SPAWN` is private while joined files fork: "text file busy" race | accepted, blocking; fix unit |
| 17 | git shim scripts written in-process beside forking modules (`sequence`, `publication_children`, `head_in_listing`, `ssh_transport`) | accepted with 16: same cause; next unit, through `install_script` |
| 18 | stale comments (`write_concurrency.rs:30`, `questions_head.rs:45`, `questions_hook.rs:366`) | accepted; fix unit |
| 19 | agent-context-engine joined though in a running plan's footprint | rejected: none of that plan's commands break, and the guard names an undeclared new file |

Lead-session test caveat: `cargo test -p fgos --test all` inside a head session is not valid evidence. 13 of 273 failed
there from the session, not the branch: 8 on the read-only filesystem, 5 because the child `fgos` inherited
`FGOS_HEAD_REQUEST_SOCKET` and reached the live host. One of those filed the real question q-xljvqpuuxq (cancelled).
Run such tests with the `FGOS_HEAD_*` variables unset.

## Fix of 14, 16, 17, 18 (`ca923530ac`, lead re-check 2026-12-15 14:05)

Read the whole diff: `wait_for`, `wait_until` and `owner_tag` moved to one OS-neutral `tests/shared/mod.rs`; `support` is
`#[cfg(unix)]` in the run-supervisor aggregate and every file using it carries a unix or linux gate; event-store's
`reader_support` and `sync_support` are linux-gated; every executed test script goes through `install_script`; private
locks gone; comments match. Lead re-ran: `cargo fmt --check` 0, clippy `-D warnings` 0, guard test 1 pass, 132 targets.

Not proven by the lead: the run of run-supervisor, event-store, mailbox and config tests showed no failed test but broke
off part way (exit 101), because compiled `.rlib` files vanished from the lead's cargo target (disk 96% full). The unit
reports those crates green.

Six `fgos-execution-engine` tests fail in the head session (five `assignment_runner`, one `planning::run_admission...`).
The same six fail in the same session on main's separate targets, so the join is not the cause. Whether they also fail
outside the sandbox is not known yet; the land gate runs there.

## Second join review (`86b7facb95`, 2026-12-15 15:00)

Joins human-gate, work-item, checkout, agent-start-context, agent-protocol, documentation, holder-lock and
process `containment_conformance`: 132 -> 116 targets, `#[test]` count equal per crate. Independent reviewer; the lead
confirmed 20, 21, 23 and 26 in source. The lead re-ran fmt, workspace clippy and the guard test: 0. The lead's first test
run proved nothing (the link needs `ORT_LIB_LOCATION`; log path unset) and is being repeated.

| # | Finding | Disposition |
|---|---|---|
| 20 | `stress.rs` forks beside the serialised holder-lock tests without taking `common::serial()`, which breaks the rule written there; intermittent red, read not reproduced | accepted, blocking; fix unit |
| 21 | `borrow_io.rs` adopted-child test spawns without `serial()` | accepted; fix unit |
| 22 | six crates missing from plan.md's footprint | rejected: widened under criterion 8 (tickets `c-162100-1797314987205`, `c-3854-1797320420458`), rendered at the next land |
| 23 | checkout `all.rs` header says no process-global state, but `Fixture` sets environment once under its lock | accepted; fix unit |
| 24 | draft plan `261030-1029-harden-gate-door-two-levels` names joined human-gate targets | deferred: draft; named in the closing report |
| 25 | garbled `child_entry` sentence in holder-lock `common/mod.rs` | accepted; fix unit |
| 26 | guard test does not see nested `tests/*/main.rs`, which discovery used to build | accepted; fix unit |

After that, the test run passed: eight crates once, holder-lock and process four more times, 0 failed (20 stays a fix: a green run does not rule the race out).

## Fix of 20, 21, 23, 25, 26 (`cff0de56d4`, lead re-check 2026-12-15 15:15)

Read the whole diff: both tests take `serial()`, headers are true, the guard also reports an unnamed `tests/<dir>/main.rs`.
Lead re-ran: fmt 0, workspace clippy 0, guard test pass, holder-lock and checkout three times with every unit and
integration test green. The first of the three exited 101 on doctests only: compiled `.rlib` files vanished from the
lead's cargo target during the run (seen before on 2026-12-15 14:05); the other two, doctests included, exited 0.

## Host-dependency fix review (`1e20d4862c`, 2026-12-15 16:55, owner answer A to q-nrplt3as56)

The reviewer traced native starts: on Linux the addon never starts the host, so no real dependency is lost.

| # | Finding | Disposition |
|---|---|---|
| B1 | the `exec` wrapper breaks `promisify(exec)`, so `hot-lock-guard.test.mjs` should fail under recording | accepted, blocking; fix unit |
| M1, M2 | `shell: true` strings not scanned; every argument scanned, so text counts as a start | accepted; fix unit |
| M3 | starts through a shell variable, PATH, a generated script or a SIGKILLed child stay unseen | accepted as a limit; stated in the recorder header |
| M4, M5, M6 | spec sentence inaccurate; larger than approved; new branches untested | accepted; fix unit |
| M7 | a probed binary in a build directory under `.fgos/runtime/` no longer counts | rejected: it is the stated rule, and a start still counts |
| - | on Windows the lock borrow does start the host natively | deferred: named in the closing report |

### Fix (`37bb887735`), lead re-check 2026-12-15 17:00

Read the whole diff. B1, M1, M2, M4, M5 and M6 are resolved: scripts/lib is smaller than in the reviewed commit
and `exec` stays unwrapped and reaches the wrapped `execFile`. Lead probe: `promisify(exec)` of a command naming a host
path records `rust:bin:fgos` and the recorder test asserts its `{ stdout, stderr }` result.
New, deferred: `promisify(execFile)` now resolves correctly but its start is not recorded, because the copied
`promisify.custom` calls the original. No file under `src`, `bin` or `scripts` uses it today (grep). Named in the closing report.
