---
id: p-jnjmw766j2
title: "Live check: gate cargo run builds with line tables only on the installed release"
status: proposed
priority: P2
area: coding
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-19
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-2353 phase 4 set CARGO_PROFILE_DEV_DEBUG=line-tables-only on the gate's cargo child (ddf03a9763). The installed fgos still runs trunk's older run.rs, so no gate run has used the setting yet; the saving (CPU -36%, bytes written -56% in the measurement) is proven only by a unit test and a bench.

# Done when

After the next installed release, one fgos coding test run on this machine shows test executables about half the size of before and no new red, recorded in the plan's measure-protocol.md.

# Notes

Criterion 10 of phase 4, live-proof. Source: plans/261218-2353-rust-test-run-faster/reports/implement-261219-1345-phase-04-closing.md.
