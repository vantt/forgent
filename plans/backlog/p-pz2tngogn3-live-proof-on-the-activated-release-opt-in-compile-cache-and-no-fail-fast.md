---
id: p-pz2tngogn3
title: "Live proof on the activated release: opt-in compile cache and --no-fail-fast"
status: proposed
priority: P3
area: coding
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-19
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-2353 landed verify.compileCache (phase 7), --no-fail-fast with cargoFailedTargets (phase 2) and build seats (phase 8) in run.rs. The installed fgos still runs an older run.rs, so none has run from an activated release.

# Done when

On the next activated rc, one fgos coding test run with verify.compileCache=sccache shows cargoCompileCache on the run line, one with it off shows today's env, and a red run lists every red cargo target, recorded in the plan's measure-protocol.md.

# Notes

Live-proof follow-up of plan 261218-2353; owner: lead of the next rc. Related: p-jnjmw766j2 (line tables live check).
