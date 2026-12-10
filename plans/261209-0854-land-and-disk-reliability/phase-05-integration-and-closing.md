# Phase 5: Specs, row closes and integration

Parked: release check c-4520-1796862654627 on integrated tip afd09f1868 (branch land-and-disk-reliability/p05-int) is red from main itself after the work-item contracts v2 commits deac0c4bff and f81aae17c4 (missing work-item-vocabulary.v2.json in copied test payloads; discovery stage triage vs shaping); lifts: plans/261125-2137-domain-agnostic-item-component

Capability: `code:test` plus documentation. Acceptance criteria 8 and 9. Wave 3, depends on phases 1 to 4.

## Inputs

- The commits of phases 1 to 4 on their branches; `plans/261209-0854-land-and-disk-reliability/plan.md` (row table).
- `docs/platform/supervision/spec.md` (land regeneration, gates, disk sweep sections and "Lịch sử quyết định"),
  `docs/platform/packaging-distribution/spec.md` (cargo targets, head targets), `docs/platform/run-supervisor/spec.md`
  (release-check checkout reaper). Read each before writing; find the existing paragraph with `fgos doc locate` and grow it.
- Commit 908849d6b7 (the `cargo test {crates}` land gate) and the commit that added `cargo fmt --all` to
  `land.regenerate` (`git log -S'cargo fmt --all' -- .fgos/config.yaml`) for the two dropped rows.
- `plans/backlog/p-<id>-*.md` for the six rows; `plans/backlog.md` is regenerated at land, never hand-edited.

## Footprint

`docs/platform/supervision/spec.md`, `docs/platform/packaging-distribution/spec.md`,
`docs/platform/run-supervisor/spec.md`, `plans/261209-0854-land-and-disk-reliability/reports/closing.md`,
`plans/backlog/p-emk3d4batf-*.md`, `plans/backlog/p-pxkuwxapom-*.md`, `plans/backlog/p-sejldapfcy-*.md`,
`plans/backlog/p-zq4qwimpfz-*.md`, `plans/backlog/p-ljaclc576t-*.md`, `plans/backlog/p-y36wy2jlhv-*.md`.

## Steps

1. Merge the phase branches into one integration worktree; resolve conflicts in `land.rs`, `supervision.rs` and the
   test files by keeping both sides (the overlaps with other plans are listed in `plan.md`).
2. Specs, one settled fact each, in the existing paragraph: the land records only regenerated files whose bytes differ;
   the land target choice (the option phase 2 chose, with its measured cost); a head cargo directory carries the
   marker and a closed head is reaped after `cleanup.ttlDays`; a sweep failure names checkout and refusal. Add a
   decision-history line to the supervision spec for the compile-isolation choice.
3. Run the full gate once on the integrated tree: `fgos release check --worktree <integration worktree>` (host step,
   lead). Run `fgos worktree targets --json` before and after and `fgos worktree targets --reap --json` once (host
   steps); record sizes and freed bytes in `reports/closing.md`.
4. Row dispositions. Each of the six rows gets its status and the fixing commit in one closing land: p-emk3d4batf,
   p-pxkuwxapom, p-ljaclc576t, p-y36wy2jlhv done with their phase commits; p-sejldapfcy done with 908849d6b7;
   p-zq4qwimpfz done with the `land.regenerate` format commit and the phase 1 commit. A debt left by a `[debt-ok]`
   criterion goes under `## Named debt` in `reports/closing.md`, one item per debt naming its row id (and that row is
   listed in `keepOpen` of `plan.md`).

## Verify

`npm test` and `cargo test --workspace` green on the integrated tree, and `fgos release check --worktree <path>`
passes (ticket id in `reports/closing.md`). `node scripts/plan-contract-check.mjs --plan plans/261209-0854-land-and-disk-reliability`
passes. Pass condition: both green and every row shows its disposition.

## Rollback

`git revert` the integration commit; row files return to `proposed`. Phase commits are reverted one by one if a gate
failure names one.
