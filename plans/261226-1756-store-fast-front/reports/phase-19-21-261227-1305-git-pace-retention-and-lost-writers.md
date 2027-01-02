# Phases 19 to 21: git pace, retention, lost writers

Branch `store-fast-front/p19`, from `239cef8739`. Not merged or pushed.

## What each phase does now

- **19, git pace.** `store.sync.paceByCopies` (default false) paces git by the copies other machines hold; triggers
  make no commit; `store.ledgers` takes effect; a scheduler job runs the opportunistic sync.
- **20, retention.** Floors and pruning run once a day from the end trigger; old files and moved-aside copies are
  deleted 30 days after conversion, only while the database holds every event of them.
- **21, lost writers.** `events declare-lost` (owner terminal and supervisor), `declaredLost`, `linkDelay` and
  `switchConditions` in `events status`, `events export` needs a bound, the way back answers
  `unreadableByPreviousRelease`, the `store-incidents` doctor row only warns.
- **Carried items.** The coding program writes over the machine's link.

Retention as first committed failed on every real trigger (the trigger's store is read-only); a later commit fixes it.

## Tests retired

- The "triggers seal" tests of `store_triggers`: the behaviour is removed; `no_trigger_makes_a_commit` owns its absence.
- The doctor row "fails closed on integrity": removed by phase 21 step 3; the same tests now assert the warning.

## Checks

| Check | Result |
| --- | --- |
| `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` | pass |
| `cargo test --workspace --no-fail-fast` | pass |
| `node scripts/run-tests.mjs`, in a scratch clone | 1469 pass, 3 fail; the 3 (two unbounded exports, one missing route vector) are fixed and their four files pass 19/19; the whole suite was not run again |
| `coding authority check --all`, `coding authority render --check` | pass; one violation (`watcher.rs` to `steps.rs`), not from this branch |
| `fgos coding test run` / `verify` | not run (not allowed for this task) |

## Measured

Release build, `read-cost --from` this repository (read only), 66,426 events, load about 22 on 24 cores. The fold is the
example's stand-in rule, not each component's own.

| What | Result |
| --- | --- |
| `project:identity`, open and open entries, 6,998 rows | median 39 ms, p95 42 ms (target 100 ms) |
| `project`, open and open entries, 29,663 rows | median 100 ms, p95 217 ms |
| Opening the durable place | 16.4 s (7.9 s reported earlier, at unknown load) |

The `identity` verb end to end was not measured. Opening the durable place is **not improved**. `sync`, `pull` and
`status` open it, so the `store-incidents` doctor row does too; the pace decision at a trigger does not.

## Not done or weaker than the plan

- A ledger put back on git after pruning does not start a new ledger with its state: it is skipped, with the warning
  `store-ledger-pruned`.
- A machine that keeps a ledger on git and receives a floor for it stops pushing that ledger.
- Pace applies to the opportunistic sync; `events sync` by hand still pushes at once.
- The queue's refold when behind loses states that came from a floor.
- `retention.days` in the config is read by nothing; triggers no longer use the two `store.seal` intervals.
- Copies moved aside for a ledger that was pruned are never deleted.
- The kill-while-pruning test kills at a random moment, so one run does not prove every point.
- Model counterexamples are replayed on real stores only in part; the rest stay in the model.
- No test proves the coding program's link; none measures `linkDelay` across two machines.
