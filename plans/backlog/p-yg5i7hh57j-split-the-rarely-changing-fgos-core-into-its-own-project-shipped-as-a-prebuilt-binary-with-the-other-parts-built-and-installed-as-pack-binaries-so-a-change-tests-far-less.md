---
id: p-yg5i7hh57j
title: Split the rarely changing fgOS core into its own project shipped as a prebuilt binary, with the other parts built and installed as pack binaries, so a change tests far less
status: proposed
area: coding-pack
workType: task
created: 2026-12-31
createdBy: secretary:fgos-65tz@fg-server
---

# Why

The owner says on 2026-12-31 that verify is far too slow. They ask whether the core that rarely changes can become a separate project that is compiled once and preinstalled, while the other parts run and install as pack binaries that fgOS still installs and calls normally, so that fewer tests run.

# Done when

A decision, backed by measurements of where test time goes today, says whether to split, where the boundary is (core versus packs), what contract fgOS uses to install and call a pack, and how much test time a typical change saves; it states what the running plan 261229-2303-faster-verify-by-better-test-selection already covers.

# Notes

Related: p-ly3lpnt4xk (pre-land verify finishes in minutes), p-mekssqwdnq (work-item moves out of core into a pack), p-qofizegss3 (orchestration becomes a pack).
