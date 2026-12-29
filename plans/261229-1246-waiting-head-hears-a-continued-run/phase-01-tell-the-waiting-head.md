# Tell the waiting head and close the question

Capability: `code:implement`. All acceptance criteria of [plan.md](plan.md).

## Inputs

- `plan.md`, Approach and risk map.
- `packages/supervision/rust/src/park.rs` and `tests/park.rs`: the pattern to follow, and its test queue.
- `apps/fgos/src/wiring/supervision.rs`: `rule_park_lifted`, `HostLiftFacts`, `question_states`, `with_question_log`, `tend_on_keep`, `unit_run_started`.
- `packages/execution/rust/src/record_facts.rs`: `unit_controller_held`; `packages/run-supervisor/rust/src/controller/lease.rs`: `list_generations`, `inspect_run_control`.
- `packages/questions/rust/src/usecase.rs`: `cancel`, `apply_due_defaults`.
- `apps/fgos/tests/supervision_verbs.rs`: `idle_herdr`, `register_lead_session`, the `lead-turn-ended` test.

## Files it may write

The footprint of phase 1 in `plan.md`. `.agents/skills` and `plugins/fgOS/skills` are generated: run the repo's regenerate command, never edit them.

## Steps

1. In `record_facts.rs` add the read of a run's newest drive: generation number, acquisition instant, over or not. A `settled` generation is not a
   drive, and an unreadable ledger answers nothing. Test: one generation, a second one held, released, and with a dead holder.
2. In `questions` add the keeper's close beside `apply_due_defaults`: ids with their reasons, `by` `keeper`. It takes open and defaulted questions only,
   and skips one with a `boundary` or at stage `gate` or `approve-end-state`. The rule on what may be closed lives here, not in the caller.
3. In `supervision/src/continued.rs` write the pure rule over plain values and ports: the runs an option names (strict `unit-run-<digits>-<hex>`, never a
   path), which questions are done, who is told, the text. The text holds ids, outcome and reason codes only; a value that is not a lowercase slug is
   left out, since a worker can author the summary. It ends with the file to read, and names the closed question.
4. Wire it in `tend_on_keep` just before `rule_park_lifted`, with its own lap `runs-continued`: close the questions, then raise and mail. Read the
   question log only when a run in the 24-hour window was continued. A failure raises one tending failure, and the next rule still runs.
5. In `HostLiftFacts`, a question cancelled `by` `keeper` counts as over. A head's cancel still does not.
6. Real-host tests in `supervision_verbs.rs`, first seen red: a running plan, a lead with an idle pane and a running ticket, an open question naming
   the run, a run directory with two generations and the incident's outcome. One keeper run closes the question, types one wake and leaves no
   open event; a second changes nothing. Then the parked phase, both ways.
7. Docs: supervision spec (beside "A wait that is over wakes who must act"), questions spec sections 5 and 7, the supervisor skill's event list and table, a
   paragraph for `run-continued` in `plans-and-releases.md`, and one line in `leading-a-plan.md`: write the exact `fgos run --resume <id>` in the option that asks for it.
8. Changelog fragment (`- Fixed:`), regenerate, verify, land.

## Verify

```bash
cargo test -p fgos-execution record_facts
cargo test -p fgos-questions
cargo test -p fgos-supervision continued
cargo test -p fgos --test supervision_verbs continued
fgos coding test run --base <branch point>
fgos coding verify --base main --worktree <path>
```

Pass: all green, and each new test is run by its filter (the count is not 0). A reviewer names, for each new test, the line whose removal turns it red.

## Rollback

Revert the phase's commits.
