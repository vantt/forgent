---
id: ds-rs6h6limxv
title: "Discovery: `fgos session start shaper --name <topic>` refuses a new topic with `discussion-not-found`; the shaper start must create the discussion stub instead (session-host, priority medium; source: owner decision via Miu, 2026-11-21)"
status: settled
source:
  - p-ucnc6j52qk
created: 2026-12-24
case: wf-run-1798118082200-e88f3e3e
---

# Discovery: `fgos session start shaper --name <topic>` refuses a new topic with `discussion-not-found`; the shaper start must create the discussion stub instead (session-host, priority medium; source: owner decision via Miu, 2026-11-21)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The behaviour is still missing. task_of_head passes discussion-not-found straight through for a shaper, before the discussion worktree is made. The owner decided that the shaper start (or first round) creates the stub, planners and leads keep refusing, and there is no new grant. The row's note that a discussion id has no mint kind is stale: the kind now exists. Three constraints for planning: the stub must not end up where later lookups miss it, shortened tagged names of long directories must not create duplicate discussions, and the named test file head-start.test.mjs was not found among tracked files.

## 4. Quyết định đã chốt

**D1**

> The start door creates the stub only for persona shaper when resolution answers discussion-not-found; row-not-shapeable, task-ambiguous, planner and lead refusals stay.

**D2**

> The stub lives at plans/discussions/<ds-id>-<name key>/DISCUSSION.md with an id minted as kind discussion, a neutral title, status open, source [] and created, plus the 652e7793d body; the shaper then names the source row, as fgos-shaping step 2 already says, before it lands.

**D3**

> Planning choice (recommended): write the stub in the shaper's discussion worktree, never dirty the main checkout, and make name lookup also find an unlanded discussion/<dir> branch so a restart or rotation does not mint a second stub.

**D4**

> A tagged head name of a long directory must resolve or keep refusing, never create a stub (rows p-elpp5kv3nx and p-zaqnc42oyy, both proposed; resolve_discussion has no tag rule).

**D5**

> The owning test goes in the Rust tests of the start door or of head_relay, in place of head-start.test.mjs.

## Hand-off

**Outcome (the item as written)**

> `fgos session start shaper --name <topic>` refuses a new topic with `discussion-not-found`; the shaper start must create the discussion stub instead (session-host, priority medium; source: owner decision via Miu, 2026-11-21)
> 
> 
> # Why
> 
> The task-binding fix (plan 261120-1547) made a shaper name bind to an existing discussion directory, so a brand-new topic is refused before launch. The secretary cannot write under docs/discussions, so every new topic needs a hand-made stub (the supervisor made one for workflow-engine, 652e7793d). Owner decision: the shaper start, or the shaper on its first round, creates the stub; the secretary gets no write grant for it.
> 
> # Done when
> 
> The BIND rule for shaper names creates the stub through the existing start door when no discussion directory exists (the stub shape of 652e7793d: `discussion: open`, a neutral title, an empty §2), instead of refusing; planners and leads keep refusing an unbound name. No new mechanism and no secretary grant. An owning test in head-start.test.mjs starts a shaper for a new topic and finds the stub.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.
> 
> Seen again 2026-12-04 (owner asked for it to join the stabilizer plan, ds-mqxkeqf44j): opening the shaper for p-4pvvm7mrig was refused discussion-not-found. The hand-made stub then failed its first land (land-backlog-index-failed, missing required key id), because the required front matter (id, title, status, source, created) is written nowhere the secretary could find, and a discussion id has no mint kind. The stub this row creates must therefore carry valid front matter with a minted id; the file is no longer docs/discussions but plans/discussions. Place with the stabilizer plan.

**Verify command**

> cargo test -p fgos

**Evidence**

> apps/fgos/src/wiring/head_relay.rs:1215-1239 - only a planner gets a fallback on discussion-not-found; a shaper gets the error
> apps/fgos/src/wiring/head_relay.rs:1391-1399 - zero matching directories refuses discussion-not-found
> apps/fgos/src/wiring/head_relay.rs:1450-1461 - without a discussion/ branch, lookup reads only the main checkout's plans/discussions
> apps/fgos/src/wiring/head_session/start.rs:499-533 - the task is resolved first, then the shaper worktree on discussion/<dir>
> apps/fgos/src/wiring/portfolio.rs:419-464 - id, title, status, source (a sequence) and created are required
> apps/fgos/src/wiring/portfolio.rs:1266-1279 - a new discussion file that cites no backlog row is a check error
> packages/identity/rust/src/mint.rs:75 - mint kind discussion exists
> apps/fgos/src/wiring/head_relay.rs:1072-1089 - the tagged long-name rule is in resolve_plan
> core/skills/fgos-shaping/SKILL.md:115-116 - the shaper opens and links the source row of a new discussion
> plans/261125-1557-shaper-worktree/plan.md:155 - stub creation was left out of that plan's scope

Source: p-ucnc6j52qk

discussion: settled
