---
id: p-ucnc6j52qk
title: "`fgos session start shaper --name <topic>` refuses a new topic with `discussion-not-found`; the shaper start must create the discussion stub instead (session-host, priority medium; source: owner decision via Miu, 2026-11-21)"
status: proposed
priority: P2
area: session-host
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-11-21
---

# Why

The task-binding fix (plan 261120-1547) made a shaper name bind to an existing discussion directory, so a brand-new topic is refused before launch. The secretary cannot write under docs/discussions, so every new topic needs a hand-made stub (the supervisor made one for workflow-engine, 652e7793d). Owner decision: the shaper start, or the shaper on its first round, creates the stub; the secretary gets no write grant for it.

# Done when

The BIND rule for shaper names creates the stub through the existing start door when no discussion directory exists (the stub shape of 652e7793d: `discussion: open`, a neutral title, an empty §2), instead of refusing; planners and leads keep refusing an unbound name. No new mechanism and no secretary grant. An owning test in head-start.test.mjs starts a shaper for a new topic and finds the stub.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Seen again 2026-12-04 (owner asked for it to join the stabilizer plan, ds-mqxkeqf44j): opening the shaper for p-4pvvm7mrig was refused discussion-not-found. The hand-made stub then failed its first land (land-backlog-index-failed, missing required key id), because the required front matter (id, title, status, source, created) is written nowhere the secretary could find, and a discussion id has no mint kind. The stub this row creates must therefore carry valid front matter with a minted id; the file is no longer docs/discussions but plans/discussions. Place with the stabilizer plan.
