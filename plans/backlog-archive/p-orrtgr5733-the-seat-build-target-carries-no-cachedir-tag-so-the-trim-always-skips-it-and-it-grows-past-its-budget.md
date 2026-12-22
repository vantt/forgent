---
id: p-orrtgr5733
title: The seat build target carries no CACHEDIR.TAG, so the trim always skips it and it grows past its budget
status: done
statusC: done
priority: P2
area: execution-core
workType: task
goal: p-o63guh5vrp
ceiling: execute
created: 2026-12-16
createdBy: supervisor:fgos-mwes@fg-server2
---

# Why

The trim only touches a Cargo target directory that carries CACHEDIR.TAG. Head targets get the tag when they are mounted (packages/execution/engine/src/confinement/policy/resolver.rs) and the land target gets it too, but no code in the tree writes it for the seat target, .fgos/runtime/seat/cargo-target. On 2026-12-16 at 11:30 that directory held 47 GiB against the 20 GiB budget its lead reported, and `fgos worktree remove` answered `seatTarget: kept: no CACHEDIR.TAG`. Ten minutes earlier a land had been refused capacity-held with 18 GiB free against the floor of 20.

The release build cache has the same defect, and it blocks more. On 2026-12-17 `.fgos/runtime/release/cargo-target` on fg-server2 held 129 GiB against its 60 GiB budget, and a land was refused `capacity-held` at 17 GiB free. The directory was recreated on 2026-12-16 at 13:01 without the tag. The sweep below the disk floor skips it, `fgos worktree targets --reap` always keeps the release cache and then skips the trim, and neither raises an event. The release of 2026-12-16 failed on the full disk (ticket c-205195-1797432058126).

# Done when

The seat target carries the tag however it was created, including a directory that already exists without one, and a trim brings an idle seat target back within its budget; a test shows both.

The release cache meets the same three conditions, and a sweep below the disk floor that skips an over-budget cache raises one event naming it.

# Notes

Reuse fgos_git::write_cachedir_tag, which leaves an existing file alone. Separate from p-3h3wwbka2r (the developer target has no budget at all) and from the land pool trim that landed as d22964da6f.

On 2026-12-17 three head caches (about 6 GiB each) and `.fgos/runtime/git-addon` (4.4 GiB) had no tag either. Code: `trim_to_budget` and `reap` in packages/distribution/rust/src/targets.rs, `trim_land_target` in apps/fgos/src/wiring/worktree.rs. Owner question for the immediate cleanup: q-jabsih4acf.
