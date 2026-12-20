# Phase 1 report: Config runs on Windows

Result: Config reads, writes, checks, migrates and relocates on `windows-latest`. `cargo test -p fgos-config --features
host-provider` has 0 failures there (120 + 2 cases), and the Node files under `test/config/**` pass there with the host and
addon built from the branch (16 of 17 cases of the four files; the 17th is `test/helpers/config-fixture.test.mjs`, red for
a cause that file's owner, phase 4, must fix: hand-over 1).

## What was wrong, per cause

| cause | what | fix |
|---|---|---|
| 1. No no-follow door on Windows | Durable File's `beneath` module (`open_beneath`, `open_dir_beneath`, `ensure_dir_beneath`, `Dir`, `Dir::replace`) was `cfg(unix)`, so `files::read_beneath` answered `config-platform-unsupported` for every file. This is the root of the 34 Node cases and 37 Rust tests of the measurement's "Config refuses" group. | `packages/durable-file/rust/src/beneath_windows.rs`: same names, same refusals. Each component is opened as the link itself (`FILE_FLAG_OPEN_REPARSE_POINT`); a reparse point (symlink, junction) is `Symlink`, a file where a directory is wanted is `NotRegular`. Directory handles stay open without `FILE_SHARE_DELETE` while a `Dir` lives, so no directory walked to reach the target can be renamed or replaced by a link (proved by a test). Identity is volume serial + file index (`GetFileInformationByHandle`). `Dir::replace` is exclusive temp file, `sync_all`, rename over, directory sync. The shared refusal/identity/read types moved to `beneath_types.rs`. |
| 2. Write door and friends gated | `write`, `doctor`, `migrate`, `repair`, `relocate`, `locks::hold`, the machine-file functions, `grammar::is_grammar_line` and the provider's write verbs and `check` (`unix_verbs`) were `cfg(unix)` or `cfg(not(unix))` stubs answering `config-platform-unsupported`. | Gates removed; they run on the door of cause 1. `provider/unix_verbs.rs` is renamed `write_verbs.rs`. The failure id `config-platform-unsupported` has no producer left and is deleted from `failure-codes.v1.json` and the failure matrix. |
| 3. Addon `check` and `fix` | `packages/execution/node-addon/src/config.rs` answered `config-platform-unsupported` on Windows. | The gate is removed (3 failing Node cases of `config-door` / `committed-config-render`). |
| 4. Executor detection off on Windows | `PathDetectors::first_found` returned nothing on Windows ("no execute bit"). | It calls the same `resolve_program_in` with the default executable extensions (`PATHEXT`), the nearest Windows equivalent. |
| 5. Platform separator in answers | A refusal and a migration report named `.fgos\config.json` where the contract and Git say `.fgos/config.json`; `project_file_tracked` built `sub\.fgos/config.yaml`, so a project in a subdirectory was never seen as tracked. | One helper `files::slash`, used by the refusal names, the migration report and the Git pathspec. Identity on Unix. |
| 6. Test portability | `#![cfg(unix)]` on 18 test files; symlinks and chmod through `std::os::unix`; a `sh -c` script given a backslash path; fixture trees keyed by `\` paths. | `common::symlink`, `common::set_mode`, `common::assert_mode`; forward-slash path for the shell; keys through `slash`. All 18 files run on Windows. |

What each `cfg(unix)` gate protected and the Windows primitive: no-follow open beneath a root (reparse-point check per
component, handle held without delete sharing); owner-only modes (Windows has none: the door reports the private mode
0600/0700 and sets none, protection is the ACL the profile directory inherits, named gap below); advisory locks
(`fgos-holder-lock` already locks in-process and across processes on Windows: the write concurrency cases pass there);
atomic replace (`std::fs::rename` over an existing file, then flush of the file and the directory; the directory flush
works on NTFS, proved by the `Dir::replace` test).

Modes on Windows are not dropped silently: the fixture cases whose *answer* is about permission bits carry
`"needs": "mode-bits"` (5 cases: three in `doctor.v1.json`, two in `machine-files.v1.json`) and `common::cases` leaves them
out on a platform with none and prints `not applicable without mode bits: <id>`. The other mode assertions go through
`common::assert_mode`, a no-op there. The Node door test guards its one mode assertion with `process.platform`.

## Proof

Scratch runs of `.github/workflows/scratch-win.yml` (deleted from origin):

| run | scope | result |
|---|---|---|
| 50618895547 | `fgos-config`, `fgos-durable-file` + `cargo check -p fgos-event-store` (first early commits) | config green; durable-file 15/16 (the 16th is a pre-existing test of phase 8, below); event-store check green |
| 50619465203 | the same, after fixing a test of mine | durable-file `beneath_windows` 7/7 green; the same pre-existing red; config green |
| 50619537935 | all config gates removed, `cargo test -p fgos-config --features host-provider` + 4 Node files | Rust 114 + 1 passed, 7 red (separator names, tree keys, mode cases, `sh` path); Node 13/17 (addon gated, mode bits) |
| 50621236336 | the fixes for those | `fgos-config` 120 + 1 + 1 passed, 0 failed |
| 50622168370 | release host + addon from the branch, `test/config/*` + `config-fixture` | 15/17; the 2 reds are mode-bit assertions |
| 50624280283 | the same after guarding the door test's mode assertion | 16/17; the one red is `config-fixture` (hand-over 1) |

Linux (this machine, branch tip): `cargo test -p fgos-config -p fgos-durable-file --features fgos-config/host-provider`
green (122 + 3 + 12 + ...), the four Node files green, `cargo clippy --all-targets` for the touched crates clean on the
Linux and the `x86_64-pc-windows-msvc` targets, `cargo fmt --check` clean, `test/scripts/rust-test-targets.test.mjs` green,
`node scripts/git-one-door-scan.mjs` 0 undeclared sites.

## Commits on main

Early, self-contained commit set for phase 2 (pushed first, `fdc7b52288`):
`7f08e30288` (Durable File Windows door), `b3fff5d61d` (Config reads on Windows; the secrets seam runs there and its tests
run on every platform), `fdc7b52288` (the Windows door's tests). The rest is in the final push (hashes in the closing
message).

## Not done: named gaps

- Explicit ACL on the private config files (`~/.fgos/config.yaml`, `private/accounts.yaml`, `private/gateway-token`): row
  `p-jvflme4ote`. The door reports the private mode and sets none; protection is the inherited ACL. Spec G4 says so.
- Secrets file source on Windows: row `p-7nhnpq7b2x`. `fgos-secrets::FileSource` is `cfg(unix)` (owner and mode through
  libc), so on Windows the redaction set that `secrets_seam` builds (which the Event Store appends mask with) comes from the
  environment alone; a secret held only in a secrets file is not masked there. The two seam cases that need a file source
  are `cfg(unix)`; one env-only case runs everywhere.
- Mode-bit fixture cases (5) are not run on Windows by design, named in the output; there is nothing to assert there.

## Hand-overs to other phases (production or test files outside this phase's footprint)

1. Phase 4, `test/helpers/config-fixture.test.mjs` line 98: `statGatewayToken(...).mode & 0o777` is `0o666` on Windows
   (438 !== 384). Guard with `if (process.platform !== 'win32')` like `test/config/config-door.test.mjs` now does. This is
   the only red of the Node files I was asked to prove.
2. Phase 7, `apps/fgos/src/wiring/doctor/config.rs`: the `cfg(unix)` gates around `door::*` and the `UNSUPPORTED` const
   (`config-platform-unsupported (write)`) make every config doctor row fail on Windows; also `doctor/execution.rs:637`,
   `doctor/supervision.rs:94`, `init.rs:377`, `head_session/mod.rs:184`, `doctor/terminal.rs:259` (each returns the same
   refusal text on `cfg(not(unix))`), and the `#[ignore = "Config is not supported on Windows yet"]` tests in
   `wiring/gate_level.rs` (2), `wiring/supervision.rs` (2), `doctor/run_supervisor.rs` (2) and `doctor/git.rs:1071`
   (asserts the refusal text). `apps/fgos/src/wiring/resource_check.rs:160` has its own `cfg(not(unix))`
   `read_beneath` refusal (`input-unsupported-platform`), which can use `fgos_durable_file::open_beneath` now.
3. Phase 8, `domains/coding/rust/src/authority/verb.rs:889,1063,1148`: three `#[ignore = "Config is not supported on
   Windows yet"]` tests. `packages/durable-file/rust/tests/install.rs::a_sweep_never_fails_when_a_writer_renames_its_temporary_into_place_under_it`
   fails on Windows (2937 of 3000 renames seen, in runs 50618895547 and 50619465203): pre-existing, not touched by this
   phase, the one red of that crate.
4. Phase 6, `test/cli/run-verb.test.mjs` lines 107-126: the Windows branch asserts the host stops a writing run with
   `config-platform-unsupported`; Config now reads there, so the run goes on to the next refusal (the confinement
   backend, `posture-unavailable`). Re-measure and rewrite that branch.
5. Phase 3 / lead, `docs/platform/git/spec.md` line 331 names "the Config crate cannot read a project config there
   (`config-platform-unsupported`)" as one of two Windows refusals; it is now only the confinement one.
6. Phase 5 / 9, doctor registry: `packages/distribution/contracts/doctor-registry.v1.json` has **no row that names**
   `config-platform-unsupported` (nothing to delete there). The rows affected are the `config` group of
   `groups.config` (the 13 `config-*` rows: `config-parse` ... `config-machine-files`), which the Windows doctor rendered
   as failed through hand-over 2; once that is removed the registry needs no edit. `.github/workflows/ci.yml:481`
   (phase 9) lists `config-platform-unsupported` in a comment of the refusals the leg tolerates. `changelog.d/` (phase 9)
   should name: "Config reads and writes on Windows".

## Footprint exceptions (small, for the lead to confirm)

- `packages/durable-file/**` (phase 8's footprint): phase 8 depends on this phase, so no parallel edit exists. The Windows
  door could only live there (the Config crate forbids unsafe code and "the no-follow open lives in Durable File"); the
  Unix module changed only by moving the shared types to `beneath_types.rs`.
- `packages/execution/node-addon/src/config.rs` (phase 3's directory): the removal of one `cfg(not(unix))` refusal; no
  other file of the addon was touched.
- `docs/platform/config/spec.md`: header, section 15 (modes), exit codes, gate G4 and one decision-history line.

## Owner questions

None.
