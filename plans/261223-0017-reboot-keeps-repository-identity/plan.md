---
contract: plan-v1
title: "A reboot that renumbers block devices no longer locks the event store and the git journal"
status: running
priority: P0
blockedBy: []
footprint:
  - packages/event-store/**
  - packages/git/**
  - apps/fgos/src/wiring/doctor/**
  - apps/fgos/tests/all.rs
  - apps/fgos/tests/renumbered_device.rs
  - apps/fgos/tests/cli_tests.rs
  - packages/distribution/contracts/doctor-registry.v1.json
  - test/setup/doctor-registry.test.mjs
  - docs/platform/event-store/spec.md
  - docs/platform/git/spec.md
  - docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
  - docs/how-to/install-fgos-in-a-project-and-use-doctor.md
  - changelog.d/261223-0017-reboot-keeps-repository-identity.md
  - plans/261223-0017-reboot-keeps-repository-identity/**
source:
  - p-nbczrxpzlt
created: 2026-12-23
lead: head:lead-forgent-261223-0017-reboot-7e845
host: fg-server2-jdp2bv
base: 4f24b1115763488688c34d077bf426068898c373
---

# A reboot that renumbers block devices no longer locks the event store and the git journal

The owner reviewed and approved the outcome, criteria and non-goals on 2026-12-23 and asked for this plan to run before
the other waiting plans. The design, phases and unattended run below were added without widening that scope.

## Outcome

Repository and store identity survive a reboot that renumbers block devices on Linux. Records written before the change
stay readable, a copied clone is still refused, and one door reports and repairs a mismatch.

## Acceptance criteria

1. [core] The persisted identity of the common directory does not depend on the device number on ext4 and btrfs: it uses
   the filesystem id of `statfs` (`f_fsid`, derived from the filesystem UUID, readable inside a sandbox). Other
   filesystems keep the present form. One leaf in the lowest layer builds it; the event store, the git journal and the
   worktree admin records use it. Any other place that persists a device number is found and listed (section
   "Other places that persist a device number").
2. [core] A directory with another inode (a copy) is refused.
3. [core] A value written before the change, in `store.json` or in a journal record, is accepted when the inode matches
   and the device number is the current one. Journal records are not rewritten; a prior identity is recorded as an alias.
4. [core] `fgos doctor` reports an identity mismatch and `doctor --fix` repairs it only when machine id and inode match.
5. [core] When the mirror fetch mapping provenance is missing while `git config` still holds every mapping,
   `doctor --fix` records it again. Today it does nothing and every event write stays refused.
6. [core] With a changed device number (simulated in a test), an event write, a land and a worktree create succeed.
7. [core][live-proof: lead:SUPERVISOR] After the next reboot, `fgos questions` and a land work with no hand repair.

## Non-goals

Restoring the journal set aside on 2026-12-23; any change to the macOS or Windows identity forms.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The persistent identity of a directory on Linux and the record of the common directory's identity and aliases | `git` | the lowest layer that needs it, because the event store already depends on it; survivor: git; retired: the Linux `dev_ino` of `packages/event-store/rust/src/identity.rs`; at: packages/git/rust/src/common_dir_identity.rs |
| Doctor row and fix `git-common-dir-identity` | `doctor-readiness-registry` | one more row and one more fix in the existing registry; at: apps/fgos/src/wiring/doctor/git.rs |
| `git-publication-refspecs` also records missing mapping provenance | `doctor-readiness-registry` | widens the condition of the existing fix; no new mechanism |

## Design

**Form.** On ext4 (`statfs` magic `0xEF53`) and btrfs (`0x9123683E`) with a non-zero `f_fsid`, the identity is
`fsid:<16 hex digits>:<inode>`, with the digits as `stat -f -c %i` prints them. Everything else keeps
`<device>:<inode>`. The prefix makes the two forms impossible to confuse.

**One record, no rewrite.** `<common dir>/fgos/identity.json` holds four fields:

- `v`: 1.
- `identity`: the present form of the common directory.
- `journalIdentity`: the name the journal's records carry.
- `aliases`: earlier names of the same directory.

A record counts only while its `identity` equals the one computed now. A copied record therefore grants nothing.

**The journal keeps the name it started with.** `repository_identity()` answers `journalIdentity`. An existing journal
keeps its old `<device>:<inode>` text there as a fixed name, never computed from the device again. A new journal starts
with the `fsid:` form. This matters because the name is hashed into the authority binding of every chain and into every
compacted receipt. A changed name would make pending recoveries and retried operation ids refuse, and would need edits
in `land.rs`, `refs.rs`, `remote.rs`, `publication.rs` and `repository_config.rs`; those files stay as they are.

**What is accepted.** A recorded value is accepted when it is the present identity, the present `<device>:<inode>`, or an
alias of a valid record. The first writer after the upgrade creates the record, and only if every existing chain
carries the present name; a journal whose chains are all compacted cannot show its name and gets no record. If a reboot
comes before that, nothing is adopted silently: the doctor fix repairs it.

**Alternatives rejected.** Rewriting journal records (excluded by criterion 3, and each record's digest covers it).
Upgrading `store.json` in place (a release still running from before the change would then refuse the store). A second
alias list in the event store (two places to repair).

## Other places that persist a device number

Row `p-3h6j6f7nkt` holds these four; this plan does not change them.

| Place | Effect after a renumbering |
|---|---|
| `cwd_dev_ino` in `packages/holder-lock/rust/src/fence.rs` (lease file name, and the checkout resource name of commit and sync chains) | a commit interrupted by the reboot is closed as another checkout's; it does not block later writes |
| `binding` in `packages/git/rust/src/scoped_commit.rs`, compared again in `inspect.rs` | main-checkout commits not yet pushed are not recognised as the checkout's own |
| `NativeLockArtifact.device` in `packages/git/rust/src/native_lock.rs` | a native lock left by a dead writer stays for a hand repair |
| `identity.dev` in `packages/execution/checkout/src/record.rs` | a prepared worktree reads as unrecorded |

The other uses found (`restore.rs`, `driver.rs`, `inspect.rs`, `mailbox`, `run-supervisor`, `process`,
`scripts/lib/native-door.mjs`) compare two readings of the same running system.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [One identity that survives a renumbering, used by the git journal](phase-01-git-identity-and-journal.md) | - | packages/git/rust/**, docs/platform/git/spec.md | 1 | running |
| 2 | [Doctor records a missing mapping provenance again](phase-02-mapping-provenance-fix.md) | - | apps/fgos/src/wiring/doctor/git.rs | 1 | running |
| 3 | [The event store uses the same identity](phase-03-event-store-identity.md) | 1 | packages/event-store/rust/**, docs/platform/event-store/spec.md | 2 | running |
| 4 | [Doctor reports and repairs an identity mismatch](phase-04-doctor-identity-row.md) | 1, 2, 3 | apps/fgos/src/wiring/doctor/git.rs, apps/fgos/tests/cli_tests.rs, packages/distribution/contracts/doctor-registry.v1.json, test/setup/doctor-registry.test.mjs, docs/platform/git/spec.md, docs/platform/packaging-distribution/contracts/setup-doctor-registry.md, docs/how-to/install-fgos-in-a-project-and-use-doctor.md | 3 | draft |
| 5 | [Whole-path proof, integration and close](phase-05-integration-and-close.md) | 4 | apps/fgos/tests/all.rs, apps/fgos/tests/renumbered_device.rs, packages/git/contracts/mutation-census.v1.json, changelog.d/261223-0017-reboot-keeps-repository-identity.md, plans/261223-0017-reboot-keeps-repository-identity/reports/** | 4 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch | fgos land 261223-0017-reboot-keeps-repository-identity/plan | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One land of all five phases: the journal and the store must read the same record, and the doctor repairs both. The change
writes one new local file and rewrites no stored data, so one `git revert` is a real way back.

## Owner questions

None. The owner approved the outline on 2026-12-23.

## Risks and rollback

- **Reboot before the first write of the new release.** The record does not exist yet, so writes are refused once more.
  `fgos doctor --fix --only git-common-dir-identity` repairs it.
- **Block-level copies.** An ext4 snapshot mounted beside its original has the same filesystem id and inode, so it is no
  longer told apart, as is already the case on macOS. A file copy still is.
- **Repair accepts evidence, not proof.** The same machine id and inode with another device number is what a renumbering
  looks like. A different filesystem that happens to reuse the inode would look the same, which is why the repair runs
  only when someone asks for it and names both identities in its message.
- **Going back to an older release.** An existing journal and store keep their old text, so an older release reads them
  until the next renumbering. A journal or store created by the new release carries the `fsid:` form, and an older release
  refuses it. A worktree move or remove that the new release left unfinished carries the `fsid:` form too, so finish or
  recover those before going back.
- **A journal with only compacted receipts.** It cannot show its old name, so after a renumbering its next operation takes
  the present one, as today. A retry of an operation id from before is then refused as a conflict.
- **A changed filesystem UUID** (`tune2fs -U`) looks like a renumbering and needs the same repair.
- Rollback: `git revert` of the land. `identity.json` is then unused and may stay.

## Facts

- 2026-12-22 and 23: the root SSD came up as `66306`, then `66307`, then `66308`. `store.json` and every journal record
  hold `<st_dev>:<st_ino>`, so queue, questions, plan facts, land and worktree verbs were refused.
- Sites: `dev_ino` in `packages/event-store/rust/src/identity.rs`, `repository_identity` in
  `packages/git/rust/src/wal.rs`, `admin_identity` in `packages/git/rust/src/worktree.rs`.
- `install_fetch_mapping` in `apps/fgos/src/wiring/doctor/git.rs` repairs only when a config line is missing.
- `f_fsid` of the main checkout on fg-server2 (ext4) is `4dbae7baf355b089`.
- Readers of the journal identity: `Wal::inspect` and `Wal::begin` compare it, and seven other modules of `packages/git` read or hash it.
- `ensure_fetch_mapping` already records an approval without touching `.git/config` when every mapping is present; only
  the doctor never calls it in that case.
- Prior art: the device form came with `25074b911d` (event store) and `ef7d3f48da` (journal). macOS got a volume UUID in
  the event store because its device number changes across reboots. Nothing was removed earlier that would solve this.
