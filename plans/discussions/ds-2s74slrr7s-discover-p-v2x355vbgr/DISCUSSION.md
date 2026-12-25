---
id: ds-2s74slrr7s
title: "Discovery: decide and the seat binding disagree about gemini (dispatch, priority P2; source: plan 261128-0942 closing report, 2026-11-28)"
status: open
source:
  - p-v2x355vbgr
created: 2026-12-24
case: wf-run-1798118414180-c046de1f
---

# Discovery: decide and the seat binding disagree about gemini (dispatch, priority P2; source: plan 261128-0942 closing report, 2026-11-28)

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item rests on an observation that was never written down. Today `decide --for execute` answers executor gemini, whose two invocations both launch the agy CLI. A head binds capability `execute` with its persona, and every configured persona prefers claude, so reading the code and config shows no head launching gemini. `decide --for code:implement` answers claude while other coding rows list gemini first, but that order is a recorded owner decision (q-ndntnkx57f), not a fault. A structural difference does exist: decide binds a headless session and a head binds a pane session. No evidence ties it to the report.

**Open: the missing point**

> Which exact `decide` call and answer was compared with which seat-binding entry for gemini (selector, persona or head, date, the CLI actually launched), and therefore which side should change. If the observation cannot be recovered, the owner of the row must choose between closing it as not reproducible (executor id `gemini` launching CLI `agy` is the declared design) and restating it as a concrete requirement, for example that decide reports the invocation and CLI a pane-launched seat would get.

**Evidence**

> plans/261128-0942-session-type-submits-enter/reports/closing.md:49 - debt item 10 states the mismatch and asks for both values side by side; neither value is recorded there
> plans/backlog/p-v2x355vbgr-dispatch-decide-and-seat-binding-disagree-about-gemini.md:14 - the row repeats the claim without the decide answer or the seat-binding entry
> docs/history/backlog-execution-reconciliation/RECONCILIATION.md:1277 - verdict open; no values recorded since
> live run at 7f81765ee8: `fgos dispatch decide --for execute --json` - executorId gemini, out-of-process
> live run at 7f81765ee8: `fgos dispatch decide gemini --json` - out-of-process with no executorId and no CLI or invocation in the answer
> live run at 7f81765ee8: `fgos dispatch decide --for code:implement --json` - executorId claude
> .fgos/config.yaml:51 - claude is first for code:implement by owner answer q-ndntnkx57f (2026-12-04)
> core/config-standard/runner.yaml:213 - executor gemini has invocations agy-herdr-bwrap and agy-cli-bwrap, both with command agy
> apps/fgos/src/wiring/head_session/start.rs:1037 - a head binds capability execute with its persona and a pane session (headless false, herdrPresent true)
> packages/execution/rust/src/decide.rs:214 - decide binds its seat with headless true and no persona
> .fgos/config.yaml:234 - supervisor, and likewise lead, shaper and planner, prefer claude/claude-herdr-bypass-bwrap
> core/config-standard/runner.yaml:530 - the secretary persona prefers claude/claude-herdr-bypass-bwrap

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

> Which exact `decide` call and answer was compared with which seat-binding entry for gemini (selector, persona or head, date, the CLI actually launched), and therefore which side should change. If the observation cannot be recovered, the owner of the row must choose between closing it as not reproducible (executor id `gemini` launching CLI `agy` is the declared design) and restating it as a concrete requirement, for example that decide reports the invocation and CLI a pane-launched seat would get.

Source: p-v2x355vbgr
