# Phase 4: Split src/util to owning components

Backlog row: `p-3kjg52xfaa`.

## Inputs

- `plan.md`: decision P4, the Authority map move table, criteria 7 and 10.
- `src/util/*.mjs` (24 files at base `1b5507f44`), each file's header comment.
- `packages/component-authority/model/components.yaml`: the `platform-foundations` row and its `exceptions` (each
  `src/util/<file>` line carries the file's hexagon value), the target rows' `paths` and `exceptions`.
- `packages/component-authority/model/doors/*.yaml`: `allowed`/`debt` entries naming `src/util/` paths.
- Importers: `git grep -lE "util/<name>(\.mjs)?['\"]"` per file. `packages/git/contracts/mutation-census.v1.json`
  is regenerated at land; do not edit it.
- Spec §2.2 (`paths`, `exceptions`), §3.2 (`declare --update`).

## Files it may write

`src/**`, `bin/**`, `scripts/**/*.mjs`, `scripts/event-store/forge-probe.sh`, `test/**/*.mjs`, `.githooks/pre-commit`, `core/skills/_shared/plan-contract.md`
(names the YAML door path), `packages/component-authority/model/components.yaml`,
`packages/component-authority/model/doors/**`, `changelog.d/component-authority-util-split.md`.

## Steps

1. Delete the files no code imports: `agent-skill-dirs.mjs`; `format-bytes.mjs` and `format-duration.mjs` with
   `test/util/format-bytes.test.mjs` and `test/util/format-duration.test.mjs` (behaviour removed; say so in the commit).
2. For each file in the Authority map move table: `git mv` it to the `at:` path, rewrite every importer's specifier
   (relative paths recomputed), move its `exceptions` line from `platform-foundations` to the target row only when the
   file's hexagon value differs from the target's default, and update door `allowed`/`debt` paths. Ownership changes
   go through `fgos authority declare --kind component --update --row <file>` (paths of `domain-registry-loader`; the
   `exceptions` of each touched row), never by hand-editing structure the door validates.
3. After each group of moves run `npm run fgos:dev -- authority check --diff <phase base>`. A refused upward edge
   means the target sits above an importer: choose another existing owner at or below every importer, or keep the file
   with `platform-foundations` if it is a cross-cutting T0 leaf (decision P4). Record the final table in
   `plans/261209-1119-component-authority-every-stage/reports/phase-04-util-placement.md`.
4. Keep with `platform-foundations` only the cross-cutting T0 leaves (expected `slug.mjs`, `normalize-path.mjs`,
   `unique-tmp-tag.mjs`, `refuse-symlink.mjs`); its `paths` lists them file by file instead of `src/util/`, so a new
   file dropped into `src/util/` has no owner and fails coverage. A file refused everywhere that is not a T0 leaf is
   named debt with a backlog row (criterion 10).
5. Update prose that names a moved path in `core/skills/_shared/plan-contract.md` and in code comments; docs under
   `docs/` that cite a moved file are fixed only where `node scripts/doc-health.mjs` reports a broken path.
6. Changelog fragment.

## Verify

```bash
for f in capped-jsonl-log domain-compile domain-dirs fgos-file-registry format-lock-duration git-paths host-bin host-bin-path payload-root spawn-detached-fgos identity-mint session-identity release-binary-path release-targets start-context store-error yaml agent-skill-dirs format-bytes format-duration; do git grep -nE "util/$f(\.mjs)?['\"]" -- . ':!plans' ':!archive' ':!docs/history' ':!packages/git/contracts/mutation-census.v1.json'; done
npm run fgos:dev -- authority check --diff <phase base>
node scripts/run-tests.mjs test/architecture.test.mjs
npm test
```

Pass: the loop prints nothing (files kept by the placement report are dropped from the loop), the check exits 0, both
test runs green.

## Rollback

Drop the branch; after land, `git revert` the land commit (moves, importers and model rows revert together).
