# Phase 13: The addon leaves the git package; tier-2 model rows

Capability: `code:implement`. Wave 4, after phases 1-12, because it moves paths they edit. Row: `p-siokth5z3p`; scan
defects D1, D5 and D6.

## Inputs

- `plan.md` Outcome 13, criterion 14; the row (Done when: no stack T5 or ring dispatcher exception, "it lives in its
  own component or the execution seam"); `scan-tier-2.md` D1, D5, D6.
- `packages/git/node-addon/Cargo.toml` (crate name `fgos-node-addon`) links 19 path crates:
  - tiers 0-2: git, holder-lock, process, identity, durable-file, canonical-json, yaml-doc, config, write-scope, graph;
  - higher tiers: event-store, session-host, agent-protocol, run-supervisor, execution, checkout, run-result.
- References to the path, traced with `rg -l 'packages/git/node-addon|node-addon/src|\.\./node-addon'`:
  - `Cargo.toml`, `packages/git/rust/src/driver.rs:3582`, `test/architecture.test.mjs:1764,1803,1809,2510`;
  - `packages/component-authority/model/components.yaml:308-317`, and 11 door rows under
    `packages/component-authority/model/doors/`;
  - `domains/coding/slice-kinds.yaml:64`, and the docs listed in this phase's files.
- Paths that do not change: builds go by crate name (`scripts/run-tests.mjs:44`, `scripts/git-addon.mjs`,
  `scripts/lib/git-addon-stage.mjs`), and `src/native/door.mjs` and release staging go by the release manifest.
- `components.yaml`: session-rotation's `spec` (785) and git's `paths`. `docs/platform/session-host/spec.md` §8 covers
  rotation. `docs/platform/git/spec.md:8` holds the Implementation line.
- Door row `the-node-addon-never-links-the-execution-engine.yaml`: the moved addon must not link
  `packages/execution/engine`.

## Files it may write

`packages/git/node-addon/**` (removed), `packages/execution/node-addon/**`, `Cargo.toml`, `Cargo.lock`,
`packages/git/rust/src/driver.rs` (the path string only), `test/architecture.test.mjs`,
`packages/component-authority/model/components.yaml`, `packages/component-authority/model/doors/**`,
`domains/coding/slice-kinds.yaml`, `docs/platform/git/spec.md`, `docs/platform/component-boundary.md`,
`docs/platform/config/spec.md`, `docs/platform/graph/spec.md`, `docs/platform/README.md`,
`docs/platform/write-scope/spec.md`, `docs/platform/session-host/spec.md`, `docs/reading-map.md`, and its report.

## Steps

1. `git mv packages/git/node-addon packages/execution/node-addon`. Fix the workspace member and every relative path in
   the addon's `Cargo.toml`, keep the crate name, and update `driver.rs:3582`.
2. Update every traced reference (architecture test, door rows, slice kinds, docs). Running `rg` for the old path then
   finds nothing outside plans and history.
3. Update the model, through `fgos authority declare update` where it serves:
   - the addon now falls under execution-core's `packages/execution/` path;
   - remove the git row's `T5-execution`/`dispatcher` exception, and move the hexagon `entry` exception on `lib.rs` to
     execution-core;
   - set session-rotation's `spec` to `docs/platform/session-host/spec.md`;
   - add `scripts/git-one-door-scan.mjs` and `scripts/lib/git-spawn-match.mjs` to git's `paths`.
4. Rewrite the git spec's Implementation line to match main: the census test and V-GATE exist, and Windows custody
   landed in `41ae7d036c`.
5. Prove the moved addon still loads with `cargo build -p fgos-node-addon` and `npm run fgos:dev -- version`.

## Verify

`cargo build -p fgos-node-addon`; `cargo metadata --locked`; `node --test test/architecture.test.mjs
test/git/native-load.test.mjs`; `npm run fgos:dev -- version`. Pass condition: criterion 14.

## Rollback

Revert the phase's merge commit. It is a pure move plus text edits.
