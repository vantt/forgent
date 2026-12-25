---
id: ds-pi6joiklh3
title: "Discovery: The head-session and rotation use cases landed in Node and should move to Rust (session-host, priority medium; source: owner 2026-11-18, new code goes to Rust when it can)"
status: settled
source:
  - p-kkkgpg6dzc
created: 2026-12-24
case: wf-run-1798115956664-01d7cdb3
---

# Discovery: The head-session and rotation use cases landed in Node and should move to Rust (session-host, priority medium; source: owner 2026-11-18, new code goes to Rust when it can)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The precondition is met and the work is delivered. The seven named Node files are no longer tracked; the head use cases run in Rust (apps/fgos/src/wiring/head_session/, rotation rules and handoff writer in packages/session-host/rust, request socket in packages/run-supervisor/rust); session start launches through the Rust session-attempt path. The verb is now `fgos session start|rotate`, not `fgos head start|rotate`. What is left is closing the backlog row against the plan that delivered it.

## 4. Quyết định đã chốt

**D1**

> D-ADR0090 (2026-12-14) places the start/stop/list/rotate use cases in host wiring (apps/fgos/src/wiring/head_session/) and the pure rules and rotation writer in the Session Host crate; this supersedes the item's wording that all of them live in the crate.

**D2**

> `fgos head` was renamed to `fgos session` (dbd26eae6) with no alias; the item's `fgos head start|rotate` means `fgos session start|rotate`.

**D3**

> Do not plan a second port. Close the row the normal way: a done plan that cites p-kkkgpg6dzc under `source` (a search of plans/261124-1026-harden-next-round/plan.md found no mention of the row id).

## Hand-off

**Outcome (the item as written)**

> The head-session and rotation use cases landed in Node and should move to Rust (session-host, priority medium; source: owner 2026-11-18, new code goes to Rust when it can)
> 
> 
> # Why
> 
> `src/session-host/head-start.mjs`, `head-request.mjs`, `head-request-client.mjs`, `head-grants.mjs`, `src/session-rotation/rotate.mjs`, `handoff-store.mjs` and `src/runner/dispatch/session-attempt.mjs` are Node because they call the Node seat door (`prepareAttemptSeat` in `assignment-runner.mjs`) and the bind door.
> 
> # Done when
> 
> Once the seat door is reachable from Rust, these use cases live in the Session Host crate behind the same contracts (`head-request.v1.json`, the session envelope, the handoff record), the Node files and their tests are retired in the same change, and `fgos head start|rotate` route natively.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> test -z "$(git ls-files src/session-host src/session-rotation src/runner/dispatch/session-attempt.mjs)" && cargo test -p fgos --test all head_session && cargo test -p fgos-session-host -p fgos-run-supervisor

**Evidence**

> plans/backlog/p-kkkgpg6dzc-the-head-session-and-rotation-use-cases-landed.md:18 - done-when: use cases in Rust behind the same contracts, Node files and tests retired, start|rotate routed natively
> plans/261124-1026-harden-next-round/plan.md:4 - status: done
> plans/261124-1026-harden-next-round/plan.md:185 - phase 1f, head start, stop and list native: done
> plans/261124-1026-harden-next-round/plan.md:186 - phase 1g, rotation native and the run-supervisor Node bridge removed: done
> docs/platform/session-host/spec.md:249 - D-ADR0090: the host answers every head verb itself
> docs/platform/session-host/spec.md:158 - `fgos session start|rotate` are the owner's verbs; `fgos head` left no alias; head-request.v1.json keeps its name
> apps/fgos/src/wiring/head_session/start.rs:1 - session start, ported from head-start.mjs
> apps/fgos/src/wiring/head_session/start.rs:1112 - launches through the Rust unit_run_host session_attempt
> apps/fgos/src/wiring/head_session/rotate.rs:162 - request_rotation in Rust
> apps/fgos/src/main.rs:287 - the host runs the rotation executor itself
> apps/fgos/src/wiring/unit_run_host/session_attempt.rs:2 - Rust replacement of the retired session-attempt.mjs
> packages/session-host/rust/src/rotation/handoff_writer.rs:5 - handoff record written in Rust under rotation-files.v1.json
> packages/host-runtime/contracts/command-routes.json:1493 - rotate route declared (start at line 1508)
> packages/run-supervisor/contracts/head-request.v1.json - contract kept

Source: p-kkkgpg6dzc

discussion: settled
