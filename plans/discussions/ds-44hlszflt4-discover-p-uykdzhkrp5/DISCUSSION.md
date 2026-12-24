---
id: ds-44hlszflt4
title: "Discovery: Install readiness refuses on a provider-capacity quarantine, even an expired quota one, so a normal quota state blocks every release"
status: settled
source:
  - p-uykdzhkrp5
created: 2026-12-24
case: wf-run-1798120636651-9439599a
---

# Discovery: Install readiness refuses on a provider-capacity quarantine, even an expired quota one, so a normal quota state blocks every release

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The source on HEAD already meets Done-when. The provider-capacity-state row passes when every quarantine is temporary and has an 'until'; the verdict reads no clock, so an expired record passes too, and a classified quota stop always records an 'until'. The row is scope 'machine', so even a failing one (auth manual-clear, or a record with no end) does not stop init, upgrade or repair. The row has no fix, so nothing auto-clears. An existing test names the temporary-versus-operator behaviour. Planning should only confirm this and close the row, together with p-455xuspko7, through the work-item door's plan route.

## 4. Quyết định đã chốt

**D1**

> No production code change and no new test unless the verify command fails or a release with this code is shown to be refused on a quarantine.

**D2**

> Auth or login quarantines are already judged not to stop a release (row scope 'machine'); keep that.

**D3**

> Expired records need no pruning for this item: the doctor verdict passes them and account selection treats them as not quarantined.

**D4**

> Reconcile with p-455xuspko7, which reports the same refusal and whose discovery discussions also judged it delivered.

## Hand-off

**Outcome (the item as written)**

> Install readiness refuses on a provider-capacity quarantine, even an expired quota one, so a normal quota state blocks every release
> 
> 
> # Why
> 
> Release c-3657360 passed all tests and staged, then the install ran doctor, which refused because account tetcu carried a quota-limit quarantine until 2026-12-13; the same class of check blocked the release of q-jwwi3gcfrr a day earlier, and question q-a5erpfsa3d has blocked every release from main since 2026-12-10. Quarantine state is per machine and a quota-limit record whose until-time passed weeks ago (gemini-tetcu72, until 2026-11-16) was still present on fg-server on 2026-12-11. A quota quarantine is an expected state, not a code or install fault, and the supervisor session cannot clear it, so each occurrence costs an owner answer plus about 80 minutes of re-run.
> 
> # Done when
> 
> A quota-limit quarantine, expired or not, no longer makes the install readiness check refuse a release; an auth or login quarantine still does if that is judged to affect install; one test names the behaviour; the doctor row stays a read-only pointer and never auto-clears.
> 
> # Notes
> 
> Check first whether the refusing check reads the until-time at all and whether expired records are ever pruned. Setup-doctor-registry section 3 names the cases where doctor may fail. Related done rows: p-aotskcx4ys, p-5tgrsqevy3. Evidence: q-a5erpfsa3d, doctor output on fg-server 2026-12-11.

**Verify command**

> cargo test -p fgos-execution --lib a_temporary_quarantine_with_a_known_end_is_reported_and_one_that_needs_an_operator_fails && cargo test -p fgos-distribution --lib only_a_failing_release_scope_row_stops_a_release_and_a_scopeless_row_counts_as_one

**Evidence**

> packages/execution/rust/src/checks.rs:1171-1181 - the row passes when every quarantine is kind 'temporary' with a non-null 'until'; no time comparison
> packages/execution/rust/src/checks.rs:1456-1466 - test: temporary quota-limit passes; manual-clear and no-end fail the row
> packages/execution/engine/src/accounts/fault.rs:133-145 - a quota stop is recorded as quota-limit, temporary, always with 'until'
> packages/execution/engine/src/accounts/state.rs:185-203 - an expired temporary quarantine no longer holds the account; a record with no readable end fails closed
> packages/distribution/contracts/doctor-registry.v1.json:192-195 - provider-capacity-state has scope 'machine'
> packages/distribution/rust/src/doctor.rs:495-498 - a 'machine' or 'project' row does not stop a release
> packages/distribution/rust/src/init.rs:664-674 - the closing block is ok when no release-scope row fails; other failures are only noted
> apps/fgos/src/wiring/doctor/execution.rs:75-77 - the execution doctor group's fix returns nothing
> docs/platform/packaging-distribution/contracts/setup-doctor-registry.md:71-74 - provider-capacity-state is listed as 'machine'; only a 'release' row fails the apply step
> plans/discussions/ds-iahgecs5n4-discover-p-455xuspko7/DISCUSSION.md - earlier verdict: delivered by cdb3985fcb and c632d8984c (2026-12-10); commit ancestry not re-checked in this run

Source: p-uykdzhkrp5

discussion: settled
