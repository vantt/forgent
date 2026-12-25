---
id: ds-6ceoxcxs4c
title: "Discovery: fgos-workflow admission test fails 'the free worktree is admitted' on main, possibly only in a confined sandbox"
status: settled
source:
  - p-jt3zm5q5r6
created: 2026-12-24
case: wf-run-1798102890869-eff5fd10
---

# Discovery: fgos-workflow admission test fails 'the free worktree is admitted' on main, possibly only in a confined sandbox

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The test's fake host says dispatch depth 0, but ensure_bindings_sentinel reads the real FGOS_DISPATCH_DEPTH, so in a dispatched seat the fresh temp project gets no sentinel and the writing Unit is refused. This is read from the code and matches the reproduced failure; a passing control at depth 0 was not run.

## 4. Quyết định đã chốt

**D1**

> Treat this as a test that depends on the inherited dispatch depth, not as a file-sandbox-only failure or a demonstrated admission regression.

**D2**

> Prefer a test-only fix (the test marks its own temp bindings directory with the sentinel); changing how production code reads the depth is the alternative for planning to weigh.

**D3**

> Prove the fix at both depth 0 and depth 1, and record the release-gate-seat result.

## Hand-off

**Outcome (the item as written)**

> fgos-workflow admission test fails 'the free worktree is admitted' on main, possibly only in a confined sandbox
> 
> 
> # Why
> 
> On 2026-12-18 the lead of plan 261217-2009 ran packages/workflow tests/admission.rs by hand in its confined sandbox: a_writing_unit_is_admitted_once_binds_its_worktree_and_its_settle_releases_it panics 'the free worktree is admitted' (line 222) on main d01be050aa and on the plan tip alike. The release check never reached the test because its Rust step stopped earlier at the terminal-control red (p-4p463ojp5j, p-jiyel5iw52), so nobody knows whether trunk is red here or only the sandbox is.
> 
> # Done when
> 
> The test is run in a release gate seat on current main. Either it passes there and the sandbox-only cause is recorded, or it fails and the admission behaviour or the test is fixed so it passes in both places.
> 
> # Notes
> 
> Raised by help event 4ac177258c295dca (plan:261217-2009-macos-event-store-native-file-identity). Related trunk red: p-4p463ojp5j, p-jiyel5iw52.

**Verify command**

> FGOS_DISPATCH_DEPTH=0 cargo test --locked -p fgos-workflow --test all admission:: && FGOS_DISPATCH_DEPTH=1 cargo test --locked -p fgos-workflow --test all admission::

**Evidence**

> packages/workflow/rust/tests/admission.rs:109 - the fake host returns its own dispatch depth, 0 by default
> packages/workflow/rust/src/bindings.rs:221 - ensure_bindings_sentinel returns false when the process dispatch depth is not 0
> packages/workflow/rust/src/bindings.rs:257 - read_binding answers binding-view-unavailable when the sentinel cannot be ensured
> packages/execution/rust/src/dispatch_env.rs:35 - current_dispatch_depth reads the FGOS_DISPATCH_DEPTH environment variable
> packages/execution/engine/src/confinement/request/launch.rs:1114 - a dispatched worker gets depth plus one
> packages/workflow/rust/tests/admission.rs:223 - cargo test at HEAD 3b4e8df9cd in this worker: 9 admission tests pass, the named test panics here

Source: p-jt3zm5q5r6

discussion: settled
