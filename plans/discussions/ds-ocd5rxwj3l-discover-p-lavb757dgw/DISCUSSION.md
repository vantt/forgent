---
id: ds-ocd5rxwj3l
title: "Discovery: Run the live proof that a planner binds to a backlog row once a release carries claim-planner --row"
status: settled
source:
  - p-lavb757dgw
created: 2026-12-24
case: wf-run-1798142596298-e7ef8856
---

# Discovery: Run the live proof that a planner binds to a backlog row once a release carries claim-planner --row

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The row asks for one supervisor-run live proof and a report. The active release was built and activated long after 62c6635e1a, the supervisor may start a planner, and a row claim exists from after that activation. No recorded proof was found in the plan's reports directory.

## 4. Quyết định đã chốt

**D1**

> The supervisor runs the step: head permissions allow it `session start`, a lead has no such row.

**D2**

> 'planner and host on the row on origin' is now read from the claim ref refs/fgos/claims/discussion/<p-id> on origin (holder, host). No file is written or committed at claim time; row fields are rendered at a later checkpoint.

**D3**

> A row start answers with a ticket: read it with `fgos request result <ticket> --wait`, then see the `# Task` section with `fgos session read`.

**D4**

> After stopping the planner, release the claim with `fgos backlog claim discussion:<p-id> --release --reason ...` so the test row is not left held by a gone planner.

**D5**

> Pick a proposed row with a `Done when` heading that nothing holds and that may safely be taken for the duration of the proof.

**D6**

> The claim on p-hgjdvjh2ug is supporting evidence only and does not replace the recorded proof.

## Hand-off

**Outcome (the item as written)**

> Run the live proof that a planner binds to a backlog row once a release carries claim-planner --row
> 
> 
> # Why
> 
> The plan that binds a planner to a backlog row landed (62c6635e1a) and was proven by tests only. The active release predates it, so a lead may not start a planner. Source: plans/261205-2203-planner-binds-to-backlog-row/reports/lead-261206-0821-closing.md, event 7952440ddfae40f4. Requested by the lead of that plan through the supervisor.
> 
> # Done when
> 
> After a release that includes 62c6635e1a, the supervisor runs fgos session start planner --name p-<id> on a proposed row that has a Done when heading, sees # Task with the row path, sees planner and host on the row on origin, stops the planner, and records the result under plans/261205-2203-planner-binds-to-backlog-row/reports/.
> 
> # Notes
> 
> Opened at the supervisor's request, 2026-12-06.

**Verify command**

> grep -rl --exclude=lead-261206-0821-closing.md '# Task' plans/261205-2203-planner-binds-to-backlog-row/reports/

**Evidence**

> plans/261205-2203-planner-binds-to-backlog-row/reports/lead-261206-0821-closing.md:21 - live proof not run because the then-active release predated phase 2; handed to the supervisor
> .fgos/installation/activation.json:7 - release sha256:af1243ee... activated 2026-12-24T12:17:11Z from a local build; that it contains 62c6635e1a (2026-12-06) is inferred from the dates and the later claim, not read from the release
> packages/session-host/contracts/head-permissions.v1.json:126 - supervisor `session start` is allow; lead rules (lines 55-75) have none
> apps/fgos/src/wiring/supervision.rs:1728 - claim-planner takes --row; record claim plus claim ref, no file written, nothing committed
> apps/fgos/src/wiring/head_relay.rs:1249 - a planner named p-<id> binds to plans/backlog/<id>-*.md
> packages/supervision/rust/src/portfolio.rs:703 - a row is a planner input when its status is proposed and its body has a Done when heading
> docs/platform/session-host/spec.md:112 - a planner claiming a row starts as a ticket
> docs/platform/session-host/spec.md:225 - the opening carries `# Task` with the exact path
> refs/fgos/claims/discussion/p-hgjdvjh2ug - holder head:planner-p-hgjdvjh2ug with a host, at 2026-12-24T15:03:40Z, after the activation

Source: p-lavb757dgw

discussion: settled
