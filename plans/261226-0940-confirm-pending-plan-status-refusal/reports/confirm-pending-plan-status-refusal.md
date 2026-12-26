# Confirm pending plan status refusal

Commit tested: `6c0dc6e6fb6a234b082d2b064bea5ded44590e5b`

## Criteria
- Criterion 1: met — `plan check` exits 1 on `status: pending` listing accepted statuses and `write "draft"`, exits 0 on `draft`, and its owning test passes.
- Criterion 2: not met as worded — the owning test passes and the land itself (`land.rs`, the plan-file guard, consent) refuses no plan for its status word, but the relay in front of a lead's branch land refuses in the one case below.

## Tests
- `ORT_LIB_LOCATION="$(node -e 'import("./scripts/ort-static.mjs").then((m) => console.log(m.archiveDirectory()))')" cargo test -p fgos-coding --test all plan_check` (exit 0): `test result: ok. 44 passed; 0 failed; 0 ignored; 0 measured; 121 filtered out; finished in 0.46s`
  Owning test: `test plan_check::a_legacy_plan_fails_only_on_a_legacy_or_missing_status_and_a_named_one_warns_on_the_missing_marker ... ok`
- `cargo test -p fgos-land --test land` (exit 0): `test result: ok. 76 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 113.94s`
  Owning test: `test a_branch_land_lands_while_main_holds_an_invalid_plan_and_an_unknown_item_status ... ok`

## Live check (tree binary, with `--dir <tmpdir>` since the worktree has no `.fgos` ancestor)
- `status: pending` (`cargo run -q -p fgos-coding -- plan check <tmpdir>/plans/ak --dir <tmpdir>`, exit 1):
  `ERROR ak: status "pending" is not one of draft, ready, running, done, withdrawn; write "draft"`
  `WARN ak: legacy plan: no `contract: plan-v1` marker`
- `status: draft` (same command after changing `pending` to `draft`, exit 0):
  `WARN ak: legacy plan: no `contract: plan-v1` marker`
  `ok ak`

## Land status reads
- `packages/supervision/rust/src/plan_guard.rs` (`status_in`, called in `plan_file_change` when `rules.host` is true): asked only by the `Paths` arm of `plan_file_change_at` in `apps/fgos/src/wiring/head_relay.rs` (not the `Branch` arm) to keep a `running` plan's `host`; never refuses on status word.
- `apps/fgos/src/wiring/land.rs` (`running_plans`, called by `run_land`, `check_claim_kept`, `admitted_scope`, `record_land_attempt`): filters work-item record for `status == "running"` to resolve the served plan; never refuses on status word.
- `apps/fgos/src/wiring/land.rs` (`admitted_scope`) calls `fgos_supervision::portfolio::read_plan` (`packages/supervision/rust/src/portfolio.rs`) on `plan.md` at its claim base: `read_plan` returns `Err(PlanRefusal::StatusUnknown)` on an unknown status word, which `admitted_scope` turns into `None` with `.ok()?`, so `land_subject`/`land_consent` (`apps/fgos/src/wiring/human_gate.rs`) runs with `approved_scope: None`, decides on the diff alone, and can still refuse (for example `merge-consent-missing`), though never because of the status word.
- Head relay (read in source, not run): a lead's branch `land` -> `footprint_of` (`packages/run-supervisor/rust/src/head_relay.rs`) -> `HostPorts::plan_of_caller` (`apps/fgos/src/wiring/head_relay.rs`) first runs `plan_of_head` -> `plan_text_of_head` -> `resolve_plan` on `frontmatter_status` of every plan at the trunk tip (treating `done` and `withdrawn` as ended, any other word as live, and refusing `plan-not-found` if the lead's only matching plan is `withdrawn`), then calls `supervisor footprint` (`run_footprint` in `apps/fgos/src/wiring/supervision.rs`), whose `HostPortfolio::read_with_refusals` drops any plan `portfolio::read_plan` refuses (`StatusUnknown`), so `run_footprint` refuses `plan-not-found`; thus when the lead's own trunk `plan.md` carries an unknown word such as `pending`, its branch land is refused before `fgos land` starts, judging only the caller's own plan and not the plans the branch carries.
