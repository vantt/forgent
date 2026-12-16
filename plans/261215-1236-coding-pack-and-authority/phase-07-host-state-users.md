# Phase 7 — Host state users and old paths

**Re-plan 261217.** The clone and envelope moves (items 1-2) were done in phase 1 with their callers. Left here:
`portfolio.rs` area rule, `supervision.rs` + `fast_lane.rs`, `backlog-door.v1.json`, and their tests. Committed before
phase 2 (the host still links the crate until 2+6+8).

Wave 2: after Plan 1 lands; needs phases 1, 2, 5 merged. Owns the fast-lane check change (moved from phase 5). Same compile unit as phase 6 (disjoint files).

## Context links
- `apps/fgos/src/wiring/mod.rs:5-8` (authority modules), `apps/fgos/src/wiring/event_store_clone.rs` and its users
  (verified 2026-12-15: `identity_log.rs`, `mailbox_sync.rs`, `mailbox_body.rs`, `supervision.rs`, `mod.rs`;
  `authority_score.rs` leaves with phase 2; `main.rs` does not name it) — re-run
  `rg -n "event_store_clone" apps/fgos/src` on the rebased tree, since Plan 1 may add a user <!-- Updated: Validation Session 1 -->
- `apps/fgos/src/cli_presenter.rs:14-56` (envelope code moved by phase 1)
- `apps/fgos/src/wiring/portfolio.rs:17,78-140,700-810,1085-1125,1400-1410,1755-1776,1843`
- `apps/fgos/src/wiring/supervision.rs:5399-5407` on the harden tree (fast lane: model load with refusal
  `authority-model-unreadable`, and `fast_lane::check(.., &components)`); harden added ~390 lines elsewhere in this
  file (session verbs native), and its `event_store_clone` users moved to `:2751,:3171,:3457,:3509`
- Unchanged by harden (verified on union `97403f131f`): `portfolio.rs`, `event_store_clone.rs`, `identity_log.rs`,
  `mailbox_{sync,body}.rs`, `cli_presenter.rs`, `backlog-door.v1.json`, `tests/{backlog_add,portfolio_check,
  backlog_door_schema,backlog_door,session_write_publish,migrate_portfolio,portfolio}.rs`; the clone user set is the
  same as on main <!-- Updated: harden rebase 2026-12-15 -->
- `packages/work-item/contracts/backlog-door.v1.json` (`add` refusals list), `apps/fgos/tests/backlog_door_schema.rs:168`

## Requirements
1. `wiring/mod.rs`: drop `authority`, `authority_git`, `authority_model_dir`, `authority_score`, `event_store_clone`.
   Delete `apps/fgos/src/wiring/event_store_clone.rs`; every user imports `fgos_event_store::clone`.
2. `cli_presenter.rs`: delete the moved envelope items, import them from `fgos_host_runtime::envelope`.
3. `portfolio.rs`: delete `load_area_model`, `area_names_component`, `nearest_components_hint`, `area_refusal`, the
   open-row area check (~1085-1125) and the `area-not-a-component` filters (~801, ~1407); delete `open_row_areas`
   (its only caller left with phase 2) and `backlog_row_ids` if it has no other caller; keep `UNPLACED_AREA` as the
   default label (~707). No `fgos_component_authority` import.
4. `supervision.rs` fast lane: drop the model load (and its refusal `authority-model-unreadable`) and `components`;
   call `fast_lane::check(&row, &plans)`.
4b. `packages/supervision/rust/src/fast_lane.rs` (moved here from phase 5 so the signature and its one caller change
   together, after Plan 1 phase 5 has rewritten the generator in the same file): `check(row, plans)` (drop
   `components`, `:59-110`); `RowAreaNotAComponent` becomes `RowAreaMissing` (`row-area-missing`) for a `None` or blank
   area only, so the plan text never prints an empty area (RT-17); any non-blank label, `unplaced` included, is taken.
   Doc comments say the area is a free label printed into the plan. Edit the post-Plan-1 file.
   <!-- Updated: Plan 1 reconcile 2026-12-15 -->
5. `backlog-door.v1.json`: remove `area-not-a-component`, `area-model-unreadable` from `add` refusals; describe `area`
   as a free label ("choose one with `fgos coding authority locate`" for code rows).
6. `apps/fgos/Cargo.toml` already lost the dependency (phase 2); confirm no `fgos_component_authority` remains.

## Related code files (owned exclusively)
- Modify: `apps/fgos/src/wiring/mod.rs`, `apps/fgos/src/cli_presenter.rs`, `apps/fgos/src/wiring/portfolio.rs`,
  `apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/wiring/{identity_log,mailbox_sync,mailbox_body}.rs` (import lines), `packages/work-item/contracts/backlog-door.v1.json`,
  `apps/fgos/tests/{backlog_add,portfolio_check,backlog_door_schema,supervision_verbs}.rs`, and every test that
  compiles a moved or deleted wiring file by `#[path]`: `apps/fgos/tests/{backlog_door,session_write_publish,migrate_portfolio,portfolio}.rs`
  (RT-18; Plan 1 also edits `backlog_door.rs`/`session_write_publish.rs`: rebase first)
- Modify: `packages/supervision/rust/src/fast_lane.rs`, `packages/supervision/rust/tests/fast_lane.rs` (from phase 5;
  Plan 1 phase 5 edits both first)
- Delete: `apps/fgos/src/wiring/event_store_clone.rs`

## Tests
- `backlog_add.rs`: the two refusal cases (:402 `area-not-a-component`, :433 `area-model-unreadable`) retire
  (behaviour removed by decision); one existing accepting case gains an area that names no component
  (`a_row_with_any_area_label_is_recorded` — extend the existing happy-path test, not a new one).
- `portfolio_check.rs` (:1035-1075): the area-not-a-component cases retire (behaviour removed); dropped-row filter case
  that only existed for this rule retires with it.
- `backlog_door_schema.rs:168`: remove the `(PORTFOLIO, "area_refusal")` mapping (refusals and code agree again).
- `tests/fast_lane.rs` (owner of the check): retitle
  `a_row_not_open_or_already_in_a_live_plans_source_is_refused_by_name_and_any_area_is_taken`; the not-a-component
  assert becomes `Ok(())`; the no-area assert expects `row-area-missing`.
- `supervision_verbs.rs`: delete `seed_authority_model` (`:1021` on the harden tree, called at `:1058`) and its calls
  (the fast lane no longer reads a model);
  `fast_lane_lands_one_plan_commit_and_starts_one_lead…` stays the wiring owner, green without a model.
- `cli_presenter.rs`: its remaining tests unchanged.

## Verify (with phase 6 merged)
```bash
cargo build -p fgos
cargo test -p fgos-supervision --test fast_lane
cargo test -p fgos --test backlog_add --test portfolio_check --test backlog_door_schema --test supervision_verbs
cargo test -p fgos --bin fgos   # unit tests; apps/fgos has no lib target
rg -n 'fgos_component_authority|authority_model_dir|event_store_clone|src/wiring/authority' apps packages \
  -g '!packages/workflow/contracts/propose/**' -g '!packages/git/contracts/mutation-census.v1.json' ; test $? -eq 1   # recorded vectors; census regenerated in phase 10
```

## Done when
- `apps/fgos` builds without the authority crate, and every old path in it is deleted.
