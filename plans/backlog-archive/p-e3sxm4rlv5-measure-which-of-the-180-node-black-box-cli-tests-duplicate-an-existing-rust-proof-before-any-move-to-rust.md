---
id: p-e3sxm4rlv5
title: Measure which of the 180 Node black-box CLI tests duplicate an existing Rust proof, before any move to Rust
status: done
statusC: done
priority: P3
area: packaging-distribution
workType: task
created: 2026-12-18
createdBy: agent:claude-oc4v@fg-server2
---

# Why

Row p-tjt3be7edz proposes moving about 180 Node test files that only spawn the Rust binaries onto Rust. Whether that is a rewrite or mostly a deletion is unknown: the repo holds 270 Node test files and 522 Rust test files, and design principle 8 (one owning proof per behaviour) says a Node test whose behaviour a Rust test already owns is retired, not ported. Without a per-file measurement the move cannot be sized or split into plans. The Node harness also carries its own flake class: in the 2026-12-17 release check, 16 Node files failed on 600 s timeouts under machine load near 150, none pointing at product code.

# Done when

A report in the plan's reports directory lists every Node test file that only spawns the Rust binaries (the largest groups rust-host, cli, setup, runner), with one verdict per file: duplicates the named Rust test, needs a new Rust test, or exercises Node-only code. It states the totals per verdict and per group, names which groups are safe to delete first, and proposes how to split the move into plans. No test is moved, deleted or edited by this plan, and the report says how each duplicate verdict was checked.

# Notes

Measurement only; the move itself stays in p-tjt3be7edz, which should be linked as the follow-up. Method: for each file, read what it spawns and asserts, then search the Rust tests (rg on the verb, the refusal code, the contract file name) for an owning proof. Sample and report the error rate of the duplicate verdicts. Out of scope: scripts under scripts/ (about 70 files) and the native addon path.
