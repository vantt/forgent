# Live proof, milestone 2: one periodic review run on rc.18

This plan cut one rc for both milestones (lead-261209-0240-land-and-rc-request.md): rc B is rc.18,
`sha256:73f281a43104f085c3d445c00ae0296eae5b70e41fd1ee10e8237fd87fd39354`, active since 2026-12-08T20:22:03Z.

## Result: the review ran, read its sources and found five things; the watcher did not deliver them

### Every hourly review on rc.18

| Unit run | Started (Z) | Outcome | Detail |
|---|---|---|---|
| unit-run-1796763877886-f0f4bce5 | 2026-12-08T21:04:37 | execution-failure | `run-error`, run admitted, delivery `not-sent`, 0.4 s |
| unit-run-1796767557801-b48af3a7 | 2026-12-08T22:05:57 | execution-failure | `infra-exec-failed`, gemini-4-hydrogen-medium (tetnu), 98 s, empty output |
| unit-run-1796771151833-46064ae9 | 2026-12-08T23:05:51 | execution-failure | `run-error`, delivery `not-sent`, 0.3 s |
| unit-run-1796774813316-1e67d273 | 2026-12-09T00:06:53 | execution-failure | `infra-exec-failed`, gemini, 84 s |
| unit-run-1796778436009-673779e6 | 2026-12-09T01:07:16 | execution-failure | `infra-exec-failed`, gemini, 66 s |
| **unit-run-1796782059147-7e7e7dc5** | **2026-12-09T02:07:39** | **pass** | gemini-4-hydrogen-medium, bwrap confinement, 256 s, claim `done` |

The executor failures are row p-hiuuaescu3 (the review route binds gemini through `tierFallback.standard`).

### What the passing run read and found

Its claim (`.fgos/assignments/unit-run-1796782059147-7e7e7dc5/producer/1/runs/01/result.json`, `agentClaim.summary`)
says it read, under read-only confinement and with no refusal, `fgos supervisor plans --json`, `fgos supervisor queue
--json`, `fgos workflow records --json`, `fgos events status`, `fgos events export --stream project --since <cursor>`,
`fgos identity list`, `fgos resource-check --portfolio`, `fgos authority render --check` and `check --all`,
`fgos metrics`, `fgos doctor` and the watcher's runtime state. This is the read half of criterion 5, live. Its fenced
`findings` block lists five findings:

1. `portfolio:resource-check`: `portfolio-dangling-edges`, five blocking dangling-edge findings and 34 unreadable plans.
2. `supervisor:leads-cap`: `leads-over-cap`, `leadsLive: 4` against `maxLeads: 2`, including the ended 1033 lead.
3. `plan:261207-1719-speed-stability-umbrella`: `ready-plan-unadmitted-cross-host`.
4. `git:wal-and-incidents`: five pending Git operations, and the WAL id ledger at capacity.
5. `cli:fgos-events-export`: `events-export-unbounded-oom`. An unbounded export is killed after 40 s, and `--stream`
   and `--since` are missing from help. This lead hit the same failure while it read the keeper events for this report.

### Why none reached `fgos supervisor queue`

No `coordination-help` event for any of the five subjects is in the project stream (read to 02:43:16Z). The event
store holds only `session-no-result` for that run (event 462cadd8016f39ae). The watcher state still had
`reviewStarted: 1796782032` 30 minutes after the unit settled, with the log in place.

Cause, proved on the real log: `HostReview::settled` (`apps/fgos/src/wiring/supervision.rs`) finds the run's answer
with `run_answer`. That function accepts only a single log line that parses as a JSON object. `fgos run --json`
writes its answer pretty-printed over 2,236 lines, so no line parses (line parse: 0 hits; whole-document parse:
`outcome: pass`, `unitRunId: unit-run-1796782059147-7e7e7dc5`). `settled` therefore answers `Running` until the
in-flight bound (3,600 s), then `Failed`, and deletes the log. A passing review's findings are dropped without a
trace. The parser has been in place since 2bd8df526c (2026-11-27). No review had passed before, so nothing showed
it, and the watcher tests own delivery only behind a fake `Review` port. A copy of the log is kept at the lead's
scratchpad (`review-1796782032.log`).

### Fix and the proof that remains

c4d83fe3ee (landed in the closing land) makes `run_answer` read a pretty-printed answer between stderr lines, with the owning
test `a_pretty_printed_run_answer_between_stderr_lines_is_read`. The plan closed before an rc carried it (supervisor
order, 2026-12-09 10:42 local), so a live delivery to `fgos supervisor queue` is named debt in `closing.md`.
