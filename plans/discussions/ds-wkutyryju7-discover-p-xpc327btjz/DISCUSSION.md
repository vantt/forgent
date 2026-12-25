---
id: ds-wkutyryju7
title: "Discovery: The Work arms and the Work REST and MCP argv still hold their own logic in `bin/fgos.mjs` (Host surface, priority low, left by decision 78)"
status: settled
source:
  - p-xpc327btjz
created: 2026-12-24
case: wf-run-1798151733608-be9d10f2
---

# Discovery: The Work arms and the Work REST and MCP argv still hold their own logic in `bin/fgos.mjs` (Host surface, priority low, left by decision 78)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> There is nothing to build. The row asks for the Work verbs to become use cases, but D-ADR0093 (2026-12-15) answered decision 78 with 'delete, port none'. bin/fgos.mjs and src/verbs/state/edit.mjs no longer exist, the host route table has no return, take, pick, add, submit, ask, answer, cleanup or goal verb, and the gateway REST and MCP calls read for this judgment go to native verbs. The 'Done when' cannot be met as written; the secretary should close the row as superseded by D-ADR0093 (not as delivered through a new plan).

## 4. Quyết định đã chốt

**D1**

> D-ADR0093: decision 78 is delete Work; the old store, its status machine and its verbs are deleted, not ported.

## Hand-off

**Outcome (the item as written)**

> The Work arms and the Work REST and MCP argv still hold their own logic in `bin/fgos.mjs` (Host surface, priority low, left by decision 78)
> 
> 
> # Why
> 
> The Work verbs `return` (two near-copy branches), `take`, `pick`, `add`/`submit`, `ask`/`answer`, `cleanup` and `goal` decide inside their arms, and `src/verbs/state/edit.mjs:41,48` still carries a node hint. Found at the T9 close; Work is opened by its own council after T9.
> 
> # Done when
> 
> Each Work verb is a use case that the arm calls with one argument object, `return` has one settle path, and a unit proof owns each.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> test ! -e bin/fgos.mjs && test ! -e src/verbs/state/edit.mjs

**Evidence**

> docs/platform/work-state/spec.md:1399-1413 - D-ADR0093 lists add, submit, ask, answer, cleanup, take, pick and return among the verbs deleted, not ported
> plans/261124-1026-harden-next-round/phase-05d-runner-engine-and-take-pick.md:48 - take, pick, return and unclaim deleted, which removes both return branches
> plans/261124-1026-harden-next-round/phase-05g-intake-verbs-deleted.md:5 - add and submit arms deleted, with the gateway POST /v1/work and MCP submit_work
> plans/261124-1026-harden-next-round/phase-05h-work-lifecycle-verbs-deleted.md:47 - ask, answer and cleanup deleted
> packages/host-runtime/contracts/command-routes.json:1-1984 - no top-level route for any verb the row names; goal reads are 'backlog query goal'
> apps/fgos-gateway/src/gateway.rs:800-811 - the Work-facing REST routes are questions, ready, rollup, graph and scheduling records; session routes only refuse
> apps/fgos-gateway/src/gateway.rs:662-689 - ready, rollup, graph and scheduling records call backlog query and supervisor records
> apps/fgos-gateway/src/mcp.rs:257-270 - the MCP bound functions ready_work, rollup and graph call backlog query
> git 84d165f7ae - bin/fgos.mjs deleted; git ls-files src bin returns nothing at HEAD 909751ed28
> git 0cc9002e66 - src/verbs/state/edit.mjs deleted

Source: p-xpc327btjz

discussion: settled
