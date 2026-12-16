---
id: p-orrtgr5733
title: The seat build target carries no CACHEDIR.TAG, so the trim always skips it and it grows past its budget
status: proposed
priority: P2
area: execution-core
workType: task
created: 2026-12-16
createdBy: supervisor:fgos-mwes@fg-server2
---

# Why

The trim only touches a Cargo target directory that carries CACHEDIR.TAG. Head targets get the tag when they are mounted (packages/execution/engine/src/confinement/policy/resolver.rs) and the land target gets it too, but no code in the tree writes it for the seat target, .fgos/runtime/seat/cargo-target. On 2026-12-16 at 11:30 that directory held 47 GiB against the 20 GiB budget its lead reported, and `fgos worktree remove` answered `seatTarget: kept: no CACHEDIR.TAG`. Ten minutes earlier a land had been refused capacity-held with 18 GiB free against the floor of 20.

# Done when

The seat target carries the tag however it was created, including a directory that already exists without one, and a trim brings an idle seat target back within its budget; a test shows both.

# Notes

Reuse fgos_git::write_cachedir_tag, which leaves an existing file alone. Separate from p-3h3wwbka2r (the developer target has no budget at all) and from the land pool trim that landed as d22964da6f.
