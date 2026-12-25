---
id: p-hfsheqt3j7
title: A Rust test that reads a contract file through CARGO_MANIFEST_DIR can be green on another checkout's file when checkouts share one build directory
status: proposed
area: execution
workType: task
created: 2026-12-25
createdBy: planner:fgos-yz46@fg-server2
---

# Why

golden_bind.rs builds its path from the compile-time CARGO_MANIFEST_DIR and reads the JSON at run time. A head's checkouts share one CARGO_TARGET_DIR. When only the JSON changed, Cargo reuses the test binary compiled in another checkout, and the test reads that checkout's file: a green or a red that says nothing about the tree under test.

# Done when

A golden test run in one checkout never reads the contract file of another checkout that shares its build directory, shown by a run in two checkouts whose JSON files differ.

# Notes

Seen 2026-12-25 on fg-server2 on one planner head's build directory, during the reality check of plan 261225-2105-pick-up-bind-cases-delete-reviewed-branches: a run in the main checkout read a scratch copy's bind.v1.json. Not tested on a worker's or the release check's build directory. Workaround: touch the test's source before the run and see a wrong expectation turn red first.
