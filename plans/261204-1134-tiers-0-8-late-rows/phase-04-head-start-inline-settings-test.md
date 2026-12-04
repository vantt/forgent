# Phase 4: The inline settings branch of head start is tested

Capability: `code:implement`. Wave 1. Row: `p-v5qrb4kymb` (T3, session-host).

## Inputs

- `src/session-host/head-start.mjs` near 408-417 (the `--settings=<json>` branch); `test/session-host/head-start.test.mjs`
  near 328 (covers only the two-argument form).

## Files it may write

`test/session-host/head-start.test.mjs`, its report.

## Steps

1. Add one case for `--settings=<json>` beside the two-argument case, asserting the same outcome.
2. If the case shows a defect, report it; do not change `head-start.mjs` here (outside the footprint): the lead widens
   or opens a row.

## Verify

`node --test test/session-host/head-start.test.mjs`. Pass condition: criterion 5.

## Rollback

Revert the phase's merge commit.
