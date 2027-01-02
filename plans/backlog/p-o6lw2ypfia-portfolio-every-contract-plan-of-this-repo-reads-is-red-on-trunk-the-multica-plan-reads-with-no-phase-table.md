---
id: p-o6lw2ypfia
title: "portfolio::every_contract_plan_of_this_repo_reads is red on trunk: the multica plan reads with no phase table"
status: proposed
area: runner
workType: task
created: 2026-12-28
createdBy: agent:claude-nvpt@fg-server2
---

# Why

The test fails on main, so every pre-land verify that selects the supervision crate reports a red that is not the branch's

# Done when

The test passes on main

# Notes

Seen 2026-12-28 on cb99a76089 and 7055b08ce3: panicked at packages/supervision/rust/tests/portfolio.rs:519. Owner of the trunk red: the secretary.
