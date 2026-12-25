---
id: ds-iahgecs5n4
title: "Discovery: A known-reset quota quarantine makes the install readiness check refuse the install, so a passing release rolled back twice"
status: settled
source:
  - p-455xuspko7
created: 2026-12-24
case: wf-run-1798120221272-93b21eae
---

# Discovery: A known-reset quota quarantine makes the install readiness check refuse the install, so a passing release rolled back twice

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Already satisfied by source on HEAD. A temporary quota quarantine with an end time now passes the provider-capacity-state doctor row (cdb3985fcb, 2026-12-10 18:27), and that row is scope machine, so even a failing one does not stop a release. Planning should only confirm this and close the row (and its near-duplicate p-uykdzhkrp5) through the work-item door's plan route; building clear-and-restore in release is not needed. The tests were not run by this read-only worker, and no live release with a quarantine present was observed.

## 4. Quyết định đã chốt

**D1**

> Take the first branch of Done when (a known-reset quota quarantine does not block install), which the code already does; do not add automatic clear and restore of quarantines, and doctor keeps never clearing them.

**D2**

> Make no production code change unless the verify command fails or a release is shown to be refused on a quarantine after cdb3985fcb.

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

> cargo test -p fgos-execution --lib a_temporary_quarantine_with_a_known_end && cargo test -p fgos-distribution only_a_failing_release_scope_row_stops_a_release

**Evidence**

> packages/execution/rust/src/checks.rs:1168-1180 - the row passes when every quarantine is kind temporary with a non-null until
> packages/execution/rust/src/checks.rs:1456 - a test names that behaviour and also that a manual-clear or no-end quarantine fails the row
> packages/execution/engine/src/accounts/fault.rs:134-144 - a quota-limit fault is quarantined as temporary with an until, whether or not the reset is known
> packages/distribution/contracts/doctor-registry.v1.json:191-196 - provider-capacity-state is scope machine
> packages/distribution/rust/src/doctor.rs:497-498 - a row scoped machine or project does not stop a release
> packages/distribution/rust/src/init.rs:664-674 - the closing step is ready when no release-scope row fails and only names the others in a note
> packages/distribution/contracts/doctor-registry.v1.json:388-391 - the release-scope seat-binding-dry-bind row treats account state as information
> git - cdb3985fcb and c632d8984c (row scopes, 2026-12-10) are both ancestors of HEAD
> plans/reports/supervisor-261210-1533-wake-release-rolled-back.md:5 - the recorded rollback on the tetcu quarantine, from main fd9a4be4c6 on 2026-12-10

Source: p-455xuspko7

discussion: settled
