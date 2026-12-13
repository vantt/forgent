# Phase 9: Integration: specs, changelog, closing gate

Status: ready. Capability: code:test. Criteria: 18, and the check of 1-16.

## Inputs
- The phase branches 1 to 8 (or their landed commits on the trunk); `plan.md` acceptance criteria.
- Specs to bring in line with the landed code: `docs/platform/supervision/spec.md` (section 5 flows, "Lead to land";
  section 8 decision history), `docs/platform/session-host/spec.md` §8.9 (`request result` row: frames, 110 s, status,
  progress; the `run` row: failure code), `docs/platform/run-supervisor/spec.md` (head tickets: progress sidecar,
  settle per frame, wake on settle; worker liveness), `docs/platform/git/spec.md` (gate candidate `apply_files`,
  read-only overlap check), `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md` RUL86 (in-run transient retry,
  hook refusal keeps writes).
- `changelog.d/README.md` (fragment scheme); `docs/platform/governance.md#decision-scope-to-holder-table`.

## Footprint
- `docs/platform/supervision/spec.md`, `docs/platform/session-host/spec.md`, `docs/platform/run-supervisor/spec.md`,
  `docs/platform/git/spec.md`, `docs/platform/runner/subcomponents/h-6979005beaf7/spec.md`,
  `changelog.d/261213-0816-land-and-run-fail-early-visible.md`,
  `plans/261213-0816-land-and-run-fail-early-visible/reports/closing.md`

## Steps
1. Merge the phase branches not yet on the trunk into one integration worktree in wave order (merge, never rebase).
2. Follow the documentation write door (`fgos doc locate` for each claim) and edit the five specs: state what the code
   does, add one dated decision-history entry in the supervision spec (and the run-supervisor spec for the ticket
   changes) naming the pool choice, short frames, per-gate reuse, retry budget, wake on settle and the retired paths.
3. Write `changelog.d/261213-0816-land-and-run-fail-early-visible.md` (`- Changed:` and `- Removed:` bullets: request
   result progress and 110 s wait, wake on settle, keep passed work, land per-gate reuse, warm target pool, one
   candidate, early refusal, outside-slot timing; removed the per-candidate empty target and the second regeneration).
4. Run the affected tests against the branch point:
   `node scripts/test-affected.mjs run --base 46698287b975fe275f0d069ceb894b121c61c6c9` (or the trunk commit the
   integration merged from), and list any red that also fails at the branch point as trunk red (baseline), never as
   this plan's.
5. Host step (lead): `fgos release check --worktree <integration worktree>`; it must show no new red against the branch
   point.
6. Write `reports/closing.md`: each `[core]` criterion with its proof (test name or command and result); criteria 7, 15
   and 17 as named debt when not met, each with its measuring command and earliest date, under a `## Named debt`
   heading naming the backlog row the secretary opens; the watch item "a dead ticket runner is noticed only when its
   head next reads" from the plan's risks; the q- id once answered.

## Verify
Step 4 shows no red that is not also red at the branch point; step 5 green against the baseline; `reports/closing.md`
names a proof for every core criterion; `node scripts/plan-contract-check.mjs --plan plans/261213-0816-land-and-run-fail-early-visible`
passes.

## Rollback
This phase lands specs, a changelog fragment and reports only; revert its commit. A failing phase is reverted by its own
commits in reverse wave order.
