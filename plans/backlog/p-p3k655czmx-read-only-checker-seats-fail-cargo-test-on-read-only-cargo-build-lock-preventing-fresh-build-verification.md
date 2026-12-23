---
id: p-p3k655czmx
title: Read-only checker seats fail cargo test on read-only .cargo-build-lock, preventing fresh build verification
status: proposed
area: agent-confinement
workType: task
created: 2026-12-23
createdBy: agent:shell-capz@fg-server2
---

# Why

read-only-cargo-target (3 unsettled) and cargo-target-read-only (2 unsettled, 4 in the last 12 h across plans 261222-1831, 261223-0017, 261223-0703): in packages/execution/engine/src/confinement/policy/resolver.rs:525-533, seat_target_resource grants a read-write CARGO_TARGET_DIR only when workspace access is write or read-write. Red-team and reviewer seats have workspace read-only, so seat_target_resource returns None and Cargo tries to open .fgos/runtime/seat/cargo-target/debug/.cargo-build-lock under a read-only filesystem (os error 30), forcing checkers to replay stale binaries or skip compilation. Goal: Ship Faster and DoD - core/instructions/product-priority-order.md:21,24.

# Done when

Confined read-only verification seats (reviewer, red-team) get a writable build target or lock path isolated from the land target so cargo test compiles and runs branch changes without os error 30 on .cargo-build-lock; an owning confinement policy test proves a read-only workspace seat resolves a writable CARGO_TARGET_DIR outside the read-only mount.

# Notes

Friction signatures: read-only-cargo-target, cargo-target-read-only, integration-test-target-layout. Evidence: packages/execution/engine/src/confinement/policy/resolver.rs:520-564, unit runs 1797960692022-81c6d4a6, 1797984165268-45cae8b4, 1797996198549-98f060c0. Opened by coach run 2026-12-23.
