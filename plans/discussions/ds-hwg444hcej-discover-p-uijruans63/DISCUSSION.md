---
id: ds-hwg444hcej
title: "Discovery: Git driver refuses test state dirs created under umask 002, failing 18 npm tests on fg-server"
status: settled
source:
  - p-uijruans63
created: 2026-12-24
case: wf-run-1798093538674-c942b042
---

# Discovery: Git driver refuses test state dirs created under umask 002, failing 18 npm tests on fg-server

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The problem and goal are unambiguous, and the repository records them as already resolved. The 15 + 2 fgctl failures came from the test fixture copying state trees with fs.cpSync, which lost directory modes; the fixture now restores them. The dispatch case named in the item was not found in the test tree, and the file passed 7/7. Host runs on 2026-12-08 under umask 0002 and 0022 gave 38 pass, 0 fail, 1 skipped. The plan is verification and closing as a duplicate of done rows, with no code change unless the verify is red.

## 4. Quyết định đã chốt

**D1**

> No production change to the Git driver's directory trust check: the recorded cause was in the test fixtures, and the item's own fix direction (explicit modes in tests) is in place.

**D2**

> Treat the item as covered by p-vvplbvjdjh and p-5d2e1c9a (both done); re-run the three test files on the host on current main before closing, and fix only a fixture that is still red for a mode reason.

**D3**

> The row closes done only through a done plan that cites it under source.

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

> node scripts/run-tests.mjs test/rust-host/fgctl-upgrade.test.mjs test/rust-host/fgctl-init-download-sources.test.mjs test/runner/dispatch.test.mjs

**Evidence**

> plans/backlog-archive/p-vvplbvjdjh-under-umask-002-fgos-creates-a-wal-directory-it-then-refuses.md:37 - outcome: the group-writable directories came from the fixture's fs.cpSync; all four fgctl files passed under umask 002, no production change
> test/rust-host/fgctl-init-fixture.mjs:246 - copyTreeKeepingModes copies each directory's mode after the files
> test/rust-host/fgctl-init-fixture.mjs:278 - the shared state directory is created with mode 0700, as is the download project's at line 357
> test/helpers/process-tmp-root.mjs:133 - the default test state root is created and chmodded 0700
> plans/backlog-archive/p-5d2e1c9a-18-tests-fail-on-a-clean-main-on-a-machine.md:13 - the same failures (17 fgctl cases and one dispatch case), row status done
> plans/261208-1033-full-gate-green-under-load/reports/phase-06-fgctl.md:34 - host runs under umask 0002 and 0022: 38 pass, 0 fail, 1 skipped each
> plans/261208-1033-full-gate-green-under-load/reports/phase-06-fgctl.md:8 - the named codex cli-bypass dispatch case no longer exists; dispatch.test.mjs passed 7/7
> plans/261208-1033-full-gate-green-under-load/reports/phase-06-fgctl.md:13 - these tests fail inside a confined PID namespace, so the verify must run on the host
> plans/261125-2137-domain-agnostic-item-component/reports/frozen-work-triage.md:309 - the item's open triage question is decided by running fgctl-upgrade under umask 002 on current main

Source: p-uijruans63

discussion: settled
