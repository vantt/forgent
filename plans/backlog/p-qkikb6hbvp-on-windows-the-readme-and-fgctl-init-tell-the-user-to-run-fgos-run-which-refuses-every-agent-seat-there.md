---
id: p-qkikb6hbvp
title: On Windows the README and fgctl init tell the user to run fgos run, which refuses every agent seat there
status: proposed
area: packaging-distribution
workType: task
created: 2026-12-25
createdBy: shaper:fgos-qyku@fg-server
---

# Why

fgos run binds every agent seat, reading or writing, to a posture that only a bwrap backend can carry (packages/execution/rust/src/executor_model.rs resolve_posture_invocation; docs/platform/git/spec.md, 'Writing runs native'). Windows has no bwrap, so the run stops with posture-unavailable. The README Windows quick start still ends with fgos run "<prompt>" and the closing block of fgctl init names it as the next step, so a new Windows user follows the instructions into a refusal whose text ("has no invocation that can carry this seat's posture") does not say the platform is the cause.

# Done when

The README and the install how-to say that agent runs are refused on Windows for lack of a sandbox; the closing block does not offer fgos run on a platform without a confinement backend; the posture-unavailable refusal names the missing sandbox on such a platform.

# Notes

Read from code and docs on 2026-12-25 while shaping ds-pkmxnlup7e (macOS confinement), not tried on a Windows machine. A Windows backend itself is p-5pyfijglea.
