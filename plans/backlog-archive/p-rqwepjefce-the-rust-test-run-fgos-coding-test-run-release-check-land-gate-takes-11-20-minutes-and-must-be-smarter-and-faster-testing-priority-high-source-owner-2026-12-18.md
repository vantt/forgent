---
id: p-rqwepjefce
title: "The Rust test run (fgos coding test run, release check, land gate) takes 11-20+ minutes and must be smarter and faster (testing, priority high; source: owner, 2026-12-18)"
status: done
statusC: done
priority: P1
area: testing
workType: task
created: 2026-12-18
createdBy: agent:claude-olc4@fg-server
---

# Why

Cargo median 13.2 min, p90 21.5 min over 50 recorded runs; 35 of 44 cargo runs red and each fix cycle recompiles because the run stops at the first red binary; compile and link dominate, test execution is about 100-200 s.

# Done when

The plan plans/261218-2353-rust-test-run-faster is done: CPU-s on the run line, a red run reports every red binary, fewer test binaries, a decided gate compile environment, each with a before and after number.

# Notes

Node-side items are out of scope (named follow-ups).
