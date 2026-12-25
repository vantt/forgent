---
id: p-5hfbb6fdwk
title: cargo test an_activation_pointing_at_a_binary_that_does_not_answer_is_a_host_error_never_a_pass fails with ETXTBSY (Text file busy) under host load
status: done
statusC: done
priority: P2
area: identity
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-09
createdBy: supervisor:fgos-5pe6@fg-server2
---

# Why

Release check c-58692-1796786887290 on tip b0f291d056 (plan 261208-1813-release-land-no-false-fail, load about 75) failed cargo with one test: wiring::doctor::identity::tests::an_activation_pointing_at_a_binary_that_does_not_answer_is_a_host_error_never_a_pass panicked at apps/fgos/src/wiring/doctor/identity.rs:803 with 'Text file busy (os error 26)'. The test writes a fake binary and execs it while a writable handle may still be open, the classic ETXTBSY exec race. It is unrelated to the branch under check, yet it turns a release check red and forces a rerun of the whole gate. Earlier ETXTBSY rows (p-gzi4phphm5, p-mepuhdcxuy) fixed other tests and are done.

# Done when

The test writes its fake binary so no writable descriptor is open at exec (closed before spawn, or retried on ETXTBSY through the one shared helper), and it passes 50 repeated runs under parallel load.

# Notes

Source: coordination-help 144d8ffb5b19f9c4 from the release-land lead, 2026-12-09; log .fgos/runtime/head-tickets/lead-forgent-261208-1813-releas-b7367/c-58692-1796786887290.log. Reuse the existing ETXTBSY helper (see p-mepuhdcxuy), add no new one.
