# Phase 1 parked on the xai reviewer seat

Lead report, 2026-12-19 16:08 (Asia/Saigon).

## What ran

- The owner answered `q-jsbwoa4u76` with A and granted `work:p-zbv4rdykvd#validateApprove`; `fgos gate require` answers
  `granted`. The question is acked and the earlier park is lifted.
- The phase worktree had been removed while the phase was parked. It was recreated at the path the case is bound to,
  on the existing branch `261218-2326-fast-p-zbv4rdykvd/plan` (tip `529f28af16`, an ancestor of main with no commits
  of its own). The five footprint files are byte-identical between that tip and main, so the drift does not touch
  this change. `--base main` is refused `worktree-branch-tip-stale` when the branch exists at another commit, and the
  lead cannot delete a ref.
- The Rust owners still exist on main: `apps/fgos/src/help.rs` has `effect_labels_cover_the_four_cases` (line 929) and
  `the_whole_list_names_every_live_verb_with_its_effect_label` (line 1000), and `packages/canonical-json/rust/src/lib.rs`
  has `shared_vectors` (line 68). `test/rust-host/parity-cases/` still does not exist.
- `validate-plan`, solo (unit `unit-run-1797671007246-7168f513`): it passed, but `plan-validated` was refused
  `receipt-evidence-missing`. The claim scored none of the six reality-gate dimensions that
  `packages/execution/rust/src/run_result/evidence.rs` requires. The solo pattern also counted as an unlisted
  route, which spent the frame's last deviation.
- `validate-plan`, reviewed (unit `unit-run-1797671127505-9c679b69`), with the six reality-gate keys named in the
  prompt: the gemini producer passed with all six rows PASS. The reviewer seat bound xai (`grok-4.3`, account `vantt`
  via omp) and failed in 4 s with `credential refresh-ahead for xai/vantt (omp): failed (probe-failed)`. It did not
  fall over to openai, claude or gemini, although `runner.roles.reviewer.prefer` lists them after xai. This is the
  same failure as this morning's round (unit `unit-run-1797645882474-0ed9f693`).

## Why it stops here

Both remaining activities declare the `reviewed` pattern: `validate-plan`, then `implement-item`. Running either one
solo is an unlisted route, and the frame has no deviations left (2 dispatches and 2 writing dispatches remain). Until
the xai reviewer seat works, or bind skips xai, every reviewed seat in this project fails the same way.

The friction is recorded under the existing class `credential-provisioning-no-account-failover`
(`rnd:6296ca21f0b1af0d60c2cc13f14912b1`).

## What lifts it

The supervisor, through the coordination-help event raised for this plan. Either the xai login is restored, or the
account is quarantined (`fgos dispatch reconcile` or `fgos dispatch probe-account xai --record`, which the lead may not
run) so the reviewer seat binds openai next. The lead then re-runs `validate-plan` (reviewed), runs `implement-item`
(reviewed) in `/home/vantt/projects/forgent-worktrees/261218-2326-fast-p-zbv4rdykvd-plan`, reviews the diff with an
independent subagent, runs the pre-land verification of `domains/coding/AGENTS.md` and lands the branch.
