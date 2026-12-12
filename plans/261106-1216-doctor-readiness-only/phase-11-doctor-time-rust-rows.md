---
phase: 11
title: "Doctor time back under 20 s: the five slow Rust rows and the pointer cap"
status: pending
depends_on: []
parallel: "with P09"
owning_lane: "HARDEN (Event Store, Git, execution owners review their rows)"
effort: "1–1.5d"
net_size: "Node ≤ 0 / Rust ≤ +80 / tests ≤ +40"
---

# Phase 11 — Doctor time back under 20 s

## Context (measured 2026-12-12 10:32, fg-server, load 1.0–1.2, main `f0d7f5bb91`, activated release)

Doctor took 32.5 s, 24.9 s and 44.0 s (median 32.5 s). Rows run one after another, and the sum of `elapsedMs` equals the wall time. The cost is in five Rust rows plus three pointers:

| Row | File | ms | What it does that costs |
|---|---|---|---|
| `event-store-machine-id` | `apps/fgos/src/wiring/doctor/event_store.rs:216` | 4864–8252 | first caller of `ctx.status()` (the whole Event Store status); `event-store-incidents` reuses it at 0 ms |
| `models-served-by-cli` | `apps/fgos/src/wiring/doctor/execution.rs:141` | 3604–5365 | runs each agent CLI's model listing with `run_bounded`, one after another |
| `main-checkout-hook-wired` | `apps/fgos/src/wiring/doctor/git.rs:583` | 2274–2452 | a file read on its own, so the 2.3 s must be shared Git facts that this row is the first to pay for; find out |
| `event-store-open-root` | `event_store.rs` (`open_root`) | 2275–2367 | `ctx.facts()`/`resolved()` (Event Store open) |
| `git-repository-config` | `git.rs:649` | 2251–2282 | Git facts again |
| pointer `supervisor-events-unhandled` | `supervision.rs` | 571–1085 | over the 250 ms cap |
| pointer `mailbox-hook` | `mailbox.rs` | 627–7171 | over the 1 s exception in one run |
| pointer `terminal-allocations` | `terminal.rs` | 120–7039 | over the 250 ms cap in one run |

## Requirements

1. **Measure before changing.** Use a timing wrapper or `elapsedMs` per row with a breakdown inside each slow row. Find what each slow row actually waits for: a child process, git commands, a lock wait or a full read. Write the breakdown in the phase report before any fix.
2. **Pay each shared fact once, at its cheapest.** Do not compute the same Git facts or Event Store status twice in one run, and do not do a full status read where a readiness row needs only one fact. A readiness row reads only what its judgment needs (machine id: the configured id and whether another clone shares it, not the whole store status).
3. **`models-served-by-cli`:** the listings of different CLIs are independent, so run them concurrently and keep the existing bound per child. If an existing record of the account-probe timer already holds the listing, read that record instead of spawning (reuse, no new cache). If neither gets the row under 1 s, it prints "run `fgos dispatch probe`" (or the verb that owns the listing) without the comparison, under the cost-cap rule (frame item 4).
4. **Pointer cap.** Each pointer reads facts already read in the same run, or costs ≤ 250 ms. Otherwise it prints "run `<verb>`" without N. `mailbox-hook` keeps its ≤ 1 s exception. If the 7 s spikes of `mailbox-hook` and `terminal-allocations` turn out to be lock waits, the pointer reads without waiting (try-lock, or the last record) and says the count is stale.
5. No row changes its verdict, its id or its order. No new verb, flag or environment switch. No concurrency added to the doctor runner itself (that would be a new mechanism; if the analysis shows it is the only path to 20 s, put it in the report's "ideas" section for the owner).

## Files

`apps/fgos/src/wiring/doctor/{event_store,git,execution,supervision,mailbox,terminal}.rs` and the crate functions they call. Tests: the owning test of each touched row (extend, do not add beside it).

## Validation

- `cargo test` for each touched crate, `cargo clippy -D warnings`, and `cargo fmt --all --check`.
- `fgos release check --worktree <path>`: no new red against the branch point.
- After build, stage and activate: 3 timed runs with each row's `elapsedMs`, before and after, in the report.

## Risks

| Risk | Mitigation |
|---|---|
| A cheaper read changes a verdict | each row's owning test asserts the verdict before and after |
| Parallel CLI listings overload a small machine | keep the per-child bound; cap concurrency at the number of distinct commands |

## Rollback

Revert the phase commit and re-activate the previous release. No on-disk format change.

## Done when

The median of 3 runs is ≤ 20 s at load ≤ 2, each pointer is within its cap, and the report carries the before and after table.
