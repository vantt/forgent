# Closing evidence: the keeper holds driven and failed cases

Closed on 2026-12-23. The change is on main as `0ae6985637` (landed 2026-12-23T03:55Z, after the wake measure's window
ended at 03:25Z); the implementation commit is `3747a02b3f`, the refreshed tip `9205739ab6`.

## Criteria

| # | Evidence | State |
|---|---|---|
| 1 to 4 | five new tests in `packages/workflow/rust/tests/projection.rs`; the 18 projection tests pass on the refreshed tip, `fold.v1.json` unedited | met |
| 5 | measured on both machines, see below | met |
| 6 | RUL-WF-42, both decision histories and the changelog fragment | met |
| 7 (live proof, supervisor) | row p-3k2y4ommph, owner supervisor, due 2026-12-24T06:00Z | follow-up |

## Criterion 5

`fgos workflow records` over the `wf-run-*` ids. "Bare" is a record with none of `needs`, `hold`, `waitingOn` and
`outcome`.

| | fg-server | fg-server2 |
|---|---|---|
| When (2026-12-23, +07) and code | about 14:28, main checkout through `npm run fgos:dev` | 14:17, installed release activated 12:43 |
| Records | 185 | 196 |
| Bare | 0 | 0 |
| With `needs` | 0 | 0 |
| `hold: case-driver:conductor` | 125 | 147 |
| `hold: case-driver:proposer` | 1 | 0 |
| `hold: case-failed:execution-failure` | 5 | 0 |
| `hold: case-failed:policy-refusal` | 3 | 0 |

The owner ran the command on fg-server and pasted its output into the lead's chat; the lead did not run it there. The
exception the criterion allows, step `close` of `wf-run-1792602194116-9d30a980`, was not needed.

## Review and gate

- Implementation unit `unit-run-1797924879176-097a189b`: three review seats passed it. The fourth, the second round of
  the red team, ended `infra-no-report`. An extra read-only adversarial review, `unit-run-1797952836694-fc6ec235`,
  replaced it: pass, no findings. It read the source and ran no tests.
- The implementation unit settled `execution-failure`: the runner's `cargo test --workspace` runs in the sandbox, where
  13 tests of the `fgos` binary are red for an environment reason (row p-o6jwhzcwkp).
- Refresh on main: `unit-run-1797996222441-397178bc`, pass. One conflict, in the decision history of
  `docs/platform/supervision/spec.md`; both sides were kept.
- Closing gate on the refreshed tip, `fgos release check --worktree` (ticket c-7756-1797996320852): `green: true`,
  `noNewRed: true`.

## Deviation to know

Criterion 4 is read more narrowly than its words: a prose-only gate of a case that has **failed** keeps
`case-failed:<outcome>`. Reason in `dispositions.md`.

## Follow-ups

- p-3k2y4ommph: the live proof of criterion 7. Its instant counts from the fg-server2 activation at
  2026-12-23T05:43Z. If fg-server activates a release carrying `0ae6985637` later, its 24 hours count from then.
- p-6iycmpub6m: who starts discovery, split from p-5qreqhts4k (Decisions, item 6).
- p-vagdbjhtcp: a sleeping lead looks like a lead that is gone; found while this plan waited.
