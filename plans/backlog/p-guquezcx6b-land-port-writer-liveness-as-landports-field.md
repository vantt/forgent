---
id: p-guquezcx6b
title: "The land port carries the writer liveness proof as a defaulted CommandRunner::writer_is_dead instead of a LandPorts field, so session-write publish lands still refuse on a dead writer's chain (git, debt)"
status: proposed
priority: P2
area: supervision
created: 2026-11-29
---

# Why

The land port reads Identity's liveness through a defaulted method on CommandRunner. apps/fgos/src/wiring/session_write_publish.rs passes ShellRunner, so publish lands through session write cannot settle a dead writer's pending Land chain and refuse on it. The file was outside the plan's footprint and a confined lead cannot widen.

# Done when

Writer liveness is a LandPorts field, every caller passes it (old method deleted, L10), and a session-write publish land settles a dead writer's chain like a normal land.

# Notes

Named debt of plan 261129-0800-landing-load-dirty-main; source: plans/261129-0800-landing-load-dirty-main/reports/lead-261129-1545-landing-load-closing.md.
