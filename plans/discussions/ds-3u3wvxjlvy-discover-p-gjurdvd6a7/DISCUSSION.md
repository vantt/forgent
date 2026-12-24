---
id: ds-3u3wvxjlvy
title: "Discovery: Measure two release gates meeting on the new host and the warm npm test time after the gate-lane release is activated"
status: settled
source:
  - p-gjurdvd6a7
created: 2026-12-24
case: wf-run-1798083227898-df1c4396
---

# Discovery: Measure two release gates meeting on the new host and the warm npm test time after the gate-lane release is activated

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Measurement-only item whose precondition is met: 67539ec413 is in v0.2.0-rc.53 and the gate lane has run on this machine. What remains is one deliberate pair of release checks on the same tip and a report. No release.gate.waitSec was found in project config, so the second gate is expected to wait, not refuse.

## 4. Quyết định đã chốt

**D1**

> Read 'shared land Cargo target' as the shared release-check target .fgos/runtime/release/cargo-target: release checks never build in the land target.

**D2**

> Take the warm full npm test time from the recorded release checks (1354, 1373, 1415, 1360 s against cold 1435 s). The current check recipe runs affected tests, so its time is not comparable to a full run; record it only as labelled context.

**D3**

> Past gate-lane-busy refusals show the lane works but do not replace the deliberate pair: their tickets record no shared-target or leftover-checkout observation.

**D4**

> The report name plans/reports/gate-meeting-p-gjurdvd6a7.md is a proposal; if the convention door gives another name, change the verify command with it.

## Hand-off

**Outcome (the item as written)**

> Measure two release gates meeting on the new host and the warm npm test time after the gate-lane release is activated
> 
> 
> # Why
> 
> Plan 261201-1157 (one release gate per machine) closed with criterion 7 (debt-ok) unmeasured: every gate it ran used the activated release from 2026-12-01 04:29 UTC, which predates the gate lane, the shared Cargo target and the reaper. Old-host gate npm test took 753 s and 780 s with a cold per-checkout Cargo build of about 2 m 20 s; root disk went 85 % -> 77 % -> 88 %. Evidence: plans/261201-1157-one-release-gate-per-machine-and-no-leftover-checkouts/reports/lead-261201-1509-closing-report.md, Named debt.
> 
> # Done when
> 
> After a release containing 67539ec413 is activated, two gates started together on one machine are observed: the second waits on the gate lane or refuses gate-lane-busy, both build into the shared land Cargo target, no check checkout is left after both exit, and the warm npm test time is recorded next to the cold 1435 s of p-ibbgkehpsx.
> 
> # Notes
> 
> Debt of plan 261201-1157 criterion 7. Related rows: p-ibbgkehpsx, p-4bz6upn27k, p-444wtbb46w (all done).

**Verify command**

> f=plans/reports/gate-meeting-p-gjurdvd6a7.md; grep -q 'gate-lane-busy' "$f" && grep -q 'release/cargo-target' "$f" && grep -qi 'checkout' "$f" && grep -q '1435' "$f"

**Evidence**

> packages/run-supervisor/rust/src/head_request.rs:2689 - a check sets CARGO_TARGET_DIR to the release target, never the land door's shared target
> docs/platform/run-supervisor/spec.md:204 - the spec states the same
> packages/run-supervisor/rust/src/head_request.rs:3099 - with waitSec unset a full pool is waited on; a set value ends in gate-lane-busy
> plans/261208-1033-full-gate-green-under-load/reports/lead-261209-0620-closing-report.md:25 - warm npm test times recorded; two gates started together were not observed
> .fgos/runtime/head-tickets/lead-forgent-261208-1813-releas-b7367/c-57297-1796785074844.json:1 - a release check refused gate-lane-busy on 2026-12-09, naming the holder
> plans/261208-1153-p2-small-faults-group3/phase-08-gate-meeting.md:19 - an earlier plan already wrote the measurement steps
> .fgos/config.yaml:470 - the release checks run affected node and rust tests through fgos coding test run

Source: p-gjurdvd6a7

discussion: settled
