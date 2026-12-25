---
id: ds-b4w3ceawmz
title: "Discovery: The authority check judges a module-only crate root by its modules, so it needs no hexagon label"
status: open
source:
  - p-bvyl3pda2x
created: 2026-12-25
case: wf-run-1798157656910-830910d8
---

# Discovery: The authority check judges a module-only crate root by its modules, so it needs no hexagon label

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The checker change itself is well located (check/cargo.rs pins each path dependency on the crate root). But moving that judgment to the using files exposes edges that are hidden today: packages/supervision/rust/src/queue.rs is valued domain and imports the infra crates fgos_event_store, fgos_git and fgos_identity. land looks clean. No checker run was made, so the number of new violations is not measured.

**Open: the missing point**

> How should this row keep `authority check --all` at zero once supervision's use of infra crates is judged on the using files: (a) this row also moves that supervision code behind ports or splits it, (b) this row waits on or merges with p-y6kt3hpykj, which requires measuring first and an owner decision before the reader refuses more, or (c) the row is narrowed to skipping module-only roots, with the using-file judgment left to p-y6kt3hpykj (dependencies of these two crates would then be judged nowhere until it lands)? Answer q-s74xar5r3e A also refused a checker change within plan 261218-0042, on the grounds that it changes the rule for every project using fgOS and needs a new home for Cargo dependency pinning.

**Evidence**

> domains/coding/rust/src/authority/check/cargo.rs:96-145 - the Cargo reader emits one edge from a crate's entry file to each path dependency's entry file
> domains/coding/rust/src/authority/check/rust.rs:139-163 - the Rust reader reads only `use crate::...` and `mod`, so a `use fgos_x::...` makes no edge on the using file
> domains/coding/rust/src/authority/check/rules.rs:195 - order-downward refuses an edge to a value listed earlier, unless it is an implemented port
> packages/component-authority/model/layers.yaml:14-30 - hexagon order is entry, infra, use-case, domain, kernel; both order-downward and port-wiring apply
> packages/component-authority/model/components.yaml:517-525 - queue.rs is domain; lib.rs of supervision is entry with an exception naming this row
> packages/component-authority/model/components.yaml:168,192,242 - event-store, git and identity are infra
> packages/supervision/rust/src/queue.rs:5-17 - queue.rs imports fgos_event_store, fgos_git and fgos_identity outside test code
> packages/component-authority/model/components.yaml:560-562 - land's root exception; land.rs is infra
> plans/backlog/p-y6kt3hpykj-the-authority-check-does-not-see-a-rust-dependency-written-as-an-inline-path-or-as-a-use-of-another-crate.md - a use of a workspace crate is that row's scope; it says the measure comes first and the owner decides
> docs/platform/component-authority/spec.md:349 - the decision records that the checker was not changed (option B refused) and that judging the using files is row p-y6kt3hpykj

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> The authority check judges a module-only crate root by its modules, so it needs no hexagon label
> 
> 
> # Why
> 
> Plan 261218-0042 gave the crate roots packages/supervision/rust/src/lib.rs (entry) and packages/land/rust/src/lib.rs (infra) exceptions lines (owner answer q-s74xar5r3e A), because the checker pins every Cargo dependency of a crate on its root file (check/cargo.rs) and judges the root by hexagon. The roots hold only mod, re-export and constant lines.
> 
> # Done when
> 
> The checker judges Cargo dependencies on the files that use them and skips a root that holds only module lines; both exceptions lines are removed and authority check --all stays at zero.
> 
> # Notes
> 
> Opened by plan 261218-0042-authority-violations-to-zero, whose exceptions lines name this row as the one that removes them. Related: p-y6kt3hpykj.

**Open point**

> How should this row keep `authority check --all` at zero once supervision's use of infra crates is judged on the using files: (a) this row also moves that supervision code behind ports or splits it, (b) this row waits on or merges with p-y6kt3hpykj, which requires measuring first and an owner decision before the reader refuses more, or (c) the row is narrowed to skipping module-only roots, with the using-file judgment left to p-y6kt3hpykj (dependencies of these two crates would then be judged nowhere until it lands)? Answer q-s74xar5r3e A also refused a checker change within plan 261218-0042, on the grounds that it changes the rule for every project using fgOS and needs a new home for Cargo dependency pinning.

Source: p-bvyl3pda2x
