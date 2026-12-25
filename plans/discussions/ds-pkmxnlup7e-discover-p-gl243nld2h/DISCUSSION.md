---
id: ds-pkmxnlup7e
title: "Discovery: macOS: a confinement backend so fgos run can serve a seat on macOS"
status: open
source:
  - p-gl243nld2h
created: 2026-12-25
case: wf-run-1798168236463-96ec8501
---

# Discovery: macOS: a confinement backend so fgos run can serve a seat on macOS

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item's facts match the code. Posture is granted only to an enabled bwrap backend on PATH, the only driver is bwrap, and the probes and doctor rows are Linux-only. The 15 named tests are all tagged macosGap('confinement') under this row. The open point is a trust-boundary choice that both the item and the closed macOS portability plan reserve for the owner.

**Open: the missing point**

> Owner decision, one of: (a) build a macOS driver behind the existing confinement port, starting with a spike (Apple Seatbelt, either direct or through a tool such as nono); (b) record that macOS runs no confined seats, so fgos run stays refused there and the 15 tests stay skipped; (c) use a VM or container backend. Suggested for shaping: (a) with a spike first if fgOS is meant to run workers on macOS, else (b). If (a), the decision also has to say which controls a macOS backend must enforce (host write deny, blind host read, private home, process and peer hiding). No spike or measurement on macOS was found, so whether Seatbelt can cover them is unproven. It should also say whether macOS is a supported target, because a ci.yml comment says it is not while ci.yml also has a macOS leg.

**Evidence**

> packages/execution/rust/src/executor_model.rs:786-791 - posture is refused unless the backend is enabled, has kind bwrap and its executable is on PATH
> packages/execution/engine/src/confinement/driver/registry.rs:16 - allowed driver types are bwrap, container and remote; container takes runtime docker or podman (lines 169-186)
> plans/reports/research-261223-0641-head-sandbox-and-permission-rethink.md:94-102 - bwrap.rs is the only driver, so there is no fence on macOS; recommends one port with a driver per OS and a spike before choosing (nono for Linux and macOS); a research recommendation, not a decision
> plans/reports/research-261223-0641-head-sandbox-and-permission-rethink.md:77-92 - candidates using Seatbelt on macOS; microVM products break the requirement to use the host toolchain
> docs/platform/agent-confinement/spec.md:426 - the default does not yet need a macOS or container backend
> packages/execution/engine/src/confinement/cleanup/probes/all.rs:36-41 - confinement probes fail on any platform other than Linux
> apps/fgos/src/wiring/doctor/confinement.rs:1059 - the bwrap backend is reported unavailable off Linux
> core/config-standard/runner.yaml:47 - shipped confined invocations name backend bwrap
> plans/261217-2011-macos-node-suite-portable/plan.md:131 - a macOS backend is a new trust boundary and needs the owner's decision
> test/helpers/macos-gaps.mjs:25-29 - the confinement gap points at p-gl243nld2h; removing the entry lifts the skips
> .github/workflows/ci.yml:39-42 - comment says macOS is not a supported target; .github/workflows/ci.yml:373-377 - a macOS leg runs on macos-latest

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> macOS: a confinement backend so fgos run can serve a seat on macOS
> 
> 
> # Why
> 
> On macOS every unit that needs a confined seat is refused with policy-refusal posture-unavailable (executor has no invocation that can carry this seat's posture), so fgos run and workflow steps cannot run a worker there. packages/execution/rust/src/executor_model.rs grants the posture only when the named backend is enabled, has kind bwrap and bwrap is on PATH; bwrap is Linux-only. 15 of the 147 macOS npm test failures in run 49996400556 stop at this refusal: test/run-supervisor/terminal-cutover.test.mjs (8), terminal-crash-matrix.test.mjs (1), test/cli/run-verb.test.mjs (2), test/cli/execution-outcome-exit-codes.test.mjs (2), test/git/e2e-consumer-noncoding.test.mjs (2). The pane tests that time out waiting for the typed brief are the same refusal: no pane is ever started.
> 
> # Done when
> 
> The owner has chosen a macOS confinement backend (or has recorded that macOS runs no confined seats); with a backend, fgos run completes a read-only unit on a macOS CI runner and the 15 named tests run there instead of being skipped.
> 
> # Notes
> 
> A new backend is a trust-boundary change, so it needs the owner's decision before a plan is ready. Found while planning p-6xr2muqc7f on 2026-12-17.

**Open point**

> Owner decision, one of: (a) build a macOS driver behind the existing confinement port, starting with a spike (Apple Seatbelt, either direct or through a tool such as nono); (b) record that macOS runs no confined seats, so fgos run stays refused there and the 15 tests stay skipped; (c) use a VM or container backend. Suggested for shaping: (a) with a spike first if fgOS is meant to run workers on macOS, else (b). If (a), the decision also has to say which controls a macOS backend must enforce (host write deny, blind host read, private home, process and peer hiding). No spike or measurement on macOS was found, so whether Seatbelt can cover them is unproven. It should also say whether macOS is a supported target, because a ci.yml comment says it is not while ci.yml also has a macOS leg.

Source: p-gl243nld2h
