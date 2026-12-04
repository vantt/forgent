# Phase 15: The plan contract check sees acked questions

Parked: reviewed and ready on branch tier-9-surface/p15; its land is refused land-abandoned-writer-mismatch until the old Land chains of writer 711df800 are settled; lifts: q-darpvjfviw

Capability: `code:implement`. Wave 1, no dependency. Row: `p-hzs2roh4y3` (criterion 17, owner-approved widening
q-jtbidjexpx, answer A). Duplicate row `p-6haw7lnd3t` (filed by this plan's lead the same day) closes with it.

## Inputs

- `plan.md` criterion 17.
- `scripts/plan-contract-check.mjs` `QUESTIONS.read` (near 267-290): it calls the host with `questions list --acked
  --json`; the host refuses `--acked` (valid flags: `--all`, `--answered`, `--dir`, `--json`) and the non-required read
  swallows the error, so every acked question reads "unknown to the question store".
- `test/scripts/plan-contract-check.test.mjs`, the check's owning test file.

## Files it may write

`scripts/plan-contract-check.mjs`, `test/scripts/plan-contract-check.test.mjs`.

## Steps

1. Read answered and acked questions through a flag the host accepts (`--all`, kept to rows whose state is answered or
   acked), in one read.
2. A failed read is reported (the existing "cannot read the question store" error), never swallowed into an empty set.
3. Extend the owning test: an acked question counts as answered for a Beyond-the-rule row; a failed read is reported.

## Verify

`node --test test/scripts/plan-contract-check.test.mjs`; `node scripts/plan-contract-check.mjs --plan
plans/261204-1134-tiers-0-8-late-rows` reports no "unknown to the question store" error for the acked q-bazhsottln.
Pass condition: criterion 17.

## Rollback

Revert the phase's merge commit.
