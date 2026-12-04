---
id: p-grigol6jzj
title: CI's workspace clippy step is red on three fgos-git lints, so -D warnings keeps no other crate clean
status: proposed
priority: P2
area: git
created: 2026-12-04
createdBy: lead:fgos-4uep@fg-server2
---

# Why

On 2026-12-04 (plan 261204-0825 tier 8, phase 8) `cargo clippy --locked --workspace --all-targets -- -D warnings` (.github/workflows/ci.yml:415) fails in fgos-git before reaching other crates: packages/git/rust/src/driver.rs:501 `trusted_root` is never used (dead code); driver.rs:327 collapsible `if` (clippy::collapsible_if); packages/git/rust/src/publication.rs:346 redundant closure `|h| fgos_holder_lock::BorrowedHandle::new(h)`. It was already red before tier 8. Tier 8 made fgos-supervision clean (`cargo clippy -p fgos-supervision --all-targets --no-deps -- -D warnings`), but while the workspace step is red CI cannot hold any crate clean.

# Done when

`cargo clippy --locked --workspace --all-targets -- -D warnings` is clean on main, with no behaviour change in fgos-git (dead code removed or justified with a one-line allow reason).

# Notes

Found by the tier-8 lead; fgos-git is tier 2 (T2) and outside the tier-8 footprint, so tier 8 did not edit it. Related: p-nyqgn6nfwl (supervision clippy).
