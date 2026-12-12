---
phase: 12
title: "provider-capacity-state becomes a pointer that warns"
status: pending
depends_on: [11]
parallel: "none (shares execution.rs and the registry JSON with P11)"
owning_lane: "HARDEN"
effort: "0.25d"
net_size: "Node 0 / Rust ≤ +20 / tests ≤ +20"
---

# Phase 12 — `provider-capacity-state` to a pointer

## Context (main `f0d7f5bb91`)

Decision 65 2b: an incident row is a pointer that warns, never fails and never repairs. `provider-capacity-state` (`rust:execution`, `apps/fgos/src/wiring/doctor/execution.rs:402`) fails on a quota quarantine or a manually cleared token. On 12-12 fg-server showed `gemini-tetcu72:quota-limit` (expired 2026-11-16) and `xai-vantt:auth-token:manual-clear`, which marks an install `ready-degraded` while the machine can run. The read is `fgos dispatch inspect --provider-capacity`, and the clear is a dispatch verb. T5 owned the call and closed without making it.

The other incident row that still fails, `workflow-case-bindings`, is a bridged Node row. It goes to S6b through P09 (owner, 2026-12-12, option A) and is not touched here.

## Requirements

1. The row becomes `pointer: true` in `packages/distribution/contracts/doctor-registry.v1.json`. It passes with a warning "N provider(s) held; run `fgos dispatch inspect --provider-capacity`" and keeps its id. If one row read costs > 250 ms, it prints only "run …".
2. Before the change, run `rg -n "provider-capacity-state" src apps packages test docs scripts` and move every consumer that relies on the failure (the `--strict` exit, the `fgctl` tail and `ready-degraded`, tests).
3. The row's owning test asserts that it warns and does not fail on a quarantine, that its message names the verb, and that no incident fix is registered.
4. Add the row to the pointer table in `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md` section 3. Add one `changelog.d/` entry: "doctor no longer fails on a provider quarantine; it points to `fgos dispatch inspect --provider-capacity`".

## Validation

The owning test, `cargo test` of the touched crate, `cargo clippy -D warnings`, then `fgos release check --worktree <path>`.

## Rollback

Revert the phase commit. No on-disk format change.

## Done when

The row is a pointer on main, its test and the contract agree, and the changelog entry is in.
