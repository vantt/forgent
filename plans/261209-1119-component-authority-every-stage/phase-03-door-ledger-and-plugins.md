# Phase 3: Door ledger matches code and scans plugins

Backlog rows: the door half of `p-jue66ckosx`, `p-f5cdjbk5lq`.

## Inputs

- `plan.md` criterion 4; spec §2.4 (door fields, `allowed`, `debt`, named debt).
- `test/architecture.test.mjs`: `DOOR_ROOTS` (about line 1301), the door walk after it, `NAMED_DOOR_DEBT`, and the
  rule that fails a debt entry whose file no longer matches (reuse that code path for `allowed`).
- `packages/component-authority/model/doors/*.yaml`, in particular `writer-and-session-id-environment.yaml`.
- `plugins/fgOS/skills/terminal/rename.sh` (reads `FGOS_SESSION_ID` at about line 81) and `terminal-port.sh`.
- `fgos identity --help` for the verb that prints the session id.

## Files it may write

`test/architecture.test.mjs`, `packages/component-authority/model/doors/**`, `plugins/fgOS/skills/terminal/**`,
`changelog.d/component-authority-door-ledger.md`.

## Steps

1. Extend the existing stale-debt rule to `allowed`: an `allowed` entry whose file does not exist, or holds no match of
   the door's `primitives`/`names`/`patterns`, fails with the door slug and path. One failing case added to the test
   that owns the stale-debt rule (extend it; no new test).
2. Run the guard, list every stale `allowed` entry in
   `plans/261209-1119-component-authority-every-stage/reports/phase-03-door-ledger.md`, and remove or correct each in its
   door file.
3. Add `plugins` to `DOOR_ROOTS`. Fix each new match: `rename.sh` gets the session id from `fgos identity` (the verb
   step 0 found) instead of `FGOS_SESSION_ID`; any other match is fixed or, if it cannot be in this phase, listed as
   debt on its row with `retiredBy` a new backlog row (`NAMED_DOOR_DEBT` rule).
4. Changelog fragment.

## Verify

```bash
node scripts/run-tests.mjs test/architecture.test.mjs
! rg -n 'FGOS_SESSION_ID' plugins/fgOS/skills/terminal/rename.sh
bash -n plugins/fgOS/skills/terminal/rename.sh
```

Pass: test green, no direct read left, script parses.

## Rollback

Drop the branch; after land, `git revert` the land commit.
