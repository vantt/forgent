---
id: p-qsirjkysny
title: The main checkout reset runs a borrowed git child whose helper binary the fgos unit-test harness cannot serve on Windows
status: proposed
priority: P3
area: git
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

On Windows a borrowed child keeps its job through a job-keeper helper that the holder-lock helper role of the fgos binary serves. The three apps/fgos main_checkout_reset tests that run a real reset call the driver from the unit-test harness, whose own executable serves no helper role, so the reset refuses borrow-spawn-failed. Production passes the fgos binary and is proven by the borrow integration tests.

# Done when

The reset tests run on Windows: either ResetContext carries the helper executable and the tests live in an apps/fgos integration test that names CARGO_BIN_EXE_fgos, or the unit tests run the reset through the built binary.

# Notes

Named gap of the Windows CI plan (phase 7), apps/fgos/src/wiring/main_checkout_reset.rs tests.
