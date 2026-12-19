---
contract: plan-v1
title: "macOS lists lock holders, admits borrowed locks and exchanges paths atomically"
status: running
priority: P2
blockedBy: []
footprint:
  - plans/261219-0124-macos-holder-lock-driver/**
  - packages/process/rust/src/platform/macos.rs
  - packages/process/rust/tests/holders_multiprocess.rs
  - packages/holder-lock/rust/src/**
  - packages/holder-lock/rust/tests/**
  - packages/durable-file/rust/src/lib.rs
  - packages/git/rust/src/native_lock.rs
  - packages/git/contracts/mutation-census.v1.json
  - .github/workflows/holder-lock-cross-platform.yml
  - .github/workflows/ci.yml
  - docs/platform/holder-lock/spec.md
  - docs/platform/process/spec.md
  - docs/platform/git/spec.md
  - docs/platform/packaging-distribution/spec.md
  - changelog.d/261219-0124-macos-holder-lock.md
  - packages/git/rust/tests/publication.rs
  - apps/fgos/src/wiring/doctor/holder_lock.rs
source:
  - p-ciwn2xwl4i
created: 2026-12-19
lead: head:lead-forgent-261219-0124-macos-55fe6
host: fg-server2-jdp2bv
base: e625b444f3a1cb687a2a6e34a47b279e3b16053f
---

# macOS lists lock holders, admits borrowed locks and exchanges paths atomically

## Outcome

On macOS the holder-lock port works as on Linux for everything the Git door and the workflow advance lock ask of it:
the kernel lock is taken (it already is), the holders of a lock file can be listed by pid, a borrowed lock is admitted
once no foreign process holds it, and a lock file is swapped with a directory in one atomic step. Concretely:
`fgos-git` tests no longer stop at `borrow-unsupported` or `publication-borrow-unavailable`, and the two `fgos-workflow`
tests that need to see the advance holder pass. A macOS runner proves it. The macOS leg of `ci.yml` stops leaving out
`fgos-git` and `fgos-holder-lock`.

**What this does not deliver.** Process scanning (`Scan::Unsupported` on macOS), `macos-tree` containment, the Event
Store switch (p-zsy3fmbcpd), the Node test suite on macOS, and Windows holder listing. Containment of a borrowed child
stays best-effort (its process group), as `docs/platform/holder-lock/spec.md` already says.

## Facts this plan rests on

| Fact | Evidence |
|---|---|
| The lock driver itself already exists on macOS: `FlockDriver` takes `flock` locks, reports exclusion and borrow at level `kernel` (measured 2026-10-16) and holders at `unsupported`. The row's "no lock driver" means the three things below. | `packages/holder-lock/rust/src/driver/flock.rs` `guarantee_for`; holder-lock spec section 4 |
| `borrow-unsupported` on macOS comes from one place: `validate_quiescent`, whose last branch is `cfg(not(any(linux, windows)))` and returns `BorrowError::Unsupported`. Git's scoped commit, publication and checkout scope all call it. | `packages/holder-lock/rust/src/port.rs` `validate_quiescent`; `packages/git/rust/src/native_lock.rs` `validate_quiescent` call; the closing report of plan 261217-2007-macos-git-wal-port (41 failing `fgos-git` tests, one cause) |
| On Linux `validate_quiescent` waits until no process other than this one (and the processes the lock was lent to) holds the description, using `fgos_process::facts::lock_holders` over `/proc/*/fdinfo`. macOS has no listing: `Macos::lock_holders` returns `Holders::Unlistable`. The macOS borrow already ends leftovers by killing the child's process group (`end_process_group`). | `driver/flock.rs` `wait_unborrowed`, `end_leftovers`; `packages/process/rust/src/platform/macos.rs` |
| The workflow tests fail for the same missing listing: `live_advance_holder` names the holder from `holders()` and falls back to a try-lock probe, which cannot name a pid and briefly holds the lock. | `packages/workflow/rust/src/lock.rs`; `tests/case_state.rs` |
| Two code paths swap a file with a directory by `renameat2(RENAME_EXCHANGE)`, each with its own copy of the call: the activation tombstone (`place`) and Git's native-lock quarantine (`exchange`). Both are Linux-only; macOS gets `Unsupported` in the tombstone and a plain `rename` (with a gap) in Git. `renamex_np(RENAME_SWAP)` is the macOS equivalent. | `packages/holder-lock/rust/src/tombstone.rs`; `packages/git/rust/src/native_lock.rs` |
| `libc` exposes `proc_listallpids`, `proc_pidinfo`, `proc_pidfdinfo`, `proc_fdinfo`, `vnode_fdinfo`, `renamex_np` and `RENAME_SWAP` for Apple targets. `proc_pidinfo` is already used by the macOS process driver. | `packages/process/rust/src/platform/macos.rs`; `libc` source `src/unix/bsd/apple/mod.rs`; confirmed by `cargo check --target aarch64-apple-darwin` in phase 1 |
| **Not known yet: what the kernel shows for a `flock`.** The design reads the descriptor's open flags from `proc_pidfdinfo(PROC_PIDFDVNODEPATHINFO)` and the vnode's device and inode, expecting the `FHASLOCK` bit while a description holds a flock. The open questions are whether a refused `LOCK_NB` attempt also leaves the bit, whether a `fork`ed copy shows it, and whether `LOCK_UN` clears it. Phase 1 measures all four on a real runner before any rule is built on them. | none yet; phase 1 criterion 1 |

Prior art: the Windows driver (plan 261017-1256) lacks the same listing and answers `unlistable`; the Windows tests that
need it are ignored. This plan does not change that. No macOS listing existed before (`git log -S'Holders::Unlistable'
-- packages/process`).

## Choices

| Choice | Chosen | Rejected, and why |
|---|---|---|
| How holders are listed | `libproc`: every pid, every fd, `PROC_PIDFDVNODEPATHINFO`, match device and inode, read the lock flag | `lsof` or `fuser`: a process spawn that parses text, not a driver. `fcntl(F_GETLK)`: reports one blocking pid for byte-range locks and nothing for `flock`. |
| Where the listing lives | the macOS branch of `ProcessPlatform::lock_holders` and `lock_holders_among` in `fgos-process`, the same door Linux uses | A second helper inside holder-lock: two places would answer "who holds this file". |
| Admission of a borrowed lock | the Linux rule on the new listing: wait until no process outside this one and the lent members holds it, else `ForeignHolder` | Keep refusing on macOS: Git cannot write there. Admit without a check: the borrow would no longer prove the old writer is gone. |
| Atomic exchange | one `exchange_paths` function in `fgos-durable-file` (`renameat2` on Linux, `renamex_np` on macOS), called by the tombstone and by Git; both old copies are deleted | A third copy for macOS; or keeping Git's `rename` fallback, which leaves a gap where an old contender can create the lock. |
| Where macOS proof runs | a macOS job in the existing `holder-lock-cross-platform.yml` (it already runs on pushes to `packages/holder-lock/**`, `packages/process/**` and `apps/**`) | A new workflow file: it would repeat that file's setup and path list. |

## Acceptance criteria

1. [core] The four lock-flag questions in Facts are measured on `macos-latest` and written into
   `docs/platform/holder-lock/spec.md` with the run id: `fgos-process` test `a_flock_holder_is_listed_by_pid_and_a_refused_contender_is_not`
   (`packages/process/rust/tests/holders_multiprocess.rs`) passes there, and the listing rule it proves is the one in the spec.
2. [core] On macOS `fgos_holder_lock::holders` returns the pid of a process holding a lock, and an empty list when
   nothing holds it: the holder-lock tests that call `holders` run on macOS without a platform gate and pass.
3. [core] On macOS `validate_quiescent` admits a handle with no foreign holder and refuses one a foreign process holds
   with `lock-description-foreign-holder`: tests of `packages/holder-lock/rust/tests/borrow_git.rs` and `multiprocess.rs`
   pass on macOS with no `borrow-unsupported` in their output.
4. [core] `an_advance_holder_killed_after_it_took_the_lock_does_not_block_the_next_advance` and
   `reading_the_advance_status_never_makes_an_advance_see_the_lock_held` (`packages/workflow/rust/tests/case_state.rs`)
   pass on macOS, not ignored.
5. [core] No `fgos-git` test answers `borrow-unsupported` or `publication-borrow-unavailable` on macOS: step
   `fgos-git tests` of the new macOS job runs `cargo test --locked -p fgos-git --no-fail-fast` and fails if either text appears
   in the log; the tests that do not fail for that cause pass or are listed in the closing report by cause and row.
6. [core] The tombstone fence and Git's native-lock quarantine swap by `exchange_paths` on macOS and Linux, and a test
   proves the swap leaves no instant in which the path is missing; the two old `renameat2` copies are gone
   (`rg renameat2 packages` finds only `fgos-durable-file`).
7. [core] Linux and Windows are unchanged: `cargo test -p fgos-process -p fgos-holder-lock -p fgos-durable-file` passes on
   Linux, and `cargo check --locked --all-targets --target x86_64-pc-windows-msvc` passes for those crates and `fgos-git`.
8. [debt-ok] The macOS leg of `ci.yml` no longer leaves out `fgos-git` and `fgos-holder-lock`. If a test of either still
   fails there for a cause outside this plan, the crate stays out and the comment names each cause and its row.

## Non-goals

- Process scan on macOS (`Scan::Unsupported`), `macos-tree` containment, and the `fgos internal quiesce-scan` route.
- The Event Store on macOS (p-zsy3fmbcpd), the activation of `git-wal-v1` there (p-w2y7uf2lso) and the Node suite (p-6xr2muqc7f).
- Windows holder listing.
- Listing holders that belong to another user: libproc refuses their descriptor tables, and they read as "does not hold",
  as on Linux.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| macOS branch of `lock_holders` and `lock_holders_among` | process | at: packages/process/rust/src/platform/macos.rs |
| macOS branch of `validate_quiescent` | holder-lock | grows `port.rs`; no new public name |
| `exchange_paths` (atomic swap of two paths) | durable-file | at: packages/durable-file/rust/src/lib.rs; survivor: durable-file; retired: the two `renameat2` copies in `tombstone.rs` and `native_lock.rs` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [List lock holders on macOS and measure the kernel's lock flag](phase-01-macos-holder-listing.md) | - | packages/process/rust/src/platform/macos.rs, packages/process/rust/tests/holders_multiprocess.rs, .github/workflows/holder-lock-cross-platform.yml, docs/platform/process/spec.md | 1 | running |
| 2 | [Admit borrowed locks, read holders and add the atomic exchange](phase-02-macos-port-admission.md) | 1 | packages/holder-lock/rust/src/**, packages/holder-lock/rust/tests/**, packages/durable-file/rust/src/lib.rs, docs/platform/holder-lock/spec.md, `apps/fgos/src/wiring/doctor/holder_lock.rs` | 2 | parked |
| 3 | [Move Git to the exchange, run Git on macOS, close](phase-03-git-on-macos-and-close.md) | 2 | packages/git/rust/src/native_lock.rs, packages/git/contracts/mutation-census.v1.json, .github/workflows/holder-lock-cross-platform.yml, .github/workflows/ci.yml, docs/platform/git/spec.md, docs/platform/packaging-distribution/spec.md, changelog.d/261219-0124-macos-holder-lock.md, plans/261219-0124-macos-holder-lock-driver/reports, `packages/git/rust/tests/publication.rs` | 3 | parked |

Phase 2 adds `exchange_paths` and moves the tombstone to it; phase 3 moves Git's quarantine to it and edits nothing in `fgos-durable-file`.

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch | fgos land macos-holder-lock-driver/plan | lead |
| land the closing report | fgos land --paths "plans/261219-0124-macos-holder-lock-driver/**" --message "<message>" | lead |

The macOS run starts by itself when the plan branch is pushed (the workflow triggers on the paths above), so no host
step dispatches it.

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

Three phases on one plan branch and one land, in series: each needs the macOS result of the one before (the flag
measurement decides the listing rule, the listing decides admission, admission lets Git run). Nothing outside the branch
changes before the land, so one revert undoes it. The macOS answers cannot be known on this Linux box, so each phase
ends with a push and a read of the run.

## Owner questions

None. The owner goal (macOS CI builds green) and the row fix the scope; the choices above follow the evidence.

## Risks and rollback

- **The lock flag may not behave as designed.** If a refused `LOCK_NB` attempt leaves the flag on its description, a
  contender would be listed as a holder until it closes. Phase 1 measures it; the rule it may add is a narrowing that
  the same run proves (for example a private-description try-lock to confirm the lock is held, or `LOCK_UN` on a
  description that never held it). If no rule is provable, the listing stays `Unlistable`, criteria 2 to 5 are not met,
  and the lead stops and raises it with `fgos supervisor raise --kind coordination-help --ref plan:261219-0124-macos-holder-lock-driver
  --reason "macOS lock flag not listable: <measurement>"`. It never lands a listing that names contenders as holders.
- **No Mac here.** Behaviour on macOS is known only from the runner, so each phase may need several pushes. The lead
  reads steps, not the overall colour: the job is `continue-on-error`.
- **Other users' processes.** libproc refuses their descriptors, so a foreign-user holder reads as absent. The spec
  states this limit, as for Linux.
- **Containment stays best-effort.** A `setsid` escapee of a borrowed child survives the group kill; the new listing
  sees it only while it still holds the description, and then refuses with `ForeignHolder`.
- **Cost.** Listing walks every pid and every fd, as the Linux scan does. The port calls it only at admission and
  status, never in a loop per operation.
- **Shared files with plan 261217-2011-macos-node-suite-portable** (`ci.yml`, the packaging, process and holder-lock specs,
  `macos.rs`, the Git census): whichever lands second merges those hunks by hand and, if `macos.rs` or the crate list changed,
  reruns the macOS job.
- Rollback: revert the land commit. No record format changes; macOS returns to `borrow-unsupported` and
  `unlistable`, which is loud and safe.
