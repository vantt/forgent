# Check Contract and Eval Suite Golden Fixtures

Golden fixtures for `packages/execution/contracts/check-contract.v1.json` and
`packages/execution/contracts/eval-suite.v1.json`, owned by
`packages/execution/rust/tests/check_contract.rs`.

## Valid contracts (one per checker kind)

| File | Kind |
|---|---|
| `valid-command.json` | `command` |
| `valid-assert.json` | `assert` |
| `valid-trace.json` | `trace` |
| `valid-state.json` | `state` |
| `valid-judge.json` | `judge` |
| `valid-human.json` | `human` |

## Valid suite

| File | Purpose |
|---|---|
| `valid-suite.json` | Regression suite referencing `fixture-command`, inline contract, and `shouldTrigger: false` case |

## Malformed fixtures (one per refusal code)

| File | Expected refusal code |
|---|---|
| `invalid-check-kind-unknown.json` | `check-kind-unknown` |
| `invalid-check-field-missing.json` | `check-field-missing` |
| `invalid-check-id-duplicate.json` | `check-id-duplicate` |
| `invalid-suite-k-invalid.json` | `suite-k-invalid` |
| `invalid-suite-contract-unknown.json` | `suite-contract-unknown` |
| `invalid-source-duplicate.json` | `source-duplicate` (duplicates `fixture-command` across sources) |
