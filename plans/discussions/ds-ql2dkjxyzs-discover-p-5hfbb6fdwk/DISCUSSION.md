---
id: ds-ql2dkjxyzs
title: "Discovery: cargo test an_activation_pointing_at_a_binary_that_does_not_answer_is_a_host_error_never_a_pass fails with ETXTBSY (Text file busy) under host load"
status: settled
source:
  - p-5hfbb6fdwk
created: 2026-12-24
case: wf-run-1798084361110-b529467c
---

# Discovery: cargo test an_activation_pointing_at_a_binary_that_does_not_answer_is_a_host_error_never_a_pass fails with ETXTBSY (Text file busy) under host load

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The test now installs its fake binary through the shared fgos_process::test_support::install_script, so the test process never holds a write descriptor on the executed file. This landed in commit 1fc2d84113 (p-ein2j3mkf7), which is not in the failing tip b0f291d056. No further code change is expected. The remaining work is to run the verify command and close the row on that evidence. The 50 repeated runs were not executed in this read-only discovery.

## 4. Quyết định đã chốt

**D1**

> Do not add a second fix or a retry loop: install_script already meets the 'no writable descriptor open at exec' option of Done when.

**D2**

> Treat the item as verify-only; change the test again only if the repeated run reproduces ETXTBSY.

## Hand-off

**Outcome (the item as written)**

> cargo test an_activation_pointing_at_a_binary_that_does_not_answer_is_a_host_error_never_a_pass fails with ETXTBSY (Text file busy) under host load
> 
> 
> # Why
> 
> Release check c-58692-1796786887290 on tip b0f291d056 (plan 261208-1813-release-land-no-false-fail, load about 75) failed cargo with one test: wiring::doctor::identity::tests::an_activation_pointing_at_a_binary_that_does_not_answer_is_a_host_error_never_a_pass panicked at apps/fgos/src/wiring/doctor/identity.rs:803 with 'Text file busy (os error 26)'. The test writes a fake binary and execs it while a writable handle may still be open, the classic ETXTBSY exec race. It is unrelated to the branch under check, yet it turns a release check red and forces a rerun of the whole gate. Earlier ETXTBSY rows (p-gzi4phphm5, p-mepuhdcxuy) fixed other tests and are done.
> 
> # Done when
> 
> The test writes its fake binary so no writable descriptor is open at exec (closed before spawn, or retried on ETXTBSY through the one shared helper), and it passes 50 repeated runs under parallel load.
> 
> # Notes
> 
> Source: coordination-help 144d8ffb5b19f9c4 from the release-land lead, 2026-12-09; log .fgos/runtime/head-tickets/lead-forgent-261208-1813-releas-b7367/c-58692-1796786887290.log. Reuse the existing ETXTBSY helper (see p-mepuhdcxuy), add no new one.

**Verify command**

> for i in $(seq 1 50); do cargo test -p fgos --bin fgos wiring:: || exit 1; done

**Evidence**

> apps/fgos/src/wiring/doctor/identity.rs:835 - the test writes bin/fgos with fgos_process::test_support::install_script on unix
> packages/process/rust/src/test_support.rs:97 - install_script writes a .src staging file and has a separate `install` process create the executed copy
> apps/fgos/Cargo.toml:78 - apps/fgos dev-dependencies enable the fgos-process test-support feature
> git blame apps/fgos/src/wiring/doctor/identity.rs:835-840 - lines come from commit 1fc2d84113 (2026-12-19)
> git merge-base --is-ancestor 1fc2d84113 b0f291d056 - false, so the failing release check ran without the fix
> git show b0f291d056:apps/fgos/src/wiring/doctor/identity.rs - the failing version used fs::write then set_permissions on the executed script

Source: p-5hfbb6fdwk

discussion: settled
