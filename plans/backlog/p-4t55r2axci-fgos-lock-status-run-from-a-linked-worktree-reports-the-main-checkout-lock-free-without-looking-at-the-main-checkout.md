---
id: p-4t55r2axci
title: fgos lock-status run from a linked worktree reports the main checkout lock free without looking at the main checkout
status: proposed
area: holder-lock
workType: bug
created: 2026-12-24
createdBy: shaper:fgos-cd4q@fg-server
---

# Why

From a linked worktree, `fgos lock-status` answers `mainCheckout.outcome: free` with the path `<worktree>/.fgos/locks/main-checkout.lock`, a file that never exists there (`via: absent-file`). Every land takes `<main checkout>/.fgos/locks/main-checkout.lock`: `params` in packages/git/rust/src/land.rs builds it from `trusted_main_root()`. The report reads the caller tree instead (`RootPolicy::CallerTree` in apps/fgos/src/wiring/lock_status.rs). Heads and workers normally sit in linked worktrees, so a session checking who holds the lock during a wait or after main-checkout-busy is told it is free. The other repo-scoped rows come from the same root, so they are likely affected too.

# Done when

While another process holds the main checkout lock, `fgos lock-status` run from a linked worktree of that repository reports `mainCheckout.outcome: held` with the holder and the main checkout's lock path, the same answer as when run in the main checkout. A test covers this case.

# Notes

Found 2026-12-24 while shaping p-ktwlw3j2cs (discussion ds-63c3ts2sea). Observed on fg-server: the call from the worktree probed the worktree path; the same call with `--dir <main checkout>` probed the main path. Not reproduced with the lock actually held: read from the output path and the source. Not checked: whether any repo-scoped lock is meant to be per worktree, and whether `fgos lock fence` resolves the same wrong root.
