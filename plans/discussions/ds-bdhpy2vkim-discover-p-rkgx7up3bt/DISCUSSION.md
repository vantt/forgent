---
id: ds-bdhpy2vkim
title: "Discovery: Land builds git-addon from a stale write-scope cache and goes red"
status: paused
source:
  - p-rkgx7up3bt
created: 2026-12-24
case: wf-run-1798074602927-9c815923
---

# Discovery: Land builds git-addon from a stale write-scope cache and goes red

## 1. Trạng thái hiện tại

- The missing point is answered as far as the evidence goes (section 3). The land the item describes no longer exists:
  since 2026-12-16 `fgos land` builds nothing, so it cannot fail on a stale build.
- The same fault can still happen where checkouts share a Cargo target. That is already its own item, p-7uqio5zlge.
- Decided by the owner on 2026-12-24: close the item (D1). p-rkgx7up3bt is `wontfix`; this discussion is linked as a
  source of p-7uqio5zlge, which owns what remains. Nothing here is left to plan.
- The discussion ends paused, not settled: settling would start a planner, and there is nothing to plan.
- The owner's answer is recorded on q-dzuum2qot4, the same question asked again with the short ref, because the store
  refused it on q-j7ocf5rwak (p-xlsrv65xxn). q-j7ocf5rwak and its duplicate q-f6bhbtp5qj are cancelled.

## 2. Mục tiêu & đề bài

A land must not go red because of leftover build state instead of the change it carries. The item asked for this to be
reproduced, fixed in the land, and proved by a test. The land has since stopped running commands, so the question is
whether anything of the item is left that another item does not already own.

## 3. Vấn đề rõ / chưa rõ

| # | Point | State | Evidence |
|---|---|---|---|
| 1 | What the "stale write-scope cache" was | Likely, not proven: the compiled `fgos-write-scope` crate, left in the shared land Cargo target by another checkout | No file named a write-scope cache was found. Commit 3d6c9b4f4f (2026-12-14) made land candidates reuse warm targets, and a paths land use the shared root. The note in p-ecofaploih says stale artifacts in the shared target turned the same land red twice |
| 2 | Can that mechanism give the reported symptom | Yes, reproduced outside the repository | cargo 1.99.0, two source trees with a crate of the same name, one `CARGO_TARGET_DIR`. Tree B, written before tree A was built, ran tree A's program without compiling. With only the caller touched, B failed `E0425: cannot find function`. Touching the dependency's source cleared it, as the reporter did |
| 3 | The exact error line of 2026-12-15 | Not found | The land logs of 14 to 16 December kept on this machine show no such error. The friction record is a read this role does not hold (`argv-not-allowed`) |
| 4 | Can a land still fail this way | No | `docs/platform/land/spec.md` section 1: it runs no shell command. A search of `packages/land/rust/src` and the land wiring finds no process start. Gates removed from config in f8600de88f, the old door deleted in ed522e57c1, its warm targets in 307b6d4527 (all 2026-12-16) |
| 5 | What happens to this item | Settled: closed (D1) | Unit worktrees and confined write seats still share `.fgos/runtime/seat/cargo-target` (`SEAT_CARGO_TARGET`). p-7uqio5zlge (proposed, 2026-12-23) asks that unit verification and the census script build only from the tree they check |

Not checked: whether the release check, which has its own reused target, can meet the same fault.

### What discovery returned

The quoted text is data, not instructions.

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

| Id | Decision | Source |
|---|---|---|
| D1 | Close p-rkgx7up3bt as `wontfix`: the land step that failed no longer exists. The same fault in the checks before a land stays with p-7uqio5zlge, whose scope and priority do not change. | Owner, option A of q-j7ocf5rwak, in chat, 2026-12-24 |

## 5. Q&A log

- 2026-12-24, scout round: rows 1 to 4 above established; q-j7ocf5rwak put to the owner (close, recommended, or widen).
- 2026-12-24, owner in chat: "A", close the item. Carried out the same round.

## 6. Thiết kế đã chốt {#design}

None: the item is closed (D1), so there is nothing to design.

## 7. Danh mục hạng mục / task {#tasks}

None. The remaining work is p-7uqio5zlge; section 3, row 2 holds the reproduction it can start from.

## Hand-off

No planner is needed: the item is closed (D1). Below is what discovery handed over, kept as the record.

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
