---
id: p-by4qglvlfb
title: A settled discussion is recorded under its short id but session start planner looks it up by directory name, so its planner is refused discussion-not-settled
status: done
statusC: done
priority: P2
area: supervision
workType: task
goal: p-ocrjfkbirz
ceiling: execute
created: 2026-12-20
createdBy: agent:claude-gbuq@fg-server
---

# Why

On 2026-12-20 `fgos session start planner --name ds-h3mryszto4` was refused `discussion-not-settled` although the file on main says `status: settled` and `discussion: settled`, and `fgos backlog show discussion:ds-h3mryszto4` answered settled. The work-item record holds the status under the short address `discussion:ds-h3mryszto4`, while the start door claims under the directory name (`discussion:ds-h3mryszto4-backlog-meaning-graph`), so `claim_planner_on_record` (packages/supervision/rust/src/portfolio.rs, `facts.status` read by address) finds no status and refuses. `fgos internal claim-planner --discussion ds-h3mryszto4` (short id) claimed it. Discussions settled under the long address (ds-paus4buons-goal-chain-themes-and-goals) start without trouble. So a discussion a shaper settles by short id never gets a planner, and nothing names the cause.

# Done when

A discussion whose status was recorded under either its short id or its directory name starts a planner through `fgos session start planner`, and one owning proof in packages/supervision/rust/tests shows both addresses reach the same record. The refusal for a status that is truly not settled keeps its code. Either the shaper's settle step and the claim door use one address form, or the door resolves one form to the other; the plan names which and moves every caller (L10).

# Notes

Worked around on 2026-12-20 by recording the status again under the long address: `fgos backlog set discussion:ds-h3mryszto4-backlog-meaning-graph --status settled`; the short-address record is still there, so two records now describe one discussion. Source of the address: apps/fgos/src/wiring/supervision.rs `claim_planner` builds `discussion:{item}` from the --discussion argument, and head_session/start.rs passes the directory name. Not yet checked: which shaper step wrote the short address, and whether other settled discussions have the same split.
