# Tell the waiting head and close the question

Capability: `code:implement`. All acceptance criteria of [plan.md](plan.md).

## Inputs

- `plan.md`, Approach and risk map.
- `packages/supervision/rust/src/park.rs` and `tests/park.rs`: the pattern to follow, and its test queue.
- `apps/fgos/src/wiring/supervision.rs`: `rule_park_lifted`, `HostLiftFacts`, `question_states`, `answered` of `KeeperPlayers`, `with_question_log`, `tend_on_keep`, `wake_idle_lead`, `host_pane_activity`.
- `packages/execution/rust/src/record_facts.rs`: `unit_controller_held`; `packages/run-supervisor/rust/src/controller/lease.rs`: `list_generations`, `inspect_run_control`.
- `packages/questions/rust/src/usecase.rs`: `cancel`, `apply_due_defaults`; `store.rs`: `Fold::apply`; `docs/platform/store/spec.md` on kept state and rule versions.
- `apps/fgos/tests/supervision_verbs.rs`: the `lead-turn-ended` test, `old_idle_mail`, and
  `mail_wakes_and_session_type_reach_a_hand_opened_pane_only_while_the_cli_runs_in_it`: `register_lead_session` alone has no CLI session, so nothing can be typed.
- `packages/mailbox/rust/core/src/report.rs`: the `path` values of a send.

## Files it may write

The footprint of phase 1 in `plan.md`. `.agents/skills` and `plugins/fgOS/skills` are generated: run the repo's regenerate command, never edit them.

## Steps

1. In `record_facts.rs` add the read of a run's newest drive: generation number, acquisition instant, over or not. A `settled` generation is not a
   drive, and an unreadable ledger answers nothing. Test: one generation, a second one held, released, and with a dead holder.
2. In `questions` add the keeper's close beside `apply_due_defaults`: ids with their reasons, `by` `keeper`. It takes open and defaulted questions only,
   and skips one with a `boundary` or at stage `gate` or `approve-end-state`. The rule on what may be closed lives here, not in the caller. In `Fold::apply` a close by `keeper` yields to an answer in either order; raise the fold's version in the contract and in `kept_rules.rs`
   in one commit (the store refuses to open when they differ) and prove that the kept state is rebuilt. In `question-answered.query.json` the `cancelled` anti-join leaves out
   records whose `fgos.question.by` is `keeper`; test that such an answer raises its event. `question-defaulted` stays as it is. One function says whether a question is over; step 5 uses it.
3. In `supervision/src/continued.rs` write the pure rule over plain values and ports: the runs an option's `does` asks for (strict `unit-run-<digits>-<hex>`, never a
   path), which questions are done, who is told, the text. The text holds ids, outcome and reason codes only; a value that is not a lowercase slug is
   left out, since a worker can author the summary. It names the summary file, and the question with its state: closed, or still open because the resume did nothing.
4. Wire it in `tend_on_keep` just before `rule_park_lifted`, with its own lap `runs-continued`: close the questions, then raise and mail. Open the
   question log without the `questionDefaultAfterMinutes` gate, and only when a run in the 24-hour window was continued. Send with `--json` from the project root
   and judge the `path`, else the pane's raw state; add a case for `blocked`. A failure raises one tending failure, and the next rule still runs.
5. Use the one "over" function in `HostLiftFacts` and in `answered`.
6. Real-host tests in `supervision_verbs.rs`, each with `continued` in its name, first seen red: a running plan, a lead with an idle pane and a running ticket, an open question
   naming the run, a run directory with two generations and the incident's outcome. One keeper run closes the question, types one wake and leaves no
   open event; a second changes nothing. The same with an old settlement: the question stays open. The same with `questionDefaultAfterMinutes: 0`. Then the parked phase, both ways.
7. Docs: supervision spec (beside "A wait that is over wakes who must act"), questions spec sections 3, 5 and 7, the supervisor skill's event list and table, a
   paragraph for `run-continued` in `plans-and-releases.md`, and one line in `leading-a-plan.md`: write the exact command, `--reason` included, in the `does` of the option that asks for it.
8. Changelog fragment (`- Fixed:`), run `verify.regenerate.run` of `.fgos/config.yaml`, verify, land.

## Verify

```bash
cargo test -p fgos-execution record_facts
cargo test -p fgos-questions
cargo test -p fgos-supervision continued
cargo test -p fgos --test supervision_verbs continued
git grep -l run-continued -- docs/platform/supervision/spec.md core/skills/fgos-supervisor   # three files
fgos coding test run --base <branch point>
fgos coding verify --base main --worktree <path>
```

Pass: all green, and each new test is run by its filter (the count is not 0). A reviewer names, for each new test, the line whose removal turns it red.

## Rollback

Revert the phase's commits.
