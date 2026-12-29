---
id: ds-gffnigchus
title: "Discovery: decide and the seat binding disagree about gemini (dispatch, priority P2; source: plan 261128-0942 closing report, 2026-11-28)"
status: paused
source:
  - p-v2x355vbgr
created: 2026-12-24
case: wf-run-1798118240508-046d78d0
---

# Discovery: decide and the seat binding disagree about gemini (dispatch, priority P2; source: plan 261128-0942 closing report, 2026-11-28)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Today `fgos dispatch decide --for execute` answers executorId gemini, a head seat also binds capability execute, and both gemini invocations run `agy`. decide answers no invocation or CLI, binds headless and passes no persona, while head start binds with a persona in a pane. A persona pinned to claude can therefore launch claude where decide says gemini, but nothing shows this is the reported case.

**Open: the missing point**

> Which exact decide call (selector and answer) and which seat-binding entry (persona, executor, invocation, command) disagreed on 2026-11-28, and whether it still reproduces. It follows from that whether the fix is a config pin or decide must take a persona and name the invocation/CLI, which would change its output contract. The source report only asks for the two to be recorded and records neither.

**Evidence**

> plans/261128-0942-session-type-submits-enter/reports/closing.md:49 - debt item 10 states the mismatch and asks for both answers to be recorded; it records neither
> plans/backlog/p-v2x355vbgr-dispatch-decide-and-seat-binding-disagree-about-gemini.md:14 - the row repeats that request and holds no decide answer or binding entry
> apps/fgos/src/wiring/head_session/start.rs:1039 - a head binds capability execute with its persona as producer
> apps/fgos/src/wiring/head_session/start.rs:1043 - the head session is headless false, herdrPresent true
> packages/execution/rust/src/decide.rs:213 - decide's Work seat binds headless true, and its ask at :200-207 carries no persona
> core/config-standard/runner.yaml:219 - gemini invocation agy-herdr-bwrap runs command agy (line 224); agy-cli-bwrap also runs agy (line 250)
> .fgos/config.yaml:30 - capability execute prefers gemini first
> .fgos/config.yaml:237 - persona supervisor is pinned to claude; lead, shaper and planner likewise (lines 246, 255, 264)
> core/config-standard/runner.yaml:530 - persona secretary is pinned to claude in the standard catalog
> command `fgos dispatch decide --for execute --json` on 2026-12-24 - mechanism out-of-process, executorId gemini, no invocation or CLI field
> command `fgos dispatch decide gemini --json` on 2026-12-24 - mechanism out-of-process, no executorId field

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> decide and the seat binding disagree about gemini (dispatch, priority P2; source: plan 261128-0942 closing report, 2026-11-28)
> 
> 
> # Why
> 
> The executor that fgos dispatch decide answers does not match the CLI that the head's seat binding launches for gemini. The supervisor reported it during the plan. The row must record the exact decide answer and the seat-binding entry side by side.
> 
> # Done when
> 
> decide and the seat binding name the same executor and CLI for gemini, with one proof.
> 
> # Notes
> 
> Source: plans/261128-0942-session-type-submits-enter/reports/closing.md, debt item 10. It blocked no criterion of that plan.

**Open point**

> Which exact decide call (selector and answer) and which seat-binding entry (persona, executor, invocation, command) disagreed on 2026-11-28, and whether it still reproduces. It follows from that whether the fix is a config pin or decide must take a persona and name the invocation/CLI, which would change its output contract. The source report only asks for the two to be recorded and records neither.

Source: p-v2x355vbgr
