---
id: ds-yvj4jjejzz
title: "Discovery: Rerun the live head-mail suite when every head is idle (mailbox, test; source: lead of plan 261125-2313, 2026-11-26)"
status: settled
source:
  - p-6rkfzc5n6i
created: 2026-12-24
case: wf-run-1798131639331-371570d2
---

# Discovery: Rerun the live head-mail suite when every head is idle (mailbox, test; source: lead of plan 261125-2313, 2026-11-26)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The task is a live measurement with a written Done-when and an existing suite that has all four cases; no product decision is open. It must run unconfined on the host in a supervisor-held quiet window with idle heads and FGOS_LIVE_HEADS_REMOTE_PEER set to a session on a second machine. These are run-time preconditions, not ambiguity. A green exit alone is not proof, because missing personas, CLIs or recipients are skipped rather than failed.

## 4. Quyết định đã chốt

**D1**

> Run the existing suite test/live/mailbox-heads.live.mjs; do not build a new one. Change it only if a run shows a suite defect.

**D2**

> A skipped case, a by-name skip or a manual focus check counts as not proven, so the verify command rejects them.

**D3**

> The supervisor holds the quiet window; an unmet precondition leaves the row open and is not a pass.

**D4**

> Set FGOS_LIVE_HEADS_REMOTE_PEER before running verify, and do the manual read on the second machine described in the integration report.

**D5**

> The suite covers five personas (secretary, supervisor, lead, planner, shaper) with one sender per persona; the coach persona is not in it.

## Hand-off

**Outcome (the item as written)**

> Rerun the live head-mail suite when every head is idle (mailbox, test; source: lead of plan 261125-2313, 2026-11-26)
> 
> 
> # Why
> 
> Plan 261125-2313 landed its phase 7 (036aa75d1), but its integration report records criterion 8 as not run to completion: on 2026-11-26 every head on the machine was working, so the four live runs proved the herdr pane-address fix, one real send from inside the cage and the draft erase, and did not prove all four send paths, the wake bound per persona, the half-typed composer gate (no idle recipient), the remote case (no second machine) or `npm test` on a machine whose HOME is writable. Evidence: `plans/261125-2313-head-communication-agent-to-agent/reports/integration.md`.
> 
> # Done when
> 
> At a quiet time, with idle claude, codex and agy heads of each persona, `FGOS_LIVE_HEADS=1 node --test test/live/mailbox-heads.live.mjs` (plus `FGOS_LIVE_HEADS_REMOTE_PEER` for a second machine) passes every persona send and read, each drained-CLI idle wake within the bound with focus unchanged, the half-typed composer refusal and the remote-recorded case, and `npm test` passes on a writable HOME. This closes the remainder of p-rchuoa2v3k, p-ia2v33b54u and p-bifjfd5rix.
> 
> # Notes
> 
> Proposed by the lead of plan 261125-2313 at the owner's request; landed by the supervisor. Run it only when no head is busy, or the idle-wake and composer cases have no recipient.

**Verify command**

> out=$(FGOS_LIVE_HEADS=1 node --test --test-reporter=tap test/live/mailbox-heads.live.mjs) && printf '%s\n' "$out" | grep -qx '# skipped 0' && ! printf '%s\n' "$out" | grep -Eq 'skipped by name|: skipped|manual check' && npm test

**Evidence**

> test/live/mailbox-heads.live.mjs:411 - cases for persona send and read, drained-CLI idle wake (line 462), half-typed composer (line 537) and cross-machine remote-recorded (line 604)
> test/live/mailbox-heads.live.mjs:421 - a persona with no live head is only a diagnostic; the case still passes if another pair was tested
> plans/261125-2313-head-communication-agent-to-agent/reports/integration.md:59 - criterion 8 not run to completion; no live case passed because every head was busy
> plans/261208-1153-p2-small-faults-group3/reports/mailbox-measure.md:23 - the 2026-12-08 pass did not run the suite for lack of a supervisor-held quiet window
> plans/261208-1153-p2-small-faults-group3/reports/closing.md:95 - hands the run to the host: quiet window, the suite command, a remote peer if a second machine is up
> docs/platform/identity/spec.md:59 - a second machine checking out this repo has been in use; its current reachability was not checked
> packages/session-host/contracts/head-permissions.v1.json:103 - a coach persona exists that the suite's PERSONAS list (test/live/mailbox-heads.live.mjs:63) omits

Source: p-6rkfzc5n6i

discussion: settled
