# Phase 1: A provider stop is read on an exit-0 run

Capability: `code:implement`. Acceptance criterion 1 of `plan.md`.

## Inputs

- `plan.md` of this plan (Outcome item 1, Risks).
- `packages/run-supervisor/rust/src/supervise.rs` `direct_reason` (the `.filter(|code| *code != 0 && outcome ==
  "exited" && outbox_result.is_none())` gate; `capture_tail` of stderr and stdout).
- `packages/agent-protocol/rust/src/direct/mod.rs` `classify`, `is_quota_limit`, `out_of_credits`,
  `last_error_message`, `last_event_stop` (they read only the last JSON event; a 402 there maps to
  `ProviderError`).
- `packages/agent-protocol/contracts/fixtures/direct/pi/vectors.json` (the 402 vector assumes `exitCode: 1`).
- Evidence: backlog row p-h4iivn52op (unit runs `unit-run-1795838217177-5a3cc4ac` and three more; each
  `stdout.log` ends with OpenRouter 402 errors then `agent_settled`, exit 0). Copy a redacted stream tail into the
  new vector; never copy a key or token.
- `docs/platform/agent-protocol/spec.md` (the `blocked(usage-limit)` wording), read only.

## Files it may write

- `packages/run-supervisor/rust/src/supervise.rs`
- `packages/run-supervisor/rust/tests/supervise_lifecycle.rs`
- `packages/agent-protocol/rust/src/direct/mod.rs`
- `packages/agent-protocol/rust/tests/direct_vectors.rs`
- `packages/agent-protocol/contracts/fixtures/direct/pi/vectors.json`

## Steps

1. Add a pi vector to `vectors.json`: a recorded stdout tail whose last error event is an OpenRouter 402
   ("requires more credits") followed by `{"type":"agent_settled","aborted":false}`, `exitCode: 0`; expected
   reason `usage-limit`. Run `direct_vectors`; it must fail first.
2. In `direct/mod.rs`, read the last error event among the trailing events (skip a final settle or end event
   that carries no error) instead of the last event alone, and classify a 402 or out-of-credits message found
   there as `UsageLimit`, the same answer the stderr path gives. Do not add a reason.
3. In `supervise.rs` `direct_reason`, drop the non-zero exit condition: read the tails whenever the run
   `exited` with no outbox result. Keep "a result in the outbox always wins".
4. Add one case to `supervise_lifecycle.rs`: an exit-0 run whose stdout capture holds the step 1 tail and no
   outbox result gets the receipt reason `direct:blocked:usage-limit`; the existing exit-0 success case still
   gets none.

## Verify

`cargo test -p fgos-agent-protocol --test direct_vectors` and `cargo test -p fgos-run-supervisor --test
supervise_lifecycle` pass; every existing vector keeps its answer.

## Rollback

`git revert <sha>` of this phase's squash commit.
