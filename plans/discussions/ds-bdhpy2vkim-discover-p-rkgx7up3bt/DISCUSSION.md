---
id: ds-bdhpy2vkim
title: "Discovery: Land builds git-addon from a stale write-scope cache and goes red"
status: open
source:
  - p-rkgx7up3bt
created: 2026-12-24
case: wf-run-1798074602927-9c815923
---

# Discovery: Land builds git-addon from a stale write-scope cache and goes red

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The goal is stated (a land whose diff does not touch git-addon must not fail on cached build state), but the failing mechanism is not identified. git-addon's build.rs writes no write-scope cache, and the searches of the land logs found no write-scope or git-addon compile error for the reported failure. A stale Cargo artifact in the shared land target is a hypothesis only, not evidence.

**Open: the missing point**

> The exact error line and land log of the failing land of 2026-12-15, and what 'write-scope cache in git-addon's target directory' refers to: the compiled fgos-write-scope artifact in a Cargo target (which target: land/cargo-target, the main checkout's target/, or a candidate's) or the staged addon under .fgos/runtime/git-addon. Also which source file was touched. The friction record (class land-git-addon-stale-write-scope-cache) may hold this; this worker could not read it because the fgos read verbs needed approval.

**Evidence**

> plans/backlog/p-rkgx7up3bt-land-builds-git-addon-from-a-stale-write-scope-cache-and-goes-red.md - the item itself says the exact error line is still needed to reproduce
> packages/execution/node-addon/build.rs:1-3 - the addon's build script only calls napi_build::setup(), so it writes no write-scope cache
> scripts/lib/git-addon-stage.mjs:55-68 - the staged addon is keyed on the content of every Cargo workspace member's .rs, .toml and .json files plus Cargo.toml and Cargo.lock
> scripts/lib/git-addon-stage.mjs:163-187 - a missing stage is built with cargo build -p fgos-node-addon into CARGO_TARGET_DIR or target/
> packages/git/rust/src/land.rs:13-15 - land and release check commands share one Cargo target that outlives each candidate checkout
> .fgos/config.yaml:336 - the land's regenerate command runs npm run build:skills, and scripts/build-skill-wrappers.mjs:15 imports the addon builder
> .fgos/runtime/land/land-2866100-1797304141933447237-1.log:2,83 - a land built the addon and compiled fgos-write-scope; the search of this log matched no error line

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Land builds git-addon from a stale write-scope cache and goes red
> 
> 
> # Why
> 
> On 2026-12-15 a land ran cargo build for git-addon and failed because a stale write-scope cache sat in git-addon's target directory. The agent had to touch a git-addon source file so cargo rebuilt it. A land that fails on build cache state, not on the change, costs a rerun and a guess. Recorded as friction class land-git-addon-stale-write-scope-cache (subject backlog:land-git-addon-stale-cache).
> 
> # Done when
> 
> A land whose diff does not touch git-addon never fails on git-addon's cached write-scope state: the cache is keyed on its real inputs (or invalidated when they change), or land does not rebuild git-addon for such a diff. Reproduced first, then proved by a test.
> 
> # Notes
> 
> Need the exact error line from the failing land to reproduce; find where the write-scope cache is written in git-addon's build (build.rs or the land build step).

**Open point**

> The exact error line and land log of the failing land of 2026-12-15, and what 'write-scope cache in git-addon's target directory' refers to: the compiled fgos-write-scope artifact in a Cargo target (which target: land/cargo-target, the main checkout's target/, or a candidate's) or the staged addon under .fgos/runtime/git-addon. Also which source file was touched. The friction record (class land-git-addon-stale-write-scope-cache) may hold this; this worker could not read it because the fgos read verbs needed approval.

Source: p-rkgx7up3bt
