# Closing report: watcher tick errors (p-mxd3twqmkt)

Code: the `watcher tick` log line now carries the problem (see plan.md). Test: `watcher::an_error_tick_names_its_problem_as_one_masked_capped_log_line` (37 watcher tests green); `supervision_verbs tick` 6 green.

## Diagnosis (2026-12-22, 72 ticks since 03:20Z, observe `fgos.watcher.tick` grouped by outcome and problem)

| outcome | problem | ticks |
|---|---|---|
| noop | none | 54 |
| skipped-busy | none | 11 |
| error | `claims: presence-unavailable: lock-busy detail="Timeout { waited_ms: 10000 }"` | 4 |
| error | `claims: presence-unavailable: claim-git-unavailable detail="resource-busy"` | 3 |

Proven: all 7 errors come from the claim sweep (`watcher.rs claim_sweep`), reading origin's claim/presence refs through `GitClaims::on_ref` (`backlog_door.rs`): it takes the repo's `event-seal` lock (waits 10 s, then `lock-busy`) and the git ref lock (`resource-busy`). Both are other writers of this repo at the same moment (event-store writes, git ref updates by concurrent sessions). The error is a contention timeout, not a broken tick; the rest of the tick still ran.

Proven: `skipped-busy` is the tick's own `watcher` lock (`RepoLock::try_take`, `Wait::Try`) being held by the previous tick. The scheduler timer fires every ~60 s.

Not proven (hypothesis, consistent with the above): a tick that waits up to 10 s per claim read (machine, claims, standings reads may each wait) plus fetch and review runs long enough to overlap the next pulse, so errors and skipped-busy are the same contention seen at two places. Tick durations are not recorded in the tick record, so the overlap length is not measured. The "two watcher runs fight over one lock" hypothesis is half right: they overlap on the `watcher` lock (skipped-busy), but the errors are on a different lock (`event-seal`/git refs) shared with all other sessions.

Not run: `fgos watcher tick` itself. A tick fetches the trunk, raises events into the queue and saves tick state, so it changes state beyond the tick record.
