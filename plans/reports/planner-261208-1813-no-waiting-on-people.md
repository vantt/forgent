# Planner report: no-waiting-on-people

Plan: `plans/261208-1813-no-waiting-on-people/plan.md` (status `draft`, 9 phase files, `blockedBy`
`261207-1719-speed-stability-umbrella`).

## Outcome
No head or lane waits on something the system can do itself. Six rows in `source:`: p-x27xexadzk, p-u45wrvmnre,
p-a6uqmeqbvs, p-6ock5utzfd, p-k264v7n6an, p-jeiiqpugwc.

## Phases (milestones)
M1 (rc A), waves 1-3:
- 1 standing-order source (a new keeper `Source`, same shape as `Discussions`, capped at two by `lead_load`)
- 2 shaper reproduction (read only)
- 6 review unit reproduction (read only, in wave 1)
- 3 shaper path (build only what phase 2 finds missing)
- 4 `session read` two-pane proof (after phase 1, same `supervision.rs`)
- 5 M1 close, rc A, first live proofs

M2 (rc B), waves 4-5:
- 7 review unit delivery and read-only event verbs
- 8 urgent skips a busy lead
- 9 M2 close, rc B, closes the six rows

Cut line: the plan is too wide for one rc, so it is cut into two milestones inside one plan. Dropping phase 5 and the
M2 wait gives one rc.

## Prior art
- Reused (named in plan.md):
  - Standing order: skill text `807e6267fa` and the discussion source `7ad8424d5a`.
  - Shaper: plan `261130-0840-confined-heads-use-write-doors` (done) and p-nnaksnxtwu (done). The shaper already has
    `mailbox send`, `session save`, a land of its own branch and `request result`, and inherits `questions ask`.
  - Urgent: the `Activity` port, and the rejected yield design of the stop-and-wake plan (kept as evidence only).
- Missing (shaper): `questions answer` is denied to the shaper, and a mail path to Miu, a visible incident and one
  confined-shaper test are unproven. Phase 2 reproduces before anything is built.

## Overlaps
- Umbrella plan: `wake.rs` (its phase 13) and `head_request.rs` (its phases 9 and 12). Ordered by `blockedBy`. The
  umbrella is not closed, so this plan waits for its close.
- Advice only, met at land: running `261208-1033-full-gate-green-under-load` and draft `261208-1153-land-gate-blockers-group1`
  (`head_request.rs`, `apps/fgos/src/wiring/supervision.rs`).
- Inside the plan: `supervision.rs` is written in waves 1, 2 and 4 and `sources.rs` and the supervision spec in waves
  1 and 4, so there is one writer per wave.

## Check output
`node scripts/plan-contract-check.mjs --plan plans/261208-1813-no-waiting-on-people` printed
`ok 261208-1813-no-waiting-on-people` and exited 0.
`fgos resource-check --portfolio --plan ...` printed `accept (254 units, 0 findings)`, plus unreadable-plan notes for
old unrelated plans.

## Unresolved questions
- p-u45wrvmnre: no code path handing items to a lead was found while planning, so phase 8 starts by looking for one
  and may close the row with a pinned guard and evidence. Urgent is defined as `P0`, and a wider definition is
  debt-ok.
- Review unit delivery route: the default is the watcher raising the findings from the unit's claim. Phase 6 measures
  and may swap to a read-only socket row.
- The claude trust-entry gap may already be owned by another plan or row (p-ate7pcs23w); phase 6 checks.
- Footprints of phases 3 and 7 are best-known; the reproduction reports may require `supervisor widen`.
- `base` is the tip of main now; admission resets it.
- No owner questions were filed.
