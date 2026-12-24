---
id: ds-g3vwpy6cdq
title: "Discovery: Git driver refuses test state dirs created under umask 002, failing 18 npm tests on fg-server"
status: settled
source:
  - p-uijruans63
created: 2026-12-24
case: wf-run-1798093546855-8dc1c5be
---

# Discovery: Git driver refuses test state dirs created under umask 002, failing 18 npm tests on fg-server

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item and the triage name one check: run the affected tests under umask 002 on current main. Current source already has a driver-side repair and a test for umask 002, and the shared test helper creates the default state root 0700; both fgctl test files import that helper. No test was run in this read-only pass, so whether the 18 failures are gone is not proven.

## 4. Quyết định đã chốt

**D1**

> Run the verify command first; if it is green, close the item on that evidence with no code change.

**D2**

> If tests still fail, fix the test fixtures (explicit directory modes); do not relax the driver's group/world-writable or hooks 0500 checks.

**D3**

> The third reported failure (one dispatch test, codex cli-bypass model placeholder) was not located: test/runner/dispatch.test.mjs is now empty. The verifier should find where that case went and run it under the same umask.

## Hand-off

**Outcome (the item as written)**

> Git driver refuses test state dirs created under umask 002, failing 18 npm tests on fg-server
> 
> 
> # Why
> 
> Seen 2026-10-23 by lane MAIL on every branch and clean-main npm test run on fg-server: 18 failures in test/rust-host/fgctl-upgrade.test.mjs (15), fgctl-init-download-sources (2) and one dispatch test (codex cli-bypass model placeholder). Cause measured by the MAIL V7c lead: the Git driver refuses fresh test state directories created mode 0775 under this machine's umask 002 (and under umask 022 'git-empty-hooks must have mode 0500'). Tests should create their state dirs with explicit modes, or the driver check should be satisfied by the fixture. Owner lane: GIT.
> 
> # Done when
> 
> Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).
> 
> # Notes
> 
> origin: work-store
> tsk: tsk-42l7rs4htz
> old status: todo
> kind: bug
> deps: none
> refs: none

**Verify command**

> sh -c 'umask 002; node --test test/git/native-load.test.mjs test/rust-host/fgctl-upgrade.test.mjs test/rust-host/fgctl-init-download-sources.test.mjs'

**Evidence**

> plans/261125-2137-domain-agnostic-item-component/reports/frozen-work-triage.md:309 - triage says the item is decided by running fgctl-upgrade.test.mjs under umask 002 on today's main
> packages/git/rust/src/driver.rs:443 - prepare_directories secures the state root (0700 on create) and git-empty-hooks (0500)
> packages/git/rust/src/driver.rs:2327 - an existing state root being prepared has group/world write bits removed
> packages/git/rust/src/driver.rs:2352 - a group- or world-writable state root is still refused
> test/git/native-load.test.mjs:252 - a test covers driver directory creation and repair under umask 002
> test/helpers/process-tmp-root.mjs:128 - the helper creates the default state root 0700 because of group-writable umasks
> test/rust-host/fgctl-upgrade.test.mjs:6 - imports the helper
> test/rust-host/fgctl-init-download-sources.test.mjs:1 - imports the helper

Source: p-uijruans63

discussion: settled
