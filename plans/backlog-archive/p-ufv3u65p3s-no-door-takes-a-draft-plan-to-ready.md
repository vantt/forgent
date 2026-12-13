---
id: p-ufv3u65p3s
title: "No door takes an existing draft plan to ready: a planner head binds only to a discussion, so the supervisor cannot act on an order to push drafts (supervision, priority P1; source: head:supervisor-forgent, help event e68bd7baa379cb01, 2026-11-29)"
status: done
priority: P1
area: session-host
created: 2026-11-29
---

# Why

On 2026-11-29 the help queue asked the supervisor to pick the highest-impact draft plans and start their validation or planner toward ready (owner order: drafts by impact, then the November backlog). `fgos session start planner --name <n>` binds the name to a discussion directory only (`discussionOfHead` in `src/session-host/head-plan.mjs`); a plan head name answers `discussion-not-found`. The supervisor skill also forbids a second planner on a discussion a plan already names as source. So the draft plans have no path to `ready` except a new shaper discussion opened by the secretary, and an order to work drafts cannot be carried out by the supervisor.

# Done when

One door starts the head that validates an existing draft plan and lands it as `ready` (or withdrawn), bound to the plan directory by name, and the supervisor's grant and skill name it. A test covers a planner (or validator) head bound to a draft plan.

# Notes

Evidence: `plans/reports/supervisor-261129-0242-wake-drain.md`.

Plan 261205-1653 (2026-12-07): landed in 8632d54eae; a planner head whose name matches no discussion binds to a draft plan of that name.
