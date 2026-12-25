---
id: ds-x2lem3bmgy
title: "Discovery: Delete the node-addon crate now that no Node payload loads it"
status: settled
source:
  - p-eugmkzzdpa
created: 2026-12-24
case: wf-run-1798153817282-1a74193e
---

# Discovery: Delete the node-addon crate now that no Node payload loads it

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> No release payload loads the addon, but the repository itself still does: scripts/lib/native-door.mjs and git-ports.mjs, many scripts and Node tests, the dev host and the keeper's addon rebuild. So do not delete the crate or the door the-node-addon-never-links-the-execution-engine. Write in the git spec why both stay.

## 4. Quyết định đã chốt

**D1**

> Take the item's second Done-when exit: keep packages/execution/node-addon and record the reason in docs/platform/git/spec.md (decision history), naming p-eugmkzzdpa.

**D2**

> Keep the door the-node-addon-never-links-the-execution-engine: the crate is still loaded into a Node process, so its reason still holds.

**D3**

> Reword the retiredBy lines in kernel-lock-primitive.yaml and list-run-directories.yaml so they no longer name this item as the change that deletes the crate. The condition becomes 'when the addon is deleted'. Whether the single-load kernel lock debt then needs its own backlog row is for planning to settle against the door schema.

**D4**

> Deleting the crate would first mean moving the repository tooling and its Node tests off the addon. That is a separate, much larger piece of work and is not part of this item.

## Hand-off

**Outcome (the item as written)**

> Delete the node-addon crate now that no Node payload loads it
> 
> 
> # Why
> 
> harden-next-round named debt: packages/execution/node-addon and its door row the-node-addon-never-links-the-execution-engine survive the Node payload deletion. Source: plans/261124-1026-harden-next-round/reports/program-close.md
> 
> # Done when
> 
> The crate and its door row are deleted, or the spec says why they stay; cargo test --workspace green.
> 
> # Notes
> 
> Opened at the close of plans/261124-1026-harden-next-round (phase 5r).

**Verify command**

> cargo test --workspace && node --test test/architecture.test.mjs && rg -q 'p-eugmkzzdpa' docs/platform/git/spec.md && ! rg -q 'p-eugmkzzdpa' packages/component-authority/model/doors

**Evidence**

> docs/platform/git/spec.md:13 - repository tooling reaches the typed Git ports through the combined N-API addon (scripts/lib/git-ports.mjs)
> scripts/lib/git-ports.mjs:14 - imports loadNativeAddon from native-door.mjs, and line 15 imports ensureGitAddon
> scripts/check-backlog-reconciliation.mjs:15 - a repository check stages the addon before reading YAML
> test/git/inspect.test.mjs:8 - Node tests build and load the addon; many test/git, test/event-store and test/config files do the same
> scripts/run-rust-dev-host.mjs:119 - the dev host builds fgos-node-addon together with fgos
> apps/fgos/src/wiring/supervision/addon.rs:2 - the keeper rebuilds a missing or stale staged addon
> packages/distribution/rust/src/manifest.rs:118 - a content payload release declares no native addon
> plans/261124-1026-harden-next-round/reports/program-close.md:51 - the remaining non-Rust readers are repository tooling under scripts/lib/ or shipped skill scripts, each held by a lasting row
> packages/component-authority/model/doors/kernel-lock-primitive.yaml:20 - retiredBy names p-eugmkzzdpa as the deletion of the crate and its single-load marker
> packages/component-authority/model/doors/list-run-directories.yaml:22 - retiredBy names p-eugmkzzdpa for the addon carrier of the assignment layout
> test/architecture.test.mjs:1339 - an architecture test reads the addon's Cargo.toml

Source: p-eugmkzzdpa

discussion: settled
