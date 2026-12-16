# Phase 8 — Verb data, Node callers

**Re-plan 261217.** Node is gone: no `command-registry.mjs`, `decision-index.mjs`,
`subcommand-flag-drift.test.mjs`, or native/Node split in `cli-entry.mjs` (requirements 3, 5, 7 are moot). The route
row has no `route_kind`: `{"selector":"coding","pack":"coding","owner_path":"domains/coding/pack.yaml",
"compatibility_tests":["apps/fgos/tests/pack_route.rs"],"store":"none"}`. Left: the two JSON files,
`explain-command-route.mjs` (+ `test/rust-host/command-routes.test.mjs`), `plan-contract-check.mjs` (+ test),
`test/architecture.test.mjs`, `confinement_policy.rs` fixture strings. Committed with phases 2 and 6.

Wave 2: after Plan 1 lands (Plan 1 edits the same two data files); needs phase 2's `pack.yaml` text.
<!-- Updated: harden rebase 2026-12-15 - rewritten: harden `2a167d7ad7` made the verb manifest and route table
hand-edited data and deleted the generator, its annotations file and its drift check -->

## Context links
Line numbers are the harden end state (union tree `97403f131f`).
- `packages/host-runtime/contracts/command-manifest.json:1010-1190` (the `authority` entry) and
  `packages/host-runtime/contracts/command-routes.json:68-…` (the `authority` row, `route_kind: native`,
  `operation_id: authority.locate`, `subcommand_flags` per sub): hand-edited data host-runtime owns
- `src/cli/command-registry.mjs` (61-line loader; `entryOf` sets `native: true` only for `route_kind == "native"`;
  `isNativeInvocation` `:59` is the Node payload's host-only gate)
- `scripts/explain-command-route.mjs:43-48` (prints `operation_id` or `legacy_payload` by kind) and its test
  `test/rust-host/command-routes.test.mjs` (75 lines: explain cases only)
- `test/cli/fgos-manifest.test.mjs:62` (every entry with `native !== true` must have a Node `runVerb` case),
  `test/cli/subcommand-flag-drift.test.mjs:192` (pinned NATIVE list, contains `authority`)
- Node callers of the verb: `scripts/plan-contract-check.mjs:421-442` (`invokeHost(['authority','model','--json'])`,
  `['authority','check','--plan','--input','-','--json','--dir',…]`) and its test
  `test/scripts/plan-contract-check.test.mjs:652` (asserts the source text `invokeHost(['authority', 'model', '--json'])`),
  `test/architecture.test.mjs:38-40`, `src/report/decision-index.mjs:32-40`
- `test/helpers/cli-entry.mjs:17-18` (host for `native` and for native sub-verbs; Node for everything else)
- Fixture strings: `packages/execution/engine/tests/confinement_policy.rs:1250-1340` (`fgos authority render` inside
  regenerate-chain fixtures; Plan 1 also edits this file for `land` → `verify`)
- The invariants these files must keep are unit tests in `apps/fgos/src/routing.rs` and `help.rs` (phase 6 owns them
  and extends them for `domain-pack`)

## Requirements
1. `command-manifest.json`: delete the `authority` command; add one command `coding` with the manifest's required
   keys and no `subcommands`: `invoke: "fgos coding <verb> [<sub>] [flags]"`, description "Coding domain pack verbs
   (binary fgos-coding). `fgos --help coding` lists them from domains/coding/pack.yaml.", `parameters` an empty object
   schema, `examples` (`fgos coding authority check --diff origin/main`, `fgos --help coding`), `touchesState: false`,
   `externalEffect: false`, `paginated: false`, `deprecated: null`. Keep the file's existing order and formatting
   (it is embedded byte-for-byte by `help.rs`, whose `--json` test compares the re-serialised text).
2. `command-routes.json`: delete the `authority` row; add the `coding` row of the interface contract
   (`route_kind: domain-pack`, `pack`, `owner_path`, `compatibility_tests`, `store: none`).
3. `src/cli/command-registry.mjs` `entryOf`: `native` is `true` for `route_kind` `native` **or** `domain-pack`, so
   `isNativeInvocation` keeps the Node payload from serving `coding` (a direct `node bin/fgos.mjs coding …` refuses as
   for native verbs) and `fgos-manifest.test.mjs:62` needs no Node case. Comment the reason in one line.
4. `scripts/explain-command-route.mjs`: print `pack: <name>` for `domain-pack`; one case in `command-routes.test.mjs`.
5. `test/cli/subcommand-flag-drift.test.mjs:192`: remove `authority` from the pinned NATIVE list (`coding` has no
   `subcommands`, so it is not in that list).
6. Node callers use `['coding','authority',…]`; `plan-contract-check.test.mjs:652` asserts the new source text. No
   behaviour change otherwise.
7. `test/helpers/cli-entry.mjs`: `domain-pack` → `host` (RT-18).
8. Confinement fixture strings: `fgos authority render` → `fgos coding authority render` (arbitrary chain examples;
   keeps AC4's grep clean). Edit the post-Plan-1 text.

## Related code files (owned exclusively)
- Modify: `packages/host-runtime/contracts/command-manifest.json`, `packages/host-runtime/contracts/command-routes.json`,
  `src/cli/command-registry.mjs`, `scripts/explain-command-route.mjs`, `test/rust-host/command-routes.test.mjs`,
  `test/cli/subcommand-flag-drift.test.mjs`, `scripts/plan-contract-check.mjs`, `test/scripts/plan-contract-check.test.mjs`,
  `test/architecture.test.mjs`, `src/report/decision-index.mjs`, `test/report/decision-index.test.mjs` (only if it
  asserts the argv), `packages/execution/engine/tests/confinement_policy.rs`, `test/helpers/cli-entry.mjs`
- Gone since harden (no longer in this phase): `scripts/export-command-selectors.mjs`,
  `packages/host-runtime/contracts/command-route-annotations.json`

## Tests
- Route and manifest shape: owned by `routing.rs`/`help.rs` unit tests (phase 6 extends them); they run against this
  phase's data once 6 and 8 are merged.
- `fgos-manifest.test.mjs` (owner of registry key sets and Node dispatch parity): unchanged; stays green because the
  loader reports `coding` as native.
- `command-routes.test.mjs` (owner of `explain-command-route`): one case for `coding` printing `route_kind: domain-pack`
  and `pack: coding`; extend the existing selector case, no new file.
- Callers' existing tests stay owners; only argv assertions change.

## Verify
```bash
node scripts/run-tests.mjs test/rust-host/command-routes.test.mjs test/cli/fgos-manifest.test.mjs test/cli/subcommand-flag-drift.test.mjs test/cli/command-registry.test.mjs test/scripts/plan-contract-check.test.mjs test/report/decision-index.test.mjs
cargo test -p fgos --bin fgos -- routing:: help::   # with phase 6 merged: the invariants over this phase's data
cargo test -p fgos-execution-engine --test confinement_policy
```

## Done when
- The route table has one `coding` row and the manifest one `coding` entry, no `authority`; every Node caller says
  `coding authority`; the loader never lets the Node payload serve `coding`.
