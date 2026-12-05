---
id: p-grigol6jzj
title: CI's workspace clippy step is red on three fgos-git lints, so -D warnings keeps no other crate clean
status: done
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

2026-12-05, plan 261204-2320: the three fgos-git lints are gone and `cargo clippy -p fgos-git --all-targets --no-deps -- -D warnings` is clean on main (9a31b35103). `driver.rs`: dead `GitDriver::trusted_root` removed, its test now calls `GitDriver::trusted_root_at` (same disk-only topology, no Git child), and the nested `if` in `prepare_directories` collapsed; `publication.rs`: the closure replaced with `fgos_holder_lock::BorrowedHandle::new`. `cargo test -p fgos-git` passes, 129 unit tests plus the integration suites.

Still open, so this row closes on its fgos-git part only: `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` is not clean on main. Outside fgos-git the step still fails in `fgos-mailbox-core` (1, `delivery.rs:637` too many arguments), `fgos-agent-context-engine` (3) and `fgos-observe` (3). Row p-sr2f5prpnl covers the fgos-observe part as part of main CI being red; no row yet covers the `fgos-mailbox-core` and `fgos-agent-context-engine` lints, which is recorded in the closing report as an item for the owner. The criterion that carries this is 9 in plan 261204-2320, whose workspace half is `debt-ok`.
