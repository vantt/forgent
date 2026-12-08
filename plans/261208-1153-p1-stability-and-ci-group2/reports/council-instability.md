# Council instability: what the store can and cannot say (2026-12-08)

Source: this machine's activated project, `fgos metrics query` (read-only), 100 `fgos.run.attempt` records. Definitions: `core/observe/definitions/council-attempts-by-outcome.query.json`, `council-retry-share.query.json` (run with `fgos metrics query --def core/observe/definitions --json`).

## Measured

| Fact | Count |
|---|---|
| attempt records | 100 (none dated since 2026-12-01) |
| seat id `producer` / `reviewer` / `red-team` | 97 / 2 / 1 |
| outcome: pass / execution-failure / blocked / policy-refusal / provider-limit | 51 / 27 / 13 / 6 / 3 |
| attempts that are a fallback (`fgos.fallback=true`) | 2 (1 producer, 1 reviewer; both execution-failure) = 2% |
| input tokens on pass | 281,426 (51 attempts) |
| input tokens on execution-failure | 1,726,550 (27 attempts; only 20 carry a count) |
| input tokens on policy-refusal | 226,049 (6) |
| wall time, execution-failure | 27,253,247 ms of 49,541,421 ms total = 55% |
| wall time, pass | 17,646,115 ms = 36% |
| attempts that did not pass | 49 of 100 (49%) |
| execution-failure by executor: deepseek 12 (of 16 attempts), openai 6 (of 6), claude 7 (of 73), gemini 1, glm 1; xai 3 provider-limit | as listed |

Input-token total over attempts with a count is 2,234,025 (2,058,467 + 175,558 from the fallback split); execution-failure holds 1,726,550 of it, 77%, so on tokens and time the loss is failed attempts, not fallbacks.

## Unmeasured (named, with the count behind it)

- Which attempts belong to a council: unmeasured. `fgos.workflow` and `fgos.pattern` are absent on all 103 `fgos.unit.settled` records, and `fgos.persona` is absent on all 100 attempts. Seat ids are only `producer`, `reviewer`, `red-team`; no council seat name (critique, synthesis) exists in the store. The two definitions therefore cover every run attempt, not councils only; this is an upper bound for council loss, not a council figure.
- Resume or reopen as a retry: unmeasured. A resume or reopen carries no marker on `fgos.run.attempt`; only `fgos.fallback` (2 records) marks a re-dispatch.
- Tokens: 81 of 100 attempts have no token count (72 `transcript-not-found`, 9 `no-structured-output`; 19 carry a count), and 13 blocked attempts have none. Token sums are a floor.
- Anything since 2026-12-01: 0 records, so the current state of instability is unmeasured.

## Ranked causes (from the data, not from the row's anecdote)

1. Execution failures dominate cost: 27 attempts, 55% of attempt wall time, 77% of counted input tokens. 12 of them on `deepseek`, 6 on `openai`. Cause inside these (hang, early exit, dialog) is not recorded; `fgos.run.reason` exists on `fgos.run.settled`, not on attempts. New row: carry the failure reason on the attempt record so the 27 can be classed.
2. Blocked and refused attempts: 13 blocked (all claude) and 6 policy-refusal. Blocked attempts have no token record and average 124 s each (1,612,401 ms over 13). Not fixable here: no reason on the record. Covered by the same new row as cause 1.
3. Council identity is missing from the store (no workflow, pattern, persona or council seat name). Without it the row's "share of cost lost to instability" cannot be computed for councils. New row: stamp `fgos.workflow` / seat names on unit and attempt records at the producer.

Already fixed: the codex "Hooks need review" 35-minute hang (commit 280abf6842, 2026-11-17, seeds codex hook trust); whether the openai failures predate it is unmeasured (this query shows no per-attempt date). No cause here was fixable in one existing door within this plan's footprint.

## New rows for the closing report
- Attempt record carries the failure reason (class of execution-failure and blocked).
- Unit and attempt records carry workflow, pattern and council seat name.
- A resume or reopen is marked on the attempt it re-runs.
