# Phase 9: M2 close, rc B and plan close

Criteria 8 (second half), 9, 10. Depends on phases 7, 8. Integration phase of milestone 2 and the plan.

## Inputs

- Landed branches of phases 7 and 8; `reports/live-m1.md`; the umbrella plan's `phase-15-m2-close-rc3.md` as shape;
  the six backlog rows named in `source:`.

## Footprint

`plans/261208-1813-no-waiting-on-people/reports/live-m2.md`, `reports/closing.md`, and the six rows
`plans/backlog/p-x27xexadzk-*.md`, `p-u45wrvmnre-*.md`, `p-a6uqmeqbvs-*.md`, `p-6ock5utzfd-*.md`,
`p-k264v7n6an-*.md`, `p-jeiiqpugwc-*.md`.

## Steps

1. Merge the branches in one integration worktree and run `fgos release check --worktree <integration worktree>`;
   fix in the owning phase.
2. Ask lead:SUPERVISOR for rc B (same raise as phase 5); `Parked: waiting for rc B; lifts: lead:SUPERVISOR` until the
   digest is recorded.
3. After activation, ask for one periodic review run (host step) and record in `reports/live-m2.md` the finding it
   raised, as listed by `fgos supervisor queue`, with the unit run id; or, if no finding exists, its read evidence
   and why none (the unit read `supervisor plans` and `supervisor queue` without a refusal).
4. Write `reports/closing.md`: each criterion with its evidence, the digest of both rcs, named debt (criterion 7's
   wider urgent definition, anything a `debt-ok` marks), and the branches left for cleanup.
5. One closing land (`fgos land --paths ...`) closes the six rows citing their fixing commits, and sets this plan
   `done`. Closing a row before the plan's last phase is refused by the drift check, so all closes go in this land.

## Verify

`fgos release check` passes; `npm test` and `cargo test --workspace` are green; the live reports hold the rc digests
and the evidence; `node scripts/plan-contract-check.mjs --plan plans/261208-1813-no-waiting-on-people` is green.

## Rollback

Activate the previous release through lead:SUPERVISOR; revert the closing land (rows reopen, plan back to `running`).
