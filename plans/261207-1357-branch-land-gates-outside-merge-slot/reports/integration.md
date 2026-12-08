# Integration report (branch `branch-land-gates-outside-merge-slot`)

Built on `origin/main` 11398db701. Not landed, not released: fg-server2 does both.

## Criteria and their proofs

| # | criterion | proof |
|---|---|---|
| 1 | slot is free while branch gates run | `slot_is_free_while_branch_gates_run` in `packages/supervision/rust/tests/land.rs` |
| 2 | tip moved outside gates lands without re-gating; inside re-gates | `moved_tip_outside_gates_lands_without_regating`, `moved_tip_in_gated_path_regates_on_new_tip` (same file) |
| 3 | after 3 lost races the land gates under the slot | `fourth_attempt_gates_under_the_slot_and_lands` |
| 4 | spec states the new order | `docs/platform/supervision/spec.md` "Lead to land", `docs/platform/git/spec.md` (unslotted gate candidate) |
| 5 | slot hold p50 under 30 s | **named debt, not measurable yet.** After the release carrying this plan: head tickets `.fgos/runtime/head-tickets/*`, verb `land`, delivered branch lands, p50 of `result.data.slotHeldMs`. Earliest: one week after that release. |
| 6 | full gate green | **not run here** (see below) |

Extra proofs added after two independent reviews: `a_branch_land_that_adds_regenerated_files_never_releases_the_slot_between_its_steps`,
`a_land_whose_slotted_index_differs_from_the_gated_one_is_gated_again_on_the_final_bytes`,
`the_target_moving_before_the_slotted_prepare_is_read_again_without_spending_a_retry`,
`a_target_that_moves_under_every_slot_first_attempt_ends_after_sixteen_rereads_with_nothing_landed`, and in the git crate
`gate_candidate_needs_no_slot_and_leaves_no_chain`, `discarding_a_gate_candidate_never_acts_on_the_repository_the_environment_names`,
`a_gate_candidate_whose_builder_died_is_freed_and_a_live_builders_is_not`.

Spec versus code: the spec text was written before the code and re-read after the fixes; the "always finishes" claim was
softened to what is proven (a land can still end `land-retries-exhausted` if a target keeps moving under 16 slot-first
re-reads).

## Not done or not proven

- `npm test`, `cargo test --workspace` and `fgos release check` did not run: the three full gates were stopped by the
  system for low memory before any test ran. Crate-level results: `fgos-git` 498 passed, `fgos-supervision` 380 passed,
  `fgos --test session_write_publish` 7 passed (fresh target, `TMPDIR=/tmp/r`), clippy no new warnings.
- The concurrent-sweep race of gate candidates and the `slotHeldMs` of a lost-race prepare are covered sequentially or
  documented, not asserted under real concurrency.
- `fgos git recover` does not sweep dead gate candidates (that code is in `incidents.rs`); the land door's closing step does.
- Same-file overlaps: phase 9 of `261205-1653` (cargo test gate in `packages/supervision/rust/src/land.rs`) was not
  applied; the umbrella's phase 8 edits `packages/git/rust/src/land.rs`; `apps/fgos/src/wiring/supervision.rs` has the
  one-line `slotHeldMs` addition. `mutation-census.v1.json` needs regenerating after any merge.
- Stale binary trap: use a fresh `CARGO_TARGET_DIR` for the gate (the shared one once linked old code).

## Existing test changed

`a_claim_that_finds_the_merge_slot_held_past_its_budget_is_refused_with_the_bytes_untouched_and_main_clean`
(`apps/fgos/tests/supervision_verbs.rs`): its slot holder was a branch land with a slow gate, which no longer holds the
slot (the point of this plan). The holder is now a `land --paths` land with the same slow gate (a paths land keeps the
slot across its whole run, `land.rs` `land_paths`; spec "Lead to land"), started by the new helper
`start_slow_gate_land`, which waits for the gate's marker instead of a fixed sleep. Assertions kept: refused, code
contains `busy`, waited under 10 s, bytes untouched, no claim commit. One moved: "main clean" was `status --porcelain`
empty; it is now exactly `?? note.txt`, the holder's own uncommitted path (the paths land commits after its gate), so the
claim still adds nothing to the checkout. New test
`a_claim_made_while_a_branch_land_runs_its_slow_gate_is_not_refused_and_commits_within_its_budget` proves the new
behaviour (claim answers `claimed`, under 10 s, planner on origin) with the same helper. Conflict note: plan
`261207-1726` edits the first test too (`--wait-ms 2000` on the claim); this edit changes only its setup and one status
assertion, so the merge should be a small hunk conflict.
