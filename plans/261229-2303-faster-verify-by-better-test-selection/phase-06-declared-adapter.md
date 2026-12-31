# Phase 6: an adapter declared in configuration

Capability: `code:implement`. Implements D10, D20, P12. Part of criterion 12.

## Inputs

- The contract, keys and registration of phase 2. Discussion section 3 row 38.

## Files

As in the phase table.

## Steps

1. `list`: run the declared words with no shell; each output line is one test. A failed or empty list is refused by name.
2. `run`: replace `{report}` with the JUnit path, `{parallel}` with the number of tests at once, `{tests}` with the chosen
   tests, or nothing for all. A command without `{tests}` always runs everything.
3. No `inputs`: every test runs on every change, and the reason says so. Declared `inputs` count as the complete list.
4. Fixture: a shell project with a list script and a runner that writes JUnit: one green, one red, one skipped test.

## Verification

`cargo test -p fgos-coding --test all declared_adapter`. Pass: green with more than zero tests, a result per test, and no
Rust or Node in the fixture.

## Rollback

Revert the phase merge, later phases first.
