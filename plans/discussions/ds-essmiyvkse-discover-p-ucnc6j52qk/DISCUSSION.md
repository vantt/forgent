---
id: ds-essmiyvkse
title: "Discovery: `fgos session start shaper --name <topic>` refuses a new topic with `discussion-not-found`; the shaper start must create the discussion stub instead (session-host, priority medium; source: owner decision via Miu, 2026-11-21)"
status: settled
source:
  - p-ucnc6j52qk
created: 2026-12-24
case: wf-run-1798117794029-506f4a3c
---

# Discovery: `fgos session start shaper --name <topic>` refuses a new topic with `discussion-not-found`; the shaper start must create the discussion stub instead (session-host, priority medium; source: owner decision via Miu, 2026-11-21)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The request can be planned. When `session start shaper --name <topic>` matches no discussion, the start itself creates a schema-valid stub under plans/discussions and then continues with the existing worktree step. Planner and lead refusals stay. Three details in the row are out of date: the path is plans/discussions (not docs/discussions), head-start.test.mjs is not in the tree (the proof belongs in the Rust head_session tests), and a `discussion` mint kind now exists. A later start must also find the stub, and a shortened name of an existing discussion must not create a new one.

## 4. Quyết định đã chốt

**D1**

> The stub is created by the start door. The owner allowed 'the start or the first round' and the item's Done when picks the start. Only a shaper gets it; planner and lead still refuse, and the secretary gets no write grant.

**D2**

> Create it in the start flow, not in task_of_head, which is also used as a lookup by claims_item and rotation.

**D3**

> Stub front matter follows discussion.schema.v1.json: id minted with the existing `discussion` kind, neutral title from the topic, status open, source [] (the shaper names the source row before its first round), created. Section 2 is empty and the directory is <ds-id>-<topic>.

**D4**

> Recommended for planning, not an owner decision: land the one stub path on trunk, as item_discovery already does. Name lookup reads the main checkout, so a stub that exists only on the discussion branch would be refused or minted again on the next start.

**D5**

> Keep these refused: an ambiguous name, a p-<id> row name (row-not-shapeable), a name that carries a ds- id, and a shortened head name of an existing long directory (see p-zaqnc42oyy and p-elpp5kv3nx).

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

> cargo test -p fgos head_session

**Evidence**

> apps/fgos/src/wiring/head_relay.rs:1340 - resolve_discussion refuses discussion-not-found when no directory matches, and row-not-shapeable for a shaper named p-<id>
> apps/fgos/src/wiring/head_relay.rs:1424 - discussion_of_head lists directories from the main checkout unless the branch is discussion/<dir>
> apps/fgos/src/wiring/head_session/start.rs:530 - the shaper start makes the discussion/<dir> worktree from trunk only after the task is bound
> apps/fgos/src/wiring/item_discovery.rs:829 - write_discussion writes a DISCUSSION.md with schema front matter and lands that one path
> packages/identity/rust/src/mint.rs:86 - `discussion` is a registered random mint kind
> packages/work-item/contracts/discussion.schema.v1.json:6 - required fields are id, title, status, source, created
> plans/261125-1557-shaper-worktree/plan.md:155 - stub creation for a new topic was left to p-ucnc6j52qk
> core/skills/fgos-secretary/SKILL.md:82 - the secretary already runs `session start shaper --name <slug>` for a new topic and then mails the row id
> packages/session-host/contracts/head-session-refusals.v1.json:15 - a contract case expects a shaper with no discussion to be refused and may have to change

Source: p-ucnc6j52qk

discussion: settled
