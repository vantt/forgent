# Phase 2: The timer names only the activated release and refuses `$`

Parked: code:implement binds deepseek-flash on this machine, which made no edit in 35 min on any wave-1 unit (gemini route has no herdr and no account; lane pool full at 9 units); lifts: q-ndntnkx57f

Capability: `code:implement`. Wave 1. Rows: `p-qqcf5lqqtn` (what is left: the tier-0 shim preference), `p-eya6aj5vkk`
(the Rust writer; the Node writer was deleted in `06800f2c02`).

## Inputs

- `plan.md` Outcome 2, criterion 2.
- `packages/distribution/rust/src/timer.rs`: refusals near 349-358 (`%`, control characters, test near 1602); `quote`
  near 381 (no `$` rule); the shim-first choice near 897-904 (test near 1892).
- The launcher's rule for which release runs (`packages/distribution/rust/src/launcher.sh`, `launcher.rs`): strict
  digest, absolute state root.
- `packages/component-authority/model/doors/managed-timer.yaml`.

## Files it may write

`packages/distribution/rust/src/timer.rs`, `packages/component-authority/model/doors/managed-timer.yaml`, its report.

## Steps

1. Make the timer unit name the release the machine store holds for the project's activation, by the launcher's rule,
   and never the project's tier-0 shim. Replace the shim-first test with one that pins the activated release.
2. Refuse a `$` in any interpolated value (one test). The spec line comes in phase 11.
3. Keep the `#[cfg(unix)]` gate; Windows is out of scope.

## Verify

`cargo test -p fgos-distribution timer`. Pass condition: criterion 2.

## Rollback

Revert the phase's merge commit; the old unit returns on the next `fgos init`.
