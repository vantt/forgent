# Phase 1: Selector precision

Make `scripts/test-affected.mjs` select only what a change can really affect, without losing recall. Plan:
[plan.md](plan.md), criteria 1-5.

## Inputs

- `plans/261213-0816-narrow-test-evidence/reports/baseline-261213-selector-and-suite.md` (numbers to beat, baseline
  miss list) and `reports/measure-selector.mjs` (the measure; read its header).
- `plans/reports/audit-261213-0036-coding-domain-speed-audit/audit-3-tests.md` §3 (why 377 files are selected).
- `scripts/test-affected.mjs` (`affectedCrates`, `rustReach`, `selectFor`, `plan`), `scripts/lib/test-deps.mjs`
  (`changedCrateDirs`, `isRustSource`, `selectAffected`, `importerGraph`, `withImporters`, `normalizeDep`),
  `scripts/lib/test-dep-recorder.mjs`, `scripts/lib/git-addon-stage.mjs` (`gitAddonSourceDigest` line 16,
  `reuseGitAddon`, `ensureAddonForScript`, `inheritedManifestServes`), `scripts/run-tests.mjs` (`buildTestEnv`,
  `stageDoorManifest`).
- `src/git/inspect.mjs` `pathsAtRevision` (read a file at a commit through the git port; never raw git in scripts).
- Owning proof file: `test/scripts/test-deps.test.mjs`. Decision holder: `docs/platform/git/spec.md` §20, entry
  2026-12-10. How-to: `docs/how-to/use-fast-test-feedback-commands.md`.

## Footprint

`scripts/test-affected.mjs`, `scripts/lib/test-deps.mjs`, `scripts/lib/test-dep-recorder.mjs`,
`scripts/lib/git-addon-stage.mjs`, `scripts/run-tests.mjs` (only if step 2 needs the run to pass the digest),
`test/scripts/test-deps.test.mjs`, `docs/platform/git/spec.md`, `docs/how-to/use-fast-test-feedback-commands.md`.
No new `scripts/*.mjs` file (the `test/node-files-baseline.txt` guard).

## Steps

1. Rebase on `origin/main`. Find which test processes run `gitAddonSourceDigest`: record two CLI test files into a
   scratch log (`FGOS_TEST_DEP_RECORD_TO=.fgos/runtime/tmp/narrow-test-evidence/p1.jsonl node scripts/run-tests.mjs
   test/cli/fgos-return.test.mjs test/runner/spawn-worker.test.mjs`) and look for the crate-directory listings in the
   records; trace them to their caller (a test helper, a spawned script whose inherited manifest does not serve).
2. Stop the walk from being recorded as a test dependency, in this order of preference: (a) the walk does not run in
   test processes at all, because the digest the runner already computed reaches them (the staged door manifest the
   runner sets, or the digest itself carried in the run's environment through `buildTestEnv`); (b) if a test process
   must compute it, the recorder does not record reads made inside the fingerprint walk. Either way the digest stays
   the same function of the same files (`test/distribution/native-addon.test.mjs` keeps passing unchanged).
3. In `changedCrateDirs`/`affectedCrates`, a path under a crate's `tests/`, `benches/` or `examples/` directory is a
   test-only change: it adds the owning crate to the `tests` set (its own `cargo test -p` runs) and nothing to
   `artifacts` (no Node test is selected through `rust:<crate>`, no dependent crate is rebuilt). A path under `src/`,
   `build.rs`, `Cargo.toml` stays a source change.
4. Importer closure: follow an importer edge (file X imports changed file Y) only when the edge is new since the map's
   commit: X is absent at `map.sha`, or X's set of relative import specifiers at `map.sha` (read with
   `pathsAtRevision`) differs from X now. Edges that existed at recording time are already in every test's record
   (the recorder's module-load hook). A map with no `sha`, or a commit the port cannot read, follows every edge as
   today. Keep the "imports a changed module" reason for files reached this way.
5. Owning proofs in `test/scripts/test-deps.test.mjs`, one named test per behaviour: a crate `tests/` path is a
   test-only change (owning crate tested, no artifact, no `rust:` selection); a fingerprint read is not recorded (or
   does not happen in a test process); an importer edge present at the map's commit is not followed and a new one is.
   Extend existing tests where one already owns the function (`changedCrateDirs`, `withImporters`).
6. Measure against the live map (what can be shown before a re-recording): `M probe --paths
   apps/fgos/tests/backlog_door_schema.rs` (Node picks through `rust:fgos` gone; remaining picks are the old map's
   walk entries, expected to vanish in phase 8's recording), `M probe --paths src/cli/command-registry.mjs`, and
   `M recall --commits 60` (no new miss vs the baseline list). `M` is
   `node plans/261213-0816-narrow-test-evidence/reports/measure-selector.mjs`. Put the numbers in the unit result;
   phase 8 writes the measure report.
7. Record the settled facts: one dated entry appended to `docs/platform/git/spec.md` §20 (what the three rules are
   and why, with the baseline numbers), and update the how-to's `run` example (drop `-- --test-concurrency=6`; phase 3
   sizes it) and its paragraph on what selects a test.

## Verify

```sh
node scripts/run-tests.mjs test/scripts/test-deps.test.mjs test/distribution/native-addon.test.mjs test/architecture.test.mjs
node plans/261213-0816-narrow-test-evidence/reports/measure-selector.mjs recall --commits 60
node plans/261213-0816-narrow-test-evidence/reports/measure-selector.mjs probe --paths packages/supervision/rust/tests/land.rs
```

Pass: the test files are green; recall reports at least 282 of 290 with no miss outside the baseline list (or each
new one judged in the result); the probe names only `fgos-supervision` in `cargo test -p`.

## Rollback

Revert the phase's merge. The map in `.fgos/runtime/test-deps.json` is run output and keeps working with the old code
(no map format change in this phase).
