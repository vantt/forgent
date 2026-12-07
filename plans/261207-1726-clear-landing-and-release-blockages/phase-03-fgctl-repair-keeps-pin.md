# Phase 3: fgctl repair and file:// upgrades keep the pin

Capability: `code:implement`. Row: `p-b74au44z64`.

## Facts (main at 01ab020e9b)

- The plain `fgctl upgrade --from <path>` already keeps the pin. `choose_source` makes a path `Local`, and
  `upgrade_pin_policy(true)` returns no pin write plus `LOCAL_BUILD_UPGRADE_REASON`
  (`packages/distribution/rust/src/init.rs:1799`, :1823-1839, the guard at :1648). This landed in `dd43f091f2` and is
  proven by `packages/distribution/rust/tests/pin_drift.rs:159`. On fg-server2, `git status .fgos/distribution.json`
  is clean.
- `fgctl repair` (`init.rs:2185-2196`) calls `publish_and_tail` with `update_pin: true, pin_override_reason: None`. A
  repair or rollback to a previous local build (the release recipe's rollback is `fgctl repair`) rewrites the pin to
  an unpublished digest.
- `--from file://<dir>` is classed as `Url` (`packages/distribution/rust/src/fetch.rs:227-245`), so it takes
  `upgrade_workspace_tagged(..., false)` and rewrites the pin.
- `packages/distribution/rust/src/release_rows.rs:734` (`PIN_FIX`) still tells the user to "commit the moved
  .fgos/distribution.json".
- The local activation is already recorded in the ignored `.fgos/installation/activation.json` (`pinOverrideReason`,
  `init.rs:1634`; `.gitignore:45`).

## Files

`packages/distribution/rust/src/init.rs`, `packages/distribution/rust/src/fetch.rs`,
`packages/distribution/rust/src/release_rows.rs`, `packages/distribution/rust/tests/pin_drift.rs`,
`changelog.d/261207-1726-fgctl-repair-keeps-pin.md`.

## Steps

1. `repair_workspace` writes the pin only when the digest it restores equals the pinned or tagged digest. Otherwise it
   passes `update_pin: false` and carries the restored activation's `pin_override_reason`, or
   `LOCAL_BUILD_UPGRADE_REASON` when the activation has none.
2. A `file://` source resolves to `SourceChoice::Local` (the path after the scheme), so it takes the local-build
   policy.
3. `PIN_FIX` names the local-build override instead of telling the user to commit the moved pin.
4. Extend the owning test (`pin_drift.rs:159`, byte-identical check) with an upgrade then repair to a local build, and
   with a `file://` upgrade. The pin stays byte-identical and the activation names the reason.
5. Changelog fragment.

## Verify

`cargo test -p fgos-distribution --test pin_drift` and `cargo test -p fgos-distribution --lib` pass. The repair case
fails on the old code.

## Rollback

Revert the phase commit.
