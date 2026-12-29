---
id: p-ucomzh3ugx
title: A blocked unit run that is resumed can end seat-continuity-unavailable, so the work already done in it cannot be continued
status: done
statusC: done
area: run-supervisor
workType: bug
ceiling: execute
created: 2026-12-29
createdBy: agent:claude-o66y@fg-server2
---

# Why

Incident, fg-server2, 2026-12-29, plan 261228-2356-shaper-self-serve-and-intent-router. Two units ended blocked because their generated reviewer briefs were wrong. The lead could not send the answer (request socket refuses run --resume, p-uakc3mczcz), so the supervisor opened owner question q-mfozv2bxtu (08:43) and the two 'fgos run --resume <unit> --reason' commands were run from an ordinary terminal. Both recorded the answer and then ended policy-refusal with seat-continuity-unavailable. (1) unit-run-1798502095004-aa251948, settled 08:58: red-team round 2, adhoc-fix-one-finding-on-phase-1-committed-as-548c/red-team, 'the executor, model and effort this seat kept (openai gpt-6.1-sol) are no longer available'. (2) unit-run-1798506115836-add5ed01, settled 09:06: producer round 2, adhoc-finish-the-phase-4-fix-an-earlier-worker-4999/producer, same refusal for claude sonnet. The cause is not measured: it is not known whether the models were really unavailable (quota, capacity record) or the resuming process saw a different executor configuration than the run's first driver.

# Done when

(1) The cause of both refusals is measured from the two unit-run records. (2) Resuming a blocked unit from a terminal reaches the same executors its first driver could, or it moves the seat to a declared fallback and says so; (3) when neither is possible the refusal names the real reason (which quota, which configuration) and what to do next, before the answer is consumed.

# Notes

Evidence: .fgos/assignments/<unit-run>/unit-summary.json and unit.json on fg-server2. Lead notes: plans/261228-2356-shaper-self-serve-and-intent-router/reports/lead-notes.md. Seen by the watching session; related friction signature provider-quota-no-failover, link unproven.

2026-12-29 about 12:05, partly measured: (1) .fgos/config.yaml was not changed between the first driver and the resume (mtime 28/12 08:53) and both units carry the same config snapshot hash. (2) The refusal text comes from packages/seat-binding/rust/src/rank.rs about lines 376-401: candidates are retained by executor+model+pool+invocation+effort of the kept binding and the list became empty. It is not the account branch near line 588, which says 'no usable account left'. So 'no longer available' does not prove a provider was down. (3) On resume a blocked seat is in rebind_keys (packages/execution/engine/src/unit_run/run.rs seat_state), so bind_seat builds a new binding with walk={continuity: kept_binding_of(seat, earlier round)} instead of reusing the recorded one (bind_seat, same file). (4) Kept bindings: red-team openai gpt-6.1-sol pi-cli-bwrap effort medium; producer claude sonnet claude-cli-bwrap. Open hypothesis, please test it: the candidate list built by the resuming process (run from an ordinary terminal) does not hold that exact invocation or model. Cheapest proof: a test that resumes a blocked unit and asserts the seat keeps its binding.
