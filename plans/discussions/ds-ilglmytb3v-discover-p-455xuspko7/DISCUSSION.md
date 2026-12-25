---
id: ds-ilglmytb3v
title: "Discovery: A known-reset quota quarantine makes the install readiness check refuse the install, so a passing release rolled back twice"
status: settled
source:
  - p-455xuspko7
created: 2026-12-24
case: wf-run-1798120172493-184fd187
---

# Discovery: A known-reset quota quarantine makes the install readiness check refuse the install, so a passing release rolled back twice

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The 'does not block install' half of Done-when is already met twice. cdb3985fcb makes provider-capacity-state pass for a temporary quarantine with a known end, and c632d8984c scopes that row 'machine', so its failure cannot stop a release. No clear-and-restore mechanism is needed. Both commits are from 2026-12-10 and are in v0.2.0-rc.21 onward. Treat the item as already delivered and close it against that evidence through the backlog's plan door.

## 4. Quyết định đã chốt

**D1**

> Build nothing and add no clear-and-restore step: Done-when is an 'or', and its first branch already holds.

**D2**

> No new test is needed: the row verdict and the release-scope gate each already have an owning test.

**D3**

> p-uykdzhkrp5 describes the same refusal and the same fix covers its quota-limit case; reconcile the two rows together.

## Hand-off

**Outcome (the item as written)**

> A known-reset quota quarantine makes the install readiness check refuse the install, so a passing release rolled back twice
> 
> 
> # Why
> 
> Provider-capacity quarantine (quota-limit with a known reset) makes the install readiness check in doctor refuse the install. A passing release rolled back twice (q-jwwi3gcfrr, q-a5erpfsa3d) until the owner cleared the quarantine by hand, and clearing it then needs a manual re-quarantine.
> 
> # Done when
> 
> A known-reset quota quarantine does not block install, or release clears and restores it by itself.
> 
> # Notes
> 
> Found 2026-12-11.

**Verify command**

> cargo test -p fgos-execution --lib a_temporary_quarantine_with_a_known_end_is_reported_and_one_that_needs_an_operator_fails && cargo test -p fgos-distribution --lib only_a_failing_release_scope_row_stops_a_release_and_a_scopeless_row_counts_as_one

**Evidence**

> packages/execution/rust/src/checks.rs:1168-1181 - provider_capacity_verdict passes when every quarantine is kind 'temporary' with a non-null 'until'
> packages/execution/rust/src/checks.rs:1456-1466 - test: a temporary quota-limit quarantine passes; a manual-clear one and one with no end fail
> packages/execution/engine/src/accounts/fault.rs:134-145 - a quota stop is recorded as quota-limit, kind 'temporary', with an 'until'
> packages/execution/engine/src/accounts/fault.rs:85-102 - 'until' is always set, using a default wait when the provider names no reset
> packages/distribution/contracts/doctor-registry.v1.json:192-196 - provider-capacity-state has scope 'machine'
> packages/distribution/rust/src/doctor.rs:497-499 - a 'machine' or 'project' row does not stop a release
> packages/distribution/rust/src/init.rs:664 - the closing step is ready when no release-scope row fails
> docs/platform/packaging-distribution/contracts/setup-doctor-registry.md:74 - the release apply step fails only on a 'release' row
> git tag --contains cdb3985fcb and c632d8984c - both list v0.2.0-rc.21 through v0.2.0-rc.53

Source: p-455xuspko7

discussion: settled
