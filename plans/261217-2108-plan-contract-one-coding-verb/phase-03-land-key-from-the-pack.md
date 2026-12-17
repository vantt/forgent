# The land door asks the pack manifest for the key

The land door reads `verify.regenerate.files`, a key of the coding pack, by name. Moving the key to a neutral section
was rejected: the config migration drops the old `land` section as retired, a new section would need a new protected
path, and the key would have to change on every machine in step with its release. The manifest ships with the binary
that reads it, so nothing goes out of step and no config file changes.

## Inputs

- `apps/fgos/src/wiring/land.rs` (`DERIVED_KEY` line 53, `derived_files` line 190, the module comment at line 7 that
  names the key), `apps/fgos/src/pack_exec.rs` (`shipped`, and `load_pack_rows`, which already walks every shipped
  pack).
- `packages/host-runtime/rust/src/packs.rs`, `packages/host-runtime/contracts/domain-pack.v1.json`.

## Files

As listed for phase 3 in the plan.

## Steps

1. Add the optional manifest key `generatedFiles` to the contract and to `PackManifest` (today: `name`, `version`,
   `binary`, `verbs`, `permissions`): a config path whose value is
   the list of files and globs the domain regenerates before land. An empty or non-string value is refused as
   `pack-manifest-invalid`.
2. Write `generatedFiles: verify.regenerate.files` in `domains/coding/pack.yaml`.
3. In `land.rs`, read that key from each pack the release ships (walk them as `load_pack_rows` does; no new
   enumeration) and join the lists; keep the read from the trusted main
   checkout and the refusal `land-config-unreadable`. No shipped pack, or no verified release, means no derived file,
   which only makes the overlap check stricter. An invalid manifest refuses the land. Start no process.
4. Test in `pack_release.rs` (from phase 2): a branch and main that both changed a generated file land; with a pack that names no
   key, the same land is refused `land-base-overlap`.
5. Update `docs/platform/land/spec.md` (the `derived` row and the decision history).

## Verify

`cargo test -p fgos-host-runtime` and `cargo test -p fgos --test all pack_route pack_release`;
`git grep -n 'verify\.regenerate\.files' -- apps/fgos/src` prints nothing; `fgos coding test run --base <commit before
this phase>` shows no new red.

## Rollback

Revert the phase commit.
