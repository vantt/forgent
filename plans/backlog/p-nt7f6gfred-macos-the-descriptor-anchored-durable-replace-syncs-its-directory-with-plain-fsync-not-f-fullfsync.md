---
id: p-nt7f6gfred
title: "macOS: the descriptor-anchored durable replace syncs its directory with plain fsync, not F_FULLFSYNC"
status: proposed
priority: P3
area: durable-file
workType: task
discoveredFrom: p-l3hszu75mw
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-12-17
createdBy: planner:fgos-l2uf@fg-server2
---

# Why

packages/durable-file/rust/src/beneath.rs replace() syncs the file with File::sync_all (F_FULLFSYNC on Apple systems) but the directory with rustix fsync, which on macOS does not flush the drive cache. The rename can therefore be lost at power loss although the caller was told it is durable. The mailbox store uses this door. Read in source, not measured.

# Done when

On macOS the directory sync of TrustedDir replace uses F_FULLFSYNC like sync_directory in the same crate; Linux is unchanged; the durable-file tests pass on a macOS runner.

# Notes

Found while planning p-l3hszu75mw; the Git WAL does not use this door.
