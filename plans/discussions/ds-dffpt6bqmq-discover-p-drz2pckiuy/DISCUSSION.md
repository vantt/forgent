---
id: ds-dffpt6bqmq
title: "Discovery: Release install refuses on doctor checks about machine state that the release did not change"
status: settled
source:
  - p-drz2pckiuy
created: 2026-12-24
case: wf-run-1798085740506-6a57fa82
---

# Discovery: Release install refuses on doctor checks about machine state that the release did not change

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Doctor rows have had a scope since 2026-12-10 and only release rows stop an install, so provider-capacity quarantines no longer roll a release back. Two gaps remain: active-release-matches-checkout is release scope and compares against the main checkout's working tree, and fgctl repair neither restores nor mentions the machine-wide fgctl.

## 4. Quyết định đã chốt

**D1**

> Rescope active-release-matches-checkout to project so it is reported as a Note and does not stop a release (recommended over comparing with the released commit, which needs more code but keeps blocking on a staged tree that differs).

**D2**

> After fgctl repair, say plainly that the machine-wide fgctl was kept and where fgctl.prev is, instead of restoring from a possibly stale .prev.

## Hand-off

**Outcome (the item as written)**

> Release install refuses on doctor checks about machine state that the release did not change
> 
> 
> # Why
> 
> Release c-3693754 (2026-12-09) passed all checks and staged the tree, then apply rolled back because doctor flagged an old work item at a retired step (tsk-5db) and expired provider-capacity quarantines. These are machine-state records that no release can fix, so every release on this machine is blocked until a person clears them. The rollback also left the machine-wide ~/.local/bin/fgctl at the new release's binary while the previous release was reactivated.
> 
> # Done when
> 
> The apply step's readiness gate separates checks the release can break from pre-existing machine-state findings, so a release is not rolled back for state it did not touch. Also, a rollback restores the machine-wide fgctl it replaced, or says plainly that it kept it.
> 
> # Notes
> 
> Evidence: .fgos/runtime/head-tickets/supervisor-forgent/c-3693754-1796840006276.log (tail). Owner question q-jwwi3gcfrr. Related rows: p-7bpw76lws4, p-qejablaj6w.
> 
> Third form of the same refusal, release c-3172643-1797400864163, 2026-12-16 13:01 to 14:17: every check passed and the tree was staged, then apply rolled back on `active-release-matches-checkout`. Main had moved during the 75 minutes (8161795468 changed scripts/build-rust-distribution.mjs, landed at 14:00), so the release of the checked commit differed from the checkout by 2 files. A release judged against a checkout that moved after its commit was taken can never pass on a busy main; compare it with the released commit, or hold lands while the release applies. The rollback again left ~/.local/bin/fgctl at the new binary (309998c593b9) with release e635a3f4fe31 active.

**Verify command**

> cargo test -p fgos-distribution -p fgctl

**Evidence**

> packages/distribution/rust/src/doctor.rs:497 - only a row scoped machine or project is exempt from stopping a release
> docs/platform/packaging-distribution/contracts/setup-doctor-registry.md:74 - init, upgrade and repair exit 2 only when a release row fails
> packages/distribution/contracts/doctor-registry.v1.json:195 - provider-capacity-state is scope machine
> packages/distribution/contracts/doctor-registry.v1.json:433 - active-release-matches-checkout is scope release
> packages/distribution/rust/src/release_rows.rs:522 - that row compares the active release payload with the checkout's working tree
> packages/session-host/rust/src/release.rs:721 - the merge slot is looked at before apply; a failed apply runs the rollback
> apps/fgctl/src/main.rs:228 - a not-ready upgrade still replaces the machine fgctl
> apps/fgctl/src/main.rs:236 - repair calls repair_workspace only, with no fgctl restore or message

Source: p-drz2pckiuy

discussion: settled
