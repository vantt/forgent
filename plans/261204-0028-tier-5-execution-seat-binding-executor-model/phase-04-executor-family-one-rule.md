# Phase 4: The executor family has one rule

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-fjjefjpk22`, `p-ktnutm4m2f`, `p-zxtqzvrpy3`.

## Inputs

- `plan.md` Outcome 4, criterion 4; the three rows (Done when).
- `packages/execution/rust/src/explain.rs:141-146` (`entry_family`) calls `family_of(.., None)`; bind uses
  `executor_family()` (`executor_model.rs:326-351`), which reads the command.
- `executor_model.rs:290-322`: `family_of` keeps a path command as its own family ("a kept difference");
  `packages/execution/contracts/executor-model.v1.json:206` carries `knownDefect`; spec
  `docs/platform/runner/contracts/executor-model.md` section 11.
- `executor_config.rs:203-207` falls back to `mounted_only` for any invocation id; `mounted_only` (113-118) checks
  only that the entry equals the default. In-file tests at `:353`.
- Tests: `tests/golden_executor_model.rs`, `tests/golden_bind.rs`.

## Files it may write

`packages/execution/rust/src/explain.rs`, `packages/execution/rust/src/executor_model.rs`,
`packages/execution/rust/src/executor_config.rs`, `packages/execution/contracts/executor-model.v1.json`,
`packages/execution/rust/tests/golden_executor_model.rs`, `packages/execution/rust/tests/golden_bind.rs`,
`docs/platform/runner/contracts/executor-model.md` (section 11 only), and its report.

## Steps

1. Explain reads the family through `executor_family`.
2. `family_of` reduces a path command to its program name; drop `knownDefect` from the vector and the "kept
   difference" from the spec's section 11.
3. The mounted-default fallback accepts only the mounted entry's own invocation id; any other is refused as today's
   unknown-invocation refusal.
4. Golden cases for all three.

## Verify

`cargo test -p fgos-execution`. Pass condition: criterion 4.

## Rollback

Revert the phase's merge commit.
