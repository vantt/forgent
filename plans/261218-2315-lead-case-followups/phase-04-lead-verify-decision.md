# Phase 4: Record the lead-verify decision

Unparked: the owner answered q-kvrn4kccs2 with A on 2026-12-18 (keep refusing; close the row). Step 1 applies; step 2 does not.

Row `p-iebggzhqg6`. The relay never forwards `--verify` on a lead's `run` (its shell command would run outside the head's cage; `bad-args`). `workflow gate` already runs a declared check by capability id inside the runner.

## Inputs
- The answer on the question (`fgos questions show q-kvrn4kccs2`).
- `packages/run-supervisor/contracts/head-request.v1.json` (`run` `verify` note, `workflow gate` `capability`), `docs/platform/run-supervisor/spec.md` decision history (§16), the closing report of plan 261125-1125.

## Footprint
`docs/platform/run-supervisor/spec.md`

## Steps
1. Answer A (keep the refusal): add a decision-history entry stating the reason (gate and phase verification already prove slices; the cage is the trust boundary). No code. The row closes through this plan.
2. Answer B (forward a verify that names a declared check id, no free shell): record the decision and its bounds, then list the code change as named debt in the closing report; the row stays open in `keepOpen` and a new plan carries the grant change (it is a new trust-boundary widening, so its own question).
3. Mint the D-ADR id only if the decision belongs in the repo-wide record: `fgos identity mint d-adr`; otherwise the spec history entry is enough.

## Verify
`fgos doc locate` finds the entry; `fgos coding test run --base <branch point>`.

## Rollback
Revert the commit.
