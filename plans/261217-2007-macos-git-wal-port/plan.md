---
contract: plan-v1
title: "The Git WAL opens, records and recovers on macOS"
status: running
priority: P2
blockedBy: []
footprint:
  - plans/261217-2007-macos-git-wal-port/**
  - packages/git/rust/src/wal.rs
  - .github/workflows/git-wal-macos.yml
  - .github/workflows/ci.yml
  - docs/platform/git/spec.md
  - docs/platform/packaging-distribution/spec.md
  - changelog.d/261217-2007-macos-git-wal.md
  - packages/git/contracts/mutation-census.v1.json
lead: head:lead-forgent-261217-2007-macos-87d66
host: fg-server2-jdp2bv
base: 2a7676904b3ffd178f0870c687cc0ac1222b937b
source:
  - p-l3hszu75mw
created: 2026-12-17
---

# The Git WAL opens, records and recovers on macOS

## Outcome

On macOS the Git journal (`packages/git/rust/src/wal.rs`) opens its directories, checks who may write to them, installs
records durably and recovers them, with the same refusals as on Linux. No Git door answers `git-wal-unsupported` there
any more. A macOS runner proves it on every change to the journal. Linux and Windows behave as before.

**What this does not deliver.** In a project set up by an installed macOS release, the writing Git verbs still refuse,
with `git-fence-missing`. They check the activation fence before the journal, and macOS cannot place that fence yet.
Rows p-ciwn2xwl4i (the fence) and p-w2y7uf2lso (admitting the journal at activation) finish that path.
Test fixtures write the fence themselves, which is why the macOS test failures stop at the journal.

## Facts this plan rests on

| Fact | Evidence |
|---|---|
| The journal refuses at one place: `Directory::open_trusted`. `Directory::path` returns an empty path there. | `wal.rs`, `struct Directory`; `Directory` is private to the file, so no caller changes |
| `File::sync_all` is `fcntl(F_FULLFSYNC)` on Apple systems, with no fallback to plain `fsync`. This closes the row's open point. | Rust 1.99.0 (the version pinned in `rust-toolchain.toml`), `library/std/src/sys/fs/unix.rs`, `File::fsync` |
| Every journal sync goes through `File::sync_all`: `install_ordered`, `sync_directory` and `sync_directories`. | `packages/durable-file/rust/src/lib.rs` |
| The lock driver the journal uses for liveness already has a macOS branch. | `packages/holder-lock/rust/src/driver/flock.rs` |
| The shape in phase 1 compiles for `aarch64-apple-darwin` with all test files of the crate. It has not run on a Mac. | `cargo check --locked -p fgos-git --all-targets` on a throwaway copy of `base`, 2026-12-17 |
| The macOS CI leg leaves out the whole `fgos-git` crate, so nothing proves the journal there today. | `.github/workflows/ci.yml`, job `cross-os-macos` |

Prior art: the Windows port solved the same problem (no path relative to an open directory) by keeping the opened path
beside the handle and checking each child against its parent handle. This plan reuses that shape. No earlier macOS
journal existed (`git log -- packages/git/rust/src/wal.rs`).

## Choices

| Choice | Chosen | Rejected, and why |
|---|---|---|
| How a directory names its children | the opened path kept beside the handle, plus a check after each child opens | Asking the kernel for the path each time (`F_GETPATH`): it can fail where `path()` cannot, and the path is looked up again anyway. Descriptor-relative calls at about 60 sites: 400 to 600 lines, advised against in the row. |
| How a child is checked | `fstatat` by name on the parent descriptor, compared with the opened child by device and inode | Comparing path text: weaker, and it depends on how macOS spells paths. |
| Where macOS proof runs | a small workflow of its own, started by a push that touches the journal | Adding paths to `holder-lock-cross-platform.yml`: each Git change would start its full Windows and macOS matrix. Only `ci.yml`: its leg runs after the Linux suite, too late to prove a branch before land. |

## Acceptance criteria

1. [core] The journal's unit tests run and pass on `macos-latest`, with none ignored or filtered out for macOS: step
   `WAL unit tests` of `.github/workflows/git-wal-macos.yml` (`cargo test --locked -p fgos-git --lib wal::tests`).
2. [core] No Git door answers `git-wal-unsupported` on macOS: step `No Git door refuses the WAL` of the same workflow runs
   every `fgos-git` test and fails if that text appears in the output.
3. [core] The durability order holds on macOS: the tests
   `durable_directories_are_synced_once_per_process_and_records_keep_their_syncs` and
   `begin_replay_syncs_both_directories_after_creator_stopped_before_parent_fsync` pass in the run of criterion 1, and
   `docs/platform/git/spec.md` names `F_FULLFSYNC` as the primitive, with its source.
4. [core] On macOS a child opened through a directory that was moved and replaced is refused, and the refusal is not
   `NotFound` (which readers take as "no journal yet"): the new test named in phase 1, in the run of criterion 1.
5. [core] Linux and Windows are unchanged: `cargo test -p fgos-git` passes on Linux,
   `cargo check --locked -p fgos-git --all-targets --target x86_64-pc-windows-msvc` passes, and the diff of `wal.rs`
   changes no code compiled on those systems.
6. [debt-ok] The macOS leg of `ci.yml` no longer leaves out `fgos-git`. If tests still fail there for a cause other than
   the journal, the crate stays out, and the comment beside the list names each cause and its row.

## Non-goals

- The activation fence and the exchange on macOS (p-ciwn2xwl4i), and admitting `git-wal-v1` there (p-w2y7uf2lso).
- The Event Store on macOS (p-udfc3pk6f2, p-zsy3fmbcpd) and the portability of the Node suite (p-6xr2muqc7f).
- A power-loss test on a real Mac. The proof here is the order of the steps and the primitive each one uses.
- The plain `fsync` in `packages/durable-file/rust/src/beneath.rs` (p-nt7f6gfred): the journal does not use that door.
- Reading macOS access lists (ACLs). See Risks.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| macOS branch of the journal directory (opened path, owner and mode check, child check) | git | grows `Directory` in `packages/git/rust/src/wal.rs`; no new file or public name |
| workflow that runs the journal tests on macOS | git | proof of the component's own behaviour; ships nothing |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Port the journal and add its macOS proof](phase-01-port-and-macos-proof.md) | - | packages/git/rust/src/wal.rs, .github/workflows/git-wal-macos.yml, docs/platform/git/spec.md, changelog.d/261217-2007-macos-git-wal.md, packages/git/contracts/mutation-census.v1.json | 1 | done |
| 2 | [Read the macOS run, settle what is left, close](phase-02-macos-run-and-close.md) | 1 | packages/git/rust/src/wal.rs, .github/workflows/git-wal-macos.yml, .github/workflows/ci.yml, docs/platform/git/spec.md, docs/platform/packaging-distribution/spec.md, packages/git/contracts/mutation-census.v1.json, plans/261217-2007-macos-git-wal-port/reports | 2 | running |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch | fgos land macos-git-wal-port/plan | lead |
| land the closing report | fgos land --paths "plans/261217-2007-macos-git-wal-port/**" --message "<message>" | lead |

Both verbs are `allow` for the lead in `packages/session-host/contracts/head-permissions.v1.json`. The macOS run starts
by itself when the plan branch is pushed, so no host step dispatches it.

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

Two phases on one plan branch and one land: the first needs only Linux, and the second needs the result of a macOS run,
which the first makes possible. Nothing outside the branch changes before the land, so one revert undoes it.

## Owner questions

None. The owner decided on 2026-12-17 that Windows releases first and macOS follows. This plan publishes no macOS
asset, so it does not touch that order.

## Risks and rollback

- **No Mac here.** Behaviour on macOS is known only from the runner, so phase 2 may need several pushes.
- **Access lists.** macOS can grant write access through an ACL that the mode bits do not show, so the owner and mode
  check misses it. Only the owner of the repository can add such a grant. The spec states this limit.
- **A gap stays between a path and its use.** As on Windows, a record path is looked up again when it is used. The
  child check covers directories when they open, not each record. The spec states this too.
- **Slower writes.** `F_FULLFSYNC` flushes the drive cache, so each record costs more than on Linux. That is the price
  of the guarantee; do not weaken it to make a test faster.
- **`ci.yml` also changes on the unlanded branch `feat/macos-release-target`**, in the same crate list. Whichever lands
  second merges that list by hand.
- Rollback: revert the land commit. The record format does not change, so existing journals stay readable.
