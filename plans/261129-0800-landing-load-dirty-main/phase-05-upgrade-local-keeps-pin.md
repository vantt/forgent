# Phase 5: Upgrade from a local build keeps the pin

Honors D5 (§6.5): `fgctl upgrade --from <local build>` records the local release in `activation.json`, as
`--override-pin` already does, and leaves the tracked `.fgos/distribution.json` unchanged; a project `upgrade`
without `--from` still writes the pin. Criterion 5. Capability: `code:implement`.

## Inputs

- DISCUSSION §3 F12-F13; §6.5.
- `packages/distribution/rust/src/init.rs`: `upgrade_workspace_resolving` `:1753`, `upgrade_workspace` `:1795`,
  `upgrade_workspace_tagged` `:1803` (pin write near `:1632-1647`, `:1800`), the override record `:980-1060`,
  `:1157`; `pin_drift` / `pin_note` `:2299-2360`; unit tests from `:2680`.
- `docs/platform/packaging-distribution/spec.md` ~`:755-756` ("The pin records the tag", "Recovery override").
- `apps/fgctl/src/help.rs:41-61` (upgrade help says it writes the pin); `apps/fgctl/tests/cli_surface.rs:130`.
- `packages/distribution/rust/tests/pin_drift.rs`.
- Read `docs/platform/packaging-distribution/vision.md` first (install-setup-doctor gate).

## Files it may write

- `packages/distribution/rust/src/init.rs`
- `packages/distribution/rust/tests/pin_drift.rs`
- `apps/fgctl/src/help.rs`
- `apps/fgctl/tests/cli_surface.rs`
- `docs/platform/packaging-distribution/spec.md`
- `changelog.d/261129-0800-upgrade-from-local-keeps-pin.md`

## Steps

1. Impact upstream on `upgrade_workspace_tagged` and the pin writer; `rg -n 'upgrade_workspace' apps packages`
   (callers: `apps/fgctl/src/main.rs:219` and `init.rs`). Trace whether `fgos release run` reaches it with a local
   source; that is the writer of today's dirty pin in the main checkout (F13).
2. When the upgrade source is a local path (`--from <path>` or `FGCTL_FROM=<path>`, not a URL, not
   `FGCTL_VERSION`), do not write `.fgos/distribution.json`; record the release in activation with the existing
   override field set to a fixed reason that names the local build (reuse the `pinOverrideReason` record; no new
   field). A URL or tagged source keeps writing the pin as today.
3. Make sure `pin_drift`/`pin_note` read such an activation the way they read an `--override-pin` activation
   (intended, named), not as unexplained drift; extend `tests/pin_drift.rs` for that case.
4. Tests: in `init.rs` unit tests, `upgrade --from <local>` leaves the pin file byte-identical and the activation
   names the local release and the reason; `upgrade` from a tagged or URL source still rewrites the pin (existing
   test kept, not weakened).
5. `apps/fgctl/src/help.rs`: the upgrade help says a local `--from` leaves the pin; `cli_surface.rs` follows if it
   asserts that text.
6. `docs/platform/packaging-distribution/spec.md` ~755: "a local or URL source writes a digest-only pin" becomes
   "a URL source writes a digest-only pin; a local source writes no pin and records the release in the activation,
   as the recovery override does"; decision-history row citing `ds-ikrebviq4h` D5.
7. `changelog.d/261129-0800-upgrade-from-local-keeps-pin.md`: `- Changed: \`fgctl upgrade --from <local path>\`
   no longer rewrites the committed .fgos/distribution.json; it records the local release in the activation.`

## Verify

`cargo test -p fgos-distribution` and `cargo test -p fgctl --test cli_surface` green. Pass: the new local-source test
fails on the base tree (pin rewritten) and passes after.

## Rollback

`git revert` the phase commit; upgrade writes the pin again.
