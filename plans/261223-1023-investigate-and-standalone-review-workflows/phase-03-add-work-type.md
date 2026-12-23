# Work type on backlog add

## Inputs
`apps/fgos/src/wiring/portfolio.rs`, `apps/fgos/src/wiring/backlog_door.rs`, `apps/fgos/tests/backlog_add.rs`,
`packages/work-item/contracts/backlog-door.v1.json`.

## Footprint
The four files above.

## Steps
1. Add the failing cases to `apps/fgos/tests/backlog_add.rs`: `workType: bug` is kept; an unknown type refuses with no row.
2. Read `workType` in the add input, check it with the door's classification check, keep `task` as the default.
3. Name the field and its refusal in the contract.

## Verify
`cargo test -p fgos --test backlog_add` and `fgos coding test run --base <branch point>` are green.

## Rollback
Revert the phase commit.
