---
id: p-xmmthyoyff
title: Write sandboxes can link the fgos host (read-only ORT static cache), so Rust test runs reach child-verified
status: proposed
priority: P2
area: execution
workType: task
created: 2026-12-21
createdBy: supervisor:fgos-hulb@fg-server2
---

# Why

Fast plan 261221-1051-fast-p-j5xazjxf7x parked on 2026-12-21: its fix was green outside the sandbox, but no write sandbox can link fgos-coding tests because the static ONNX Runtime cache (ORT_LIB_LOCATION, $XDG_CACHE_HOME/fgos/ort-static/1.31.1/) is not readable inside it. Every Rust change that links the host hits the same wall, and nothing gets committed. Owner question q-qxp4cvj4i6.

# Done when

A unit run with --writes on a fgos-coding Rust change builds and runs its tests inside the write sandbox, reaches child-verified, and the runner commits it, with no hand commit.

# Notes

The cache is fetched by `npm run ort:static` and pinned by sha256 (packaging spec section 5). Lifting this needs a sandbox read grant, which is a trust-boundary change, so it waits on the owner's answer.
