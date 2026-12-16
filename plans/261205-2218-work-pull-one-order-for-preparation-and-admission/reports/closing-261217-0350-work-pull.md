# Closing report: one pull order for preparation and admission

Branch `plan/work-pull-impl` (worktree `forgent-worktrees/wpull`), branch point `f8070aa287`. The plan stays `ready`
and claimed; this session ran no `fgos backlog claim|set|checkpoint` and no `fgos land`.

## Commits

| Phase | Commit | What |
|---|---|---|
| re-plan | `a4897ce4ba` | Base to `f8070aa287`; phase 7 done by harden-next-round; phases 5, 6, 8, 9 retargeted onto the Rust host and the workflow seam. |
| 4 | `cd0f939f90` | `pull_order.rs`: the key chain (P0 with its dependencies, flow-blockers by work freed, goal-less slot, goal order, age), the ceiling gate per stage, the two reminder facts. |
| 5 | `74bafafba0` | Admission by the item's ceiling (`held-no-ceiling`, `held-ceiling:<stage>`; fast lane exempt) in pull order; `portfolio::order`, `origin_month`, `Admission::origin_floor` and `supervisor.originFloor` deleted; `backlog_host::view` is the one read of the record. Cutover lists in `reports/`. |
| 6 | `e66dc91660` | Preparation pull feeds the keeper's seam (settled discussion -> planner, open -> shaper, bare item -> `item:init`), replacing the "every settled discussion no plan names" feed; `pull_notice.rs` raises `owner-notice` events; `pull-jump` events closed by the watcher; `supervisor.goalListMinActive` / `goalListReviewDays`. |
| 7 | none | Done by harden-next-round (`ff458fddbb`, `c59e306753`, `84d165f7ae`). |
| 8 | `d78cb18c73` | Supervision spec (1.2, Plan row, Pull order, Preparation pull, Pull reminders, D-ADR0095), referee spec caller, supervisor skill and its pin test. |
| 9 | `d02a43a93b` + this commit | Census regenerated; `reports/integration.md`, this report. |

## Tests

- `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`: green.
- `cargo test --workspace`: 6264 passed, 1 failed (`mailbox_body` load flake, green alone), 16 ignored. No new red.
- `npm test`: 1596 tests: 1592 passed, 2 failed. The citation-drift red was this plan's own spec text and is fixed (26/26 after); the agent-hooks red is the addon-digest flake, green alone. Details in `integration.md`.
- New proofs: 7 in `tests/pull_order.rs`, 6 in `tests/wake.rs` (3 ceiling/order, 3 reminders), 1 wiring seam test.
- Retired (behaviour removed by D20 or replaced), each named with its owner in the phase commits:
  `order_sorts_by_priority_then_created_then_dir`, `plans_from_the_origin_month_floor_on_come_first_whatever_their_priority`,
  `a_ready_fast_plan_is_ordered_before_a_normal_plan_of_the_same_priority_only`,
  `a_non_urgent_plan_keeps_the_ordinary_priority_then_name_order` (became the age-then-name test),
  `the_seam_is_fed_each_ready_plan_and_each_settled_discussion_no_plan_names`.

## Steps for the landing session (host steps, criterion 10)

Run before landing phase 5, from the main checkout, as listed in `reports/cutover-items.json`:
1. For each of the 8 plans under `mint`: `fgos backlog add --input -` with the given input, then
   `fgos backlog link <new id> --source plans/<dir>/plan.md`.
2. For each of the 5 entries under `setCeiling`: `fgos backlog set <item> --ceiling execute`.
3. Write `reports/cutover-admittable-after.txt` from `fgos supervisor plans --json` (admissible dirs) with the new
   host and compare with `cutover-admittable-before.txt` (today: this plan alone).

Without step 2, every normal ready plan is held `held-no-ceiling` once this lands (that is D14, not a bug).

## Deviations

- Fast-lane plans keep their owner-invoked door without the ceiling hold (the row is the owner's act).
- Reminders are `owner-notice` queue events that the supervisor asks from, not direct `questions ask` calls: the
  watcher/wake process has no caller identity to ask with. The goal-list notice uses the ref
  `work:goal-list#pull-goal-list`.
- Two new config keys, `supervisor.goalListMinActive` (1) and `supervisor.goalListReviewDays` (30), carry D18's N and
  review period. The scene tests set `goalListMinActive: 0`.
- Criterion 2's owning proof is in `tests/pull_order.rs` and the wiring, not `tests/wake.rs`: since workflow
  chaining, preparation is fed through the keeper's seam.
- A "flow-blocker waiting across wakes" is a jump plan held for room (`held-max-leads`, `held-no-lane`, `held-low-*`)
  on two wakes, detected with a first-sight `pull-jump` mark; a flow-blocker item with no ready plan is not counted.
- `fgos doc locate` answered `partial: index starting`, so the spec edits grew the units the phase named.

## Behaviour the owner will see after landing

- P1-P3 no longer rank admission or preparation; only P0 jumps.
- A settled discussion that no plan names is planned only once an item it names has a ceiling of `plan` or later (no item an active plan names carries one today).
- With no goal list on the record, the first wake raises one goal-list owner notice; the pull goes on through the
  goal-less slot.

## Named debt

- Criterion 10 after-file: `[core]`, provable only after the landing session's host steps; owner: the landing
  session (main). Not a design gap.

## Owner decisions needed

None. Every point above fell inside D14-D21 and the re-plan.

## Frictions (not recorded through `fgos friction record`: it writes a tracked path in the main checkout)

- `TZ=Asia/Saigon` silently gives UTC on this machine; `Asia/Ho_Chi_Minh` works.
- `fgos convention path --plan` wants the bare directory name, not `plans/<dir>`.
- The skill text and changelog first named `fgos questions ask --ref`, a flag the verb does not have (ref is a field
  of the JSON input); caught by reading `--help`.

## Ideas (not built; for the owner to choose)

- The `supervisor plans` view shows `admissible: false` without the hold reason; adding the reason (already computed)
  would let the owner see `held-no-ceiling` without reading wake spans. Benefit: one read instead of a metrics query.

## Cutover done by the landing session (2026-12-17)

Minted, sourced to their plan and set to ceiling `execute`: p-s6sggnota4 (261106-1216), p-pijhji3bbt (261215-1236), p-cdntao532p (261215-1327, retitled to pass the near-duplicate check), p-i7e43pixcs (261117-0831), p-zigtvnhwgb (261122-2110), p-52qutnzrkv (261118-1117), p-vwx3tyruhf (261030-1029), p-juhjtvai27 (261021-1656). Ceiling `execute` set on p-f367pplkhu, p-xz3rns7o52, p-3ulx4375vx, p-ixrbglli5o, p-wrohrsasnp. `cutover-admittable-after.txt`, read with this branch's host, equals the before file: criterion 10 passes.
