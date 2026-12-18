# Why a confined lead cannot open a workflow case (p-a3pwwllx27)

Lead report, 2026-12-19 03:07 (Asia/Saigon). Plan withdrawn from the fast lane; the row goes the full path.

## Outcome

Two causes, both confirmed. The fast lane cannot fix either alone: cause 2 needs a project config value (an owner
decision), and while it stands no lead can open a writing case, so the code fix for cause 1 cannot run as a lead unit.

## Cause 1: the relay does not read propose's refusal list (code)

`fgos workflow propose --json` answers exit 1 with a document whose refusals sit in `data.refusals[]`
(`{code, slice?, detail}`, built by `refusal()` in `packages/workflow/rust/src/propose/mod.rs`). The head socket reads
a failed answer with `read_answer` in `packages/session-host/rust/src/forwarder.rs`, which looks for a code only at
`code` / `error.code` of the document or its `data`. It finds none, falls back to `host-output-unreadable` with the
raw document as message, and `reply_detail` (`REPLY_DETAIL_CHARS = 1024`, `packages/run-supervisor/rust/src/head_request.rs`)
cuts it before `refusals` is reached. A minimal one-slice manifest still overflows 1024 characters inside `slices[0]`.

Fix shape: when the failed document carries a non-empty `refusals` array, take the first entry's `code` as the code
and join every entry as `<code> (<slice>): <detail>` as the message. Test: `packages/session-host/rust/tests/forwarder.rs`.
Footprint already widened (pending): those two files.

## Cause 2: no gate command is declared (config)

`propose_from_slices` refuses every writing proposal with `gate-command-missing` when
`runner.capabilities.code:implement.verify` is undeclared. The project config dropped it in `1fdcf1bfb9`
(2026-11-17, "close the solo-driving trial and remove its gate command", was `cargo test --workspace`); the global
config and the config standard declare none.

Proof, same plan, worktree and branch, 2026-12-19 03:06:

| slice | answer |
|---|---|
| writes `packages/session-host/rust/src/forwarder.rs`, verify `true` | exit 1, `host-output-unreadable`, body cut inside `slices[0]` |
| read-only (`writes: []`) | `ok: true`, `refusals: []` |

The only writing-dependent check in `propose_from_slices` besides write-path checks (a real file here) is
`gate-command-missing`.

## What lifts it

1. The owner declares the gate command (question asked; a value such as `fgos coding test run --base <branch point>` or
   the old `cargo test --workspace`).
2. Then a lead can open a case and run the cause-1 fix with `plans/261219-0304-fast-p-a3pwwllx27/phase-01-slices.json`
   as its slice list, in kept worktree `/home/vantt/projects/forgent-worktrees/261219-0304-fast-p-a3pwwllx27-plan`.
