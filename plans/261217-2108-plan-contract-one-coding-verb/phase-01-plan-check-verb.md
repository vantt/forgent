# The verb and its rules

## Inputs

- `core/skills/_shared/plan-contract.md` (the contract) and `scripts/plan-contract-check.mjs` (the rules as they run).
- `test/scripts/plan-contract-check.test.mjs`: 65 cases, the list of behaviours to own.
- `domains/coding/rust/src/{cli,host,verify}.rs`, `domains/coding/rust/src/test/changes.rs` (changed paths),
  `domains/coding/rust/src/authority/` (the model and the placement check), `domains/coding/pack.yaml`.
  `src/test/plan.rs` is `fgos coding test plan` (test selection), not this verb; the new module is `src/plan/`.
- The Node check reads answered questions with one `fgos questions list --answered --json`; the pack already has a
  per-id reader (`questions show <id>` in `host.rs`). Reuse that reader; the verdict is the same.
- `plan.md`, "The contract the phases share".

## Files

`domains/coding/pack.yaml`, `domains/coding/rust/**` as listed in the plan, `reports/plan-check-parity.mjs`,
`Cargo.lock`.

## Steps

1. Add the verb `plan` with the sub-verb `check` and its flags to `pack.yaml`, and route it in `cli.rs`.
2. Write `src/plan/read.rs`: frontmatter through `fgos-yaml-doc`, the named sections, the phase table, the parked line.
   Statuses, priorities, columns, lanes and the `fastLane` limits come from
   `packages/supervision/contracts/plan-vocabulary.v1.json` by `include_str!`; copy none of them.
3. Write `src/plan/rules.rs`: every rule of `checkPlanDir`, with the same date gates and the same legacy-plan behaviour.
   The status judged is the one `--as` gives, else the file's.
4. Write `src/plan/fast_lane.rs` from `fast_lane_not_small` and its `PathKind` (`packages/supervision/rust/src/portfolio.rs`
   around line 1014), plus the two rules only the Node script has (no `declare:` row; Beyond the rule is `None.`).
   Report every broken rule. It must run in-process with no host call (`--only fast-lane`): the checkpoint asks it while
   holding the work-item write lock.
5. Reach the rest through what the pack already has: the authority model and placement check in process;
   `verify.regenerate.files` through `fgos_config` (the pack already links it, `features = ["host-provider"]`); owner questions through the existing `questions show` reader in
   `host.rs`; `resource-check --plan` and `--portfolio --plan` and the Identity machine list through the host binary. A
   host that cannot answer is an error naming the read, never a pass. `--only fast-lane` calls no host.
6. Select the plans: named paths map to their plan directory; `--diff` takes the paths changed since the merge base and
   keeps `plans/<dir>/plan.md` and `plans/<dir>/phase-*.md`; none left means exit 0 before any host call. `--all` reads
   the portfolio once. A finding that names only other plans is a warning.
7. Port the cases to `tests/plan_check.rs`, one proof per behaviour, with the host behind a port so no test needs a
   built host. Keep the case on the shared portfolio fixture (`packages/supervision/rust/tests/fixtures/portfolio`).
8. Write `reports/plan-check-parity.mjs`: run both checks over every plan and fixture, compare verdict and error count
   per plan, and record the output beside it. Run it from a checkout where the addon can be built.

## Verify

`cargo test -p fgos-coding --test all plan_check` passes; `fgos coding test run --base <commit before this phase>` shows
no new red; the parity output lists no unexplained difference.

## Rollback

Revert the phase commit. Nothing calls the verb yet.
