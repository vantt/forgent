---
id: ds-z33g7rnx4p
title: "Discovery: Production login-store masks never reach the confinement resolver"
status: settled
source:
  - p-gfpohkjss2
created: 2026-12-24
case: wf-run-1798114218827-91a2c501
---

# Discovery: Production login-store masks never reach the confinement resolver

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Confirmed in code. The bwrap driver's resolve_input emits no loginStores, and launch.rs writes confinementRoots under context, while PolicyResolver reads both at the top level. Production launches therefore resolve both masks empty. The fix is to feed both at the top level from the existing machine_login_stores and credential_scan_roots, prove it with a launch test, and have the project-transcripts grant drop its own inventory read.

## 4. Quyết định đã chốt

**D1**

> Login stores come from the existing machine_login_stores over the runner section the lease reads, passing the launch's inPlaceLoginCli, as spec agent-confinement says for {loginStore}. No new inventory reader.

**D2**

> An unreadable inventory config must refuse by name (login-store-inventory-unreadable, per the spec), not be silently skipped as claude_config_dirs does today.

**D3**

> Planning constraint: the masked list omits the homes of an in-place launch's own CLI (including CLAUDE_CONFIG_DIR), but the transcript grant must still find that directory, so removing its inventory read must not lose it.

## Hand-off

**Outcome (the item as written)**

> Production login-store masks never reach the confinement resolver
> 
> 
> # Why
> 
> Found by plan 261218-1003 (named follow-up 1 in plans/261218-1003-coach-transcript-read-grant/reports/lead-261218-1132-closing-report.md): production launches never feed the {loginStore} masks into the confinement resolver input, and confinementRoots sits under context in the request while the resolver reads it at the top level. Phase 1 worked around it by reading the account inventory itself.
> 
> # Done when
> 
> A production head launch hands its login-store masks and confinementRoots to the resolver where it reads them, proven by a launch test, and the project-transcripts grant uses that path instead of its own inventory read.
> 
> # Notes
> 
> Opened at the close of plan 261218-1003-coach-transcript-read-grant.

**Verify command**

> cargo test -p fgos-execution-engine --test all confinement_driver:: && cargo test -p fgos-execution-engine --test confinement_policy

**Evidence**

> packages/execution/engine/src/confinement/driver/bwrap.rs:621-631 - the resolver input has dispatchId, cargoHome, rustupHome, context, grants, resourceNeeds, backendConfig, providerSources and blind; no loginStores and no confinementRoots
> packages/execution/engine/src/confinement/request/launch.rs:657-659 - confinementRoots is written to request.context.confinementRoots before driver.assess
> packages/execution/engine/src/confinement/cleanup/probes/ports.rs:83-98 - PolicyResolver reads input.loginStores and input.confinementRoots at the top level and defaults each to empty
> apps/fgos/src/wiring/unit_run_host/execution.rs:418-419 - the production driver is BwrapDriver over PolicyResolver
> apps/fgos/src/wiring/unit_run_host/session_attempt.rs:342 - head session launches go through prepare_confinement; packages/execution/engine/src/assignment_runner/seat.rs:328 does the same for seats
> packages/execution/engine/src/confinement/policy/resolver.rs:1111-1130 - machine-private masks are built only from input.login_stores and input.confinement_roots
> packages/execution/engine/src/confinement/policy/resolver.rs:732-751 - claude_config_dirs reads the account inventory itself and ignores an unreadable config
> packages/execution/engine/src/confinement/driver/bwrap.rs:599-607 - inPlaceLoginCli is set in the context; a search of packages and apps names it in no other source file
> packages/execution/engine/src/accounts/login_homes.rs:113-118 - machine_login_stores already takes in_place_cli
> docs/platform/agent-confinement/spec.md:607-617 - what {loginStore} must contain and which refusals apply
> packages/execution/engine/tests/confinement_driver.rs:1628-1635 - the existing transcript probe hands loginStores to the resolver directly, so it does not cover the launch path

Source: p-gfpohkjss2

discussion: settled
