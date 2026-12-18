---
contract: plan-v1
title: "The Event Store has a native file identity on macOS, and its tests run there"
status: running
priority: P2
blockedBy: []
footprint:
  - plans/261217-2009-macos-event-store-native-file-identity/**
  - packages/event-store/rust/**
  - Cargo.lock
  - .github/workflows/event-store-macos.yml
  - .github/workflows/ci.yml
  - docs/platform/event-store/spec.md
  - docs/platform/packaging-distribution/spec.md
lead: head:lead-forgent-261217-2009-macos-bbab5
host: fg-server2-jdp2bv
base: 2a7676904b3ffd178f0870c687cc0ac1222b937b
source:
  - p-udfc3pk6f2
created: 2026-12-17
---

# The Event Store has a native file identity on macOS, and its tests run there

## Outcome

On macOS the `fgos-event-store` crate can tell whether a clone is the one that created its store. A moved clone keeps
its store, a copy is refused, and a volume that is mounted again under another device number is still recognised. The
crate's tests that need no Git write run on a macOS runner.

**What this does not deliver.** fgOS on macOS still refuses to record events. A separate switch,
`lifecycle::platform_supported()`, keeps the store Linux only (owner decision 34, 2026-10-25), and row p-zsy3fmbcpd
owns turning it on. That row keeps the refusal until a power-loss proof has run on a real Mac. So most of the macOS
`npm test` failures that the source row lists stay red after this plan. The next section shows why.

## Facts this plan rests on

| Fact | Evidence |
|---|---|
| Only one failing Node test in the cited run stops at the missing identity: the topic register case of `fgos-coding-knowledge grows an existing unit ...`. The ten direct store failures (status, sync, JSONL export, ownOrigin, write admission, raw append) stop earlier, at `platform_supported()`. An init test and two release harness tests also name the code. | CI run 49996400556, job 154126638459, read 2026-12-17 |
| Some production writers never ask `platform_supported()`: they reach `append::append` and are stopped only by the missing identity. Adding the identity alone would let them write on macOS while `maintain` still refuses to seal, so events would pile up unsealed. | `packages/event-store/rust/src/clone.rs` `append_after`; `lifecycle.rs` `maintain`; the topic register failure above |
| Every production append goes through `append::append`. The harnesses mostly use `append_masked`, `append_masked_with_fs` and `append_in_env`. | `packages/event-store/rust/src/append.rs`; search of `packages`, `apps`, `domains` |
| `File::sync_all` is `F_FULLFSYNC` on Apple systems. | Read from the Rust 1.99.0 source by plan 261217-2007-macos-git-wal-port |
| The append lock works on macOS (`flock`, level `kernel`, measured). | `docs/platform/holder-lock/spec.md` section 4 |
| Apple exposes a volume UUID stored on the volume (`ATTR_VOL_UUID`). No Apple text was found that promises `st_dev` survives a remount or a reboot. | web search 2026-12-17; criterion 2 measures the remount case |
| `libc` 0.2.189, already pinned by the workspace, has `getattrlist`, `attrlist` and `ATTR_VOL_UUID` for Apple. | the crate source, `src/unix/bsd/apple/mod.rs` |

Prior art: the store has been Linux only since it was written. `identity.rs` never had a macOS branch; the gates on its
tests came from the platform review of 2026-10-25 (`plans/reports/report-261025-0917-harden-t3b-admission-platform.md`).
Impact analysis: the provider answers `in-process` for this repository; phase 1 runs it on `dev_ino` and `append`.

## Choices

| Choice | Chosen | Rejected, and why |
|---|---|---|
| What names the volume on macOS | the volume UUID, then the inode: `<uuid>:<inode>` | `st_dev` as on Linux, which the row suggests: if the number changes at a reboot or remount, the store refuses its own clone as a copy, for good. |
| Where macOS writes stay refused | at the start of `append::append`, from `platform_supported()` | Nothing: half the writers would open (second fact). In `resolve`: reads that work today on macOS and Windows would start to fail. |
| Whether to open the store on macOS here | no | Sealing needs the Git journal (plan 261217-2007-macos-git-wal-port), and p-zsy3fmbcpd sets a power-loss proof as the condition. |
| Where macOS proof runs | a small workflow started by a push that touches the crate | Only `ci.yml`: a branch push does not start it. The WAL plan made the same choice. |

## Acceptance criteria

1. [core] On macOS a store opens again in its own clone and in a moved clone, and is refused in a copy: the tests
   `identity_is_stable_and_copies_moves_and_machine_changes_refuse` and
   `a_clone_moved_to_another_path_keeps_its_store_id` pass in the `Event Store tests` step of
   `.github/workflows/event-store-macos.yml`.
2. [core] On macOS a store opens after its volume was detached and attached again under another device number: the new
   test named in phase 1, in the same run. The test asserts that the device number did change.
3. [core] Where the store is not supported, `append::append` refuses with `event-store-unsupported-platform` and leaves
   no `store.json`: the new test named in phase 1, in the same run.
4. [core] The crate's tests pass on `macos-latest` with no exclusion except those that need a Git write or the
   supported-platform switch. Each file or test still gated says which of the two it needs.
5. [core] Linux is unchanged: `cargo test -p fgos-event-store` passes, and the identity string there is still
   `<device>:<inode>`.
6. [core] `docs/platform/event-store/spec.md` states the macOS identity and that writes stay refused there.
7. [debt-ok] The macOS leg of `ci.yml` no longer leaves out `fgos-event-store`.
8. [debt-ok] The tests that seal, sync or publish also run on macOS. They need the Git journal port; what is left goes to
   p-zsy3fmbcpd, which already asks for the whole crate on macOS.

## Non-goals

- Turning the store on for macOS, and the power-loss proof (p-zsy3fmbcpd).
- The Git journal (p-l3hszu75mw), lock holder listing (p-ciwn2xwl4i) and the portability of the Node suite (p-6xr2muqc7f).
- A file identity on Windows. Writes there are refused as today, with the same code.
- The second platform switch in `packages/questions/rust/src/usecase.rs`: whoever turns the store on must change it too.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| macOS branch of the store's file identity | event-store | grows `dev_ino` in `packages/event-store/rust/src/identity.rs`; no new file or public name |
| refusal of production appends on an unsupported platform | event-store | reuses `lifecycle::platform_supported`; adds no second switch |
| workflow that runs the store tests on macOS | event-store | proof of the component's own behaviour; ships nothing |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Add the macOS identity, keep writes refused, add the macOS run](phase-01-identity-and-macos-run.md) | - | packages/event-store/rust/**, Cargo.lock, .github/workflows/event-store-macos.yml, docs/platform/event-store/spec.md | 1 | done |
| 2 | [Read the macOS run, settle the gates, close](phase-02-macos-run-and-close.md) | 1 | packages/event-store/rust/**, .github/workflows/event-store-macos.yml, .github/workflows/ci.yml, docs/platform/event-store/spec.md, docs/platform/packaging-distribution/spec.md, plans/261217-2009-macos-event-store-native-file-identity/reports | 2 | running |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch | fgos land macos-event-store-native-file-identity/plan | lead |
| land the closing report | fgos land --paths "plans/261217-2009-macos-event-store-native-file-identity/**" --message "<message>" | lead |

The macOS run starts by itself when the plan branch is pushed, so no host step dispatches it.

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

Two phases on one plan branch and one land: the first needs only Linux, the second needs the result of a macOS run,
which the first makes possible. Nothing outside the branch changes before the land, so one revert undoes it.

## Owner questions

None. Keeping macOS writes refused follows owner decision 34 and p-zsy3fmbcpd, so no new decision is needed.

## Risks and rollback

- **No Mac here.** The macOS code is only compiled locally; phase 2 may need several pushes.
- **A volume copied block by block** keeps its UUID and inodes, so a clone on it is taken for the original. On Linux the
  device number would differ. The spec states this limit.
- **A volume with no UUID** is refused by name, not given a weaker identity.
- **Shared lines with other work.** The crate list in `ci.yml` and its copy in the packaging spec are also changed by plan
  261217-2007-macos-git-wal-port and by the unlanded branch `feat/macos-release-target`. Whichever lands later merges
  the list by hand and keeps every removal.
- Rollback: revert the land commit. No macOS store exists in production, so no stored identity has to be migrated.
