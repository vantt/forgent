# Baseline: startup tokens of the first turn, per persona (live, activated release)

Date: 2026-12-22. Machine: fg-server (this checkout, release `eb6435b106e8`, built from origin/main `be501de4bf`). Closes the live-proof criterion 4 of plan
`261221-1732-startup-tokens-first-turn-metric` (row p-t47by2z34h). Command run from the main checkout, outside any cage:

`fgos metrics query --def core/coach/observe/definitions/startup-tokens.v1.query.json --json`

Answer: `ok: true`, definition `startup-tokens.v1`, coverage matched 224, skipped 0. The raw answer was kept out of the repository.

## Table

Tokens per session are first-turn totals read from the agent's own transcript. "Composed est." is the composed opening in bytes divided by 4 and is an
**estimate**, not a measured token count. "Remainder" is average total minus that estimate (what the agent CLI itself, the tool list and the project
files add); it is unattributed. Cache columns are averages per session (sum divided by count).

| persona | cli | composed_match | sessions | avg total | p50 | p90 | composed bytes | composed est. (tok) | remainder (tok) | cache read | cache created | uncached input |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| lead | claude-code | nearest | 37 | 62412 | 67166 | 80193 | 17528 | 4382 | 58030 | 19093 | 43318 | 2 |
| planner | claude-code | nearest | 34 | 67633 | 66751 | 70564 | 17133 | 4283 | 63350 | 19941 | 47690 | 2 |
| secretary | claude-code | nearest | 5 | 71853 | 75782 | 75811 | 15413 | 3853 | 67999 | 19697 | 52153 | 2 |
| secretary | claude-code | session | 17 | 61994 | 61865 | 62646 | 12125 | 3031 | 58963 | 21053 | 40940 | 2 |
| shaper | claude-code | nearest | 11 | 62145 | 64321 | 79989 | 15290 | 3822 | 58323 | 19379 | 42764 | 2 |
| supervisor | claude-code | nearest | 19 | 68986 | 66354 | 82439 | 14953 | 3738 | 65248 | 21254 | 47731 | 2 |
| supervisor | claude-code | ref | 3 | 66252 | 66213 | 66343 | 14913 | 3728 | 62523 | 19638 | 46612 | 2 |
| worker | claude-code | none | 98 | 42146 | 52194 | 63252 | n/a | n/a | n/a | 10346 | 31799 | 2 |

## Records per match rule

- `nearest`: 106
- `session`: 17
- `ref`: 3
- `none`: 98

`ref` is the exact match by launch (the start record), `session` by session id, `nearest` by the closest start record in time, `none` has no composed text (workers).

## Reading it

- Every claude-code persona opens at about 61 000 to 72 000 tokens on its first turn; the composed fgOS part is about 3 000 to 4 400 tokens
  (12 000 to 17 500 bytes divided by 4). The remainder, about 58 000 to 68 000 tokens, is outside what fgOS composes and is the part the goal's cut
  (row p-klgucqjubr) has to attribute before cutting.
- Workers have no composed text (`none`) and open at about 42 000 tokens on average (p50 52 000).
- `nearest` is the weakest match rule: it pairs a transcript with the closest start record. Treat the lead, planner, shaper and one secretary row as
  approximate; the `ref` and `session` rows are exact but few (supervisor 3, secretary 17).

## What this does not cover

- Other agent CLIs (Codex, omp, pi, agy): row p-by7livlrl6.
- Sessions of the `plain` persona (opened by hand without a role) do not appear in this answer; the cage view in the closing report had 16.
  Not investigated here.
- The window is every transcript the host can read, not a fixed period; a later re-measure should name its `--since`.
