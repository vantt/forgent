---
id: p-mg2fidgrcj
title: Land refuses a --test path its gate cannot run at argv time, not after the build
status: proposed
priority: P1
area: supervision
created: 2026-12-13
createdBy: lead:fgos-5six@fg-server
---

# Why

On 2026-12-13 land ticket c-1803-1797166740218 named a Rust test with --test. It ran 30 minutes (regenerate, cargo build, gates) and then refused with land-test-unrunnable, because the {tests} gate accepts only .mjs/.js/.cjs/.ts/.mts/.cts. The check depends only on the argv and the gate config, so all 30 minutes and the merge slot were spent for nothing.

# Done when

fgos land with a --test path whose extension no land gate's {tests} accepts refuses land-test-unrunnable before it takes the merge slot or builds any candidate, proven by a land test that times the refusal before any slot take.

# Notes

Discovered by the lead of plan 261213-0816-land-and-run-fail-early-visible. Its phase 8 adds early refusals for dirty overlap and capacity, but not this one. Friction rnd:6e0cd5c6e789391c7a161316653acec0.
