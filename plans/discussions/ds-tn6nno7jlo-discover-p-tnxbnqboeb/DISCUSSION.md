---
id: ds-tn6nno7jlo
title: "Discovery: The gateway's caller record is not durable for most verbs (Work later)"
status: open
source:
  - p-tnxbnqboeb
created: 2026-12-24
case: wf-run-1798150941124-e353f95c
---

# Discovery: The gateway's caller record is not durable for most verbs (Work later)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The row's Done-when cannot be carried out as written. The Work verbs it names and their gateway routes were removed, and the only state-changing gateway route left that runs a verb (POST /v1/questions/{id}/answer) already stores the caller as `via: gateway:<caller>`. The MCP bindings only read, and the session routes refuse without running a verb.

**Open: the missing point**

> Owner pick: (a, recommended) close the row as superseded, since no current gateway write loses its caller; or (b) keep it, restated as 'every future state-changing gateway route records the caller' and tied to the gateway rebuild in ds-64l3h22msc. tier-9-surface/plan.md records this close-or-keep choice as the owner's, and no decision on it was found in the files checked.

**Evidence**

> apps/fgos-gateway/src/gateway.rs:800-811 - the authenticated routes: the only POST that runs a verb is /questions/{id}/answer; POST/DELETE /sessions answer a retired-verb refusal
> apps/fgos-gateway/src/gateway.rs:644-656 - the answer handler passes --source gateway:<caller> to `fgos questions answer`
> packages/questions/rust/src/usecase.rs:436 and :479-483 - an agent caller is refused on a gateway source, and an accepted answer stores the source as `via`
> apps/fgos-gateway/src/mcp.rs:255-269 - the bound functions are ready_work, rollup and graph, all `backlog query` reads
> git 0cc9002e66 - 'delete move, edit, retrospective and cleanup with their gateway routes'; see also 4b667b497c (approve) and 471aa547aa (add, submit, discover, plan)
> bin/fgos.mjs, which the row cites, no longer exists in the checkout
> docs/platform/work-state/spec.md:17 - the Work store and its verbs are frozen as history (D-ADR0082 section 6)
> plans/261204-0915-tier-9-surface/plan.md:188 - 'close as superseded or keep for the Work batch is an owner pick'
> plans/discussions/ds-64l3h22msc-gateway-cluster/DISCUSSION.md:4 and :85 - the gateway discussion is still open and notes there is no door or row for the caller record

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> The gateway's caller record is not durable for most verbs (Work later)
> 
> 
> # Why
> 
> Owner decision 81 Q2 wants every gateway request to record its caller. Only `ask`, `answer` and `decision` accept `--source` in `bin/fgos.mjs`; every other verb refuses an unknown flag, so `submit`, `move`, `approve`, `reject`, `take`, `return`, `edit` and the session verbs run with no caller stored. The gateway writes one stderr line per state-changing request and passes `--source gateway:<caller>` to `ask` and `answer`.
> 
> # Done when
> 
> One optional caller field shared by every state-changing verb, set by the gateway from the same caller identity, with one test in the Work verb suite; waits for the Work batch (decision 78)
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Open point**

> Owner pick: (a, recommended) close the row as superseded, since no current gateway write loses its caller; or (b) keep it, restated as 'every future state-changing gateway route records the caller' and tied to the gateway rebuild in ds-64l3h22msc. tier-9-surface/plan.md records this close-or-keep choice as the owner's, and no decision on it was found in the files checked.

Source: p-tnxbnqboeb
