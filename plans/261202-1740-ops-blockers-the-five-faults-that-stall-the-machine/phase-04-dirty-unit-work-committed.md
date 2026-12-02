# Phase 4: Dirty unit work can be committed

Capability: `code:implement`. Wave 1, no dependencies. Row: the secretary's new row "a lead cannot git commit in its
own unit worktree", and `p-764oahrzmy`.

## Inputs

- `plan.md` Outcome 5, criterion 5, the Non-goal on confinement, and Beyond the rule.
- `p-764oahrzmy` and the new row once landed. If the new row's Done-when asks for a Git write grant for the lead,
  not a way to commit, do this phase as written and tell the lead, who asks the owner once about the rest.
- The cost: `plans/261202-0538-tier-0-process-and-shared-leaves-one-door/reports/lead-261202-1340-tier-0-phase-9-handoff.md`
  section "What this run learned" (patches, fresh worktrees, `request-too-large` above about 25 KB).
- `packages/execution/rust/src/run_result/attribution.rs` (`dirty_before_hashes`, `pre-existing-dirt-mutated`, about
  47-126) and `tests/run_result.rs`.
- `packages/execution/engine/src/settlement/` (`pipeline.rs`, `evidence.rs`, `mod.rs`, `ports.rs`),
  `src/assignment_runner/execute.rs`, `tests/settlement.rs`.
- `docs/platform/runner/contracts/unit-run-result.md`.

## Files it may write

`packages/execution/engine/src/settlement/**`, `packages/execution/engine/src/assignment_runner/execute.rs`,
`packages/execution/engine/tests/settlement.rs`, `packages/execution/rust/src/run_result/attribution.rs`,
`packages/execution/rust/tests/run_result.rs`, `docs/platform/runner/contracts/unit-run-result.md`, and its report.

## Steps

1. In attribution, a path dirty before the run that lies inside the unit's `writes` is committable when the run
   passes. Its content at settle is what is committed, and its before-hash is recorded as evidence. A dirty path
   outside `writes` stays uncommitted and is named. A dirty path the run did not leave in a judgeable state is refused
   with a named code (`pre-existing-dirt-<reason>`). The inconclusive verdict is never produced for this case.
2. Settlement commits those paths with the unit's other writes, in the same commit.
3. Tests: a pre-dirty file inside `writes` is committed on a passing run; one outside is named and left; a
   failing run commits nothing.
4. Write the rule into `unit-run-result.md`.

## Verify

`cargo test -p fgos-execution --test run_result`; `cargo test -p fgos-execution-engine --test settlement`. Pass
condition: criterion 5.

## Rollback

Revert the phase's merge commit.
