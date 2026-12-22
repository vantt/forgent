---
contract: plan-v1
title: "A reboot that renumbers block devices no longer locks the event store and the git journal"
status: draft
priority: P0
blockedBy: []
footprint:
  - packages/event-store/**
  - packages/git/**
  - apps/fgos/src/wiring/doctor/**
  - packages/distribution/contracts/doctor-registry.v1.json
  - docs/platform/event-store/spec.md
  - docs/platform/git/spec.md
  - changelog.d/261223-0017-reboot-keeps-repository-identity.md
  - plans/261223-0017-reboot-keeps-repository-identity/**
source:
  - p-nbczrxpzlt
created: 2026-12-23
---

# A reboot that renumbers block devices no longer locks the event store and the git journal

The owner reviewed and approved this outline on 2026-12-23 and asked for it to run before the other waiting plans. The
planner completes it to `ready` (authority map, phase table and files, unattended run) without widening the scope.

## Outcome

Repository and store identity survive a reboot that renumbers block devices on Linux. Records written before the change
stay readable, a copied clone is still refused, and one door reports and repairs a mismatch.

## Acceptance criteria

1. [core] The persisted identity of the common directory does not depend on the device number on ext4 and btrfs: it uses
   the filesystem id of `statfs` (`f_fsid`, derived from the filesystem UUID, readable inside a sandbox). Other
   filesystems keep the present form. One leaf in the lowest layer builds it; the event store, the git journal and the
   worktree admin records use it. Any other place that persists a device number is found and listed.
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

## Facts

- 2026-12-22 and 23: the root SSD came up as `66306`, then `66307`, then `66308`. `store.json` and every journal record
  hold `<st_dev>:<st_ino>`, so queue, questions, plan facts, land and worktree verbs were refused.
- Sites: `dev_ino` in `packages/event-store/rust/src/identity.rs`, `repository_identity` in
  `packages/git/rust/src/wal.rs`, `admin_identity` in `packages/git/rust/src/worktree.rs`.
- `install_fetch_mapping` in `apps/fgos/src/wiring/doctor/git.rs` repairs only when a config line is missing.
- `f_fsid` of the main checkout on fg-server2 (ext4) is `4dbae7baf355b089`.
