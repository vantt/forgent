# Phase 4: an adapter declared in configuration

Capability: `code:implement`. Implements D10, D20, P12. Part of criterion 12.

## Inputs

- `test/adapter.rs` and the `verify.tests.<adapter>` keys from phase 1. Discussion section 3 row 38 and section 6.

## Files

`domains/coding/rust/src/test/adapters/declared.rs`, `domains/coding/rust/tests/declared_adapter.rs`,
`domains/coding/rust/tests/fixtures/declared/**`.

## Steps

1. `list`: run the declared words with no shell; each output line is one test. A failed or empty list is refused by name,
   never a green run of nothing.
2. `run`: replace `{report}` with the JUnit path, `{parallel}` with the number of tests at once, and `{tests}` with the
   chosen tests, or with nothing for all of them. A command without `{tests}` always runs everything.
3. No `inputs`: every test runs on every change, and the reason says so. Declared `inputs` (globs, for all tests or per
   test) narrow the choice and count as the complete list.
4. Fixture: a small shell project with a list script, a runner that writes JUnit, one green, one red and one skipped test.

## Verification

`cargo test -p fgos-coding --test all declared_adapter_`. Pass: green, with a result per test and no Rust or Node in the
fixture.

## Rollback

Revert the phase merge.
