# Phase 7: Retire the sweep verb

Delete `fgos backlog classify` and everything that only it used (decision D6). The code may be written on the plan branch while phase 6 waits for a release; it lands only after phase 6 has reported its result (owner, in chat, 2026-12-23).

## Inputs

- Every reference: `rg -n "backlog_classify|value_classify|\"classify\"" apps packages core test docs --glob '!docs/history/**'` (the convention component has its own unrelated `classify`; leave it).
- The commits that added the verb, for the list of touched files: `git show --stat 8ac8d89a6e af175afd2e 6624540511 adc54bd7a3`.
- Contracts and census that name it: `packages/work-item/contracts/backlog-door.v1.json`, `packages/host-runtime/contracts/command-manifest.json`, `command-routes.json`, `packages/session-host/contracts/head-permissions.v1.json`, `packages/git/contracts/mutation-census.v1.json`, `test/rust-host/fixtures/store-declaration-vectors.json`.
- Other callers of `row_texts` in `apps/fgos/src/wiring/backlog_host.rs` (backlog row p-v2i3sc3oa2): if none remains, delete it too.

## Files this phase may write

`apps/fgos/src/wiring/backlog_classify.rs`, `apps/fgos/src/wiring/value_classify.rs`, `apps/fgos/src/wiring/choose.rs`, `apps/fgos/src/wiring/mod.rs`, `apps/fgos/src/wiring/portfolio.rs`, `apps/fgos/src/main.rs`, `apps/fgos/tests/value_classify.rs`, `apps/fgos/tests/all.rs`, `apps/fgos/tests/backlog_door.rs`, `apps/fgos/tests/backlog_door_schema.rs`, `apps/fgos/tests/choose_verb.rs`, `packages/work-item/contracts/backlog-door.v1.json`, `packages/host-runtime/contracts/command-manifest.json`, `packages/host-runtime/contracts/command-routes.json`, `packages/session-host/contracts/head-permissions.v1.json`, `packages/git/contracts/mutation-census.v1.json`, `test/rust-host/fixtures/store-declaration-vectors.json`, `apps/fgos/src/wiring/backlog_host.rs`, `core/choice/kinds.yaml` (a comment names `value_classify.rs`), `docs/platform/work-state/spec.md` (two mentions of the deleted file)

## Steps

1. Delete the two wiring files and their module lines, the route in `main.rs`, `portfolio.rs` and `choose.rs`, and the `classify` subcommand entries in the contract, manifest, routes, head permissions and the declaration vector.
2. Delete the tests that only proved the verb, naming for each the test that now owns the behaviour: the facts-through-set behaviour is owned by the phase 2 add tests, the kind answers by the phase 3 choose tests, the retry on `lock-busy` is gone with the verb (it lives in the backfill script, which is not committed). Say in the commit which tests were retired and why.
3. Remove the fact sink of the retired code only; the `--fact-source` flag of `backlog set` and `decide` in `SOURCES` stay, because more than 440 stored facts carry it and the backfill uses it.
4. Regenerate the mutation census with `node scripts/git-one-door-scan.mjs --write-census`; do not hand-edit it.
5. Search again for the references of the Inputs section; any hit outside plans, history and archive is removed or explained.

## Verify

`cargo test -p fgos` and `fgos coding test run --base <branch point>` green with no new red against the branch point; `fgos backlog classify` answers an unknown-subcommand refusal.

## Rollback

`git revert` of the phase commit restores the verb; the backfilled facts remain.
