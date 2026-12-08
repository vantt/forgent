# Closing report

Date: 2026-12-08. The code landed on main through the land door (commit 5f48b8dfcd), so its gates ran on the merged tree.

| # | criterion | result |
|---|---|---|
| 1 | slot free while branch gates run | met: `slot_is_free_while_branch_gates_run` is in `packages/supervision/rust/tests/land.rs` on main |
| 2 | moved tip re-merges or re-gates | met: `moved_tip_outside_gates_lands_without_regating`, `moved_tip_in_gated_path_regates_on_new_tip` in the same file |
| 3 | fourth attempt gates under the slot | met: `fourth_attempt_gates_under_the_slot_and_lands` in the same file |
| 4 | specs state the new order | met: `docs/platform/supervision/spec.md` and `docs/platform/git/spec.md` on main |
| 5 | slot hold p50 under 30 s over one week (debt-ok) | named debt: measurable one week after the release carrying this plan (rc.14 and later); p-522xoxmaqm stays open for it unless the secretary closes it with the debt noted |
| 6 | full gate green on the integrated tree | met by the land door's gates on the merged tree; a single-run green gate is the work of plan 261208-1033 |

## Named debt
- Criterion 5: measure `result.data.slotHeldMs` of delivered branch lands from `.fgos/runtime/head-tickets/*` after the week and write `reports/slot-hold-week.md`.

## Found while closing
- Landing the three branches from fg-server took a night mostly because every branch needed merge main, census regeneration, `cargo fmt` and door-count fixes before its gate. No rule makes the author run these before hand-off; plan 261208-1033 phase 8 carries it, and the steps belong to the coding domain knowledge, not to the domain-free lead skill.
