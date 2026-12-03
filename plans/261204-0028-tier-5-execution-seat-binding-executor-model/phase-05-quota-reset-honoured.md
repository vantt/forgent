# Phase 5: A provider's quota reset is honoured

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-aotskcx4ys`.

## Inputs

- `plan.md` Outcome 5, criterion 5; the row (Done when, Notes).
- `packages/execution/engine/src/accounts/fault.rs:9` `MAX_QUOTA_QUARANTINE_MS` = 24 h (from the port `4372c6fe0e`,
  2026-11-19, no owner decision), applied at `:143-163`; `accounts/state.rs:616`.
- The reset-hint parser: `packages/agent-protocol/rust/src/direct/mod.rs:404-440`; vectors in
  `packages/agent-protocol/rust/tests/direct_vectors.rs`. On 2026-12-03 Gemini's 429 named a reset about 123 h away
  and came out `resetKnown: false`.
- Evidence of the stop text: `.fgos/assignments/unit-run-1796267152648-74e895ad/producer/{1,1-fb1,1-fb2}/runs/01/`
  (`provider-capacity-selection.json`, `result.json`); ignored by git: read it, write a synthetic fixture of the same
  shape, never copy account names or tokens.
- `packages/execution/rust/src/decide.rs` and `bind.rs`: decide never reads quarantine; the account state overlay is
  the reader bind already uses for readiness.

## Files it may write

`packages/execution/engine/src/accounts/fault.rs`, `packages/execution/engine/src/accounts/state.rs`,
`packages/agent-protocol/rust/src/direct/mod.rs`, `packages/agent-protocol/rust/tests/direct_vectors.rs`,
`packages/execution/rust/src/decide.rs`, `packages/execution/rust/src/bind.rs`,
`packages/execution/engine/tests/accounts.rs`, `packages/execution/rust/tests/golden_decide.rs`, and its report.

## Steps

1. Parse Gemini's `RESOURCE_EXHAUSTED` reset wording (a vector from the synthetic fixture).
2. A parsed reset quarantines until that time, bounded at 7 days; an unparsed one keeps today's default.
3. `decide` and `bind` skip an executor whose every account is quarantined, with the reason in `explain`.
4. Tests: the multi-day replay, the 7-day bound, and decide skipping a fully quarantined executor.

## Verify

`cargo test -p fgos-execution-engine -p fgos-execution -p fgos-agent-protocol`. Pass condition: criterion 5.

## Rollback

Revert the phase's merge commit.
