# Phase 5: Plan review calls check --plan

Capability: `code:implement`. Decision: D5.

## Inputs

- `scripts/plan-contract-check.mjs:404-452` (`checkAuthorityMap`), `:255` (`AUTHORITY` reads the model through the
  host).
- `core/skills/_shared/plan-contract.md` §3 item 4 (the Authority map shape) and §5 (Authority map rule).
- Phase 4's `fgos authority check --plan --input -` row shape `{ path, component?, layerings?, uses? }`.

## Files it may write

As in the phase table row 5. `.agents/skills/_shared/plan-contract.md` and
`plugins/fgOS/skills/_shared/plan-contract.md` are generated: rebuild them with `npm run build:skills`, never edit them.

## Steps

1. Extend the Authority map shape in `plan-contract.md`: a row whose Note carries `at: <path>` places new code; for a
   `declare: component <id>` row the Note carries the layering values (`stack=…, hexagon=…, orchestration-ring=…,
   domain-scope=…`); an optional `uses: <path>, <path>` names expected edges. Rows without `at:` keep today's rule.
2. `checkAuthorityMap` collects those rows and calls `fgos authority check --plan --input -` once per plan through
   the same host call `AUTHORITY` uses; each failure becomes an error naming the row. Where authority is `inactive`,
   nothing changes.
3. Plans created before this phase lands are not failed for missing `at:` (the rule applies only to rows that carry
   it).
4. Tests in `test/scripts/plan-contract-check.test.mjs`: a fixture plan whose `at:` row has a value outside the model
   fails; a ring/stack-contradicting declared component fails; a `uses:` edge breaking a rule fails; a valid row
   passes.

## Verify

`node --test test/scripts/plan-contract-check.test.mjs` passes; `node scripts/plan-contract-check.mjs --all` reports
no new error on existing plans.

## Rollback

Revert the phase commit.
