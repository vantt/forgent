# Wait for a run with `--lifts`

Capability: `code:implement`. All acceptance criteria of [plan.md](plan.md).

## Inputs

- `plan.md`, Approach and risk map. Its table says what is code and what is guidance: put no decision about who to tell or what to close into code.
- `packages/work-item/rust/src/model/lifts.rs`; `packages/supervision/rust/src/park.rs` and `tests/park.rs`.
- `apps/fgos/src/wiring/supervision.rs`: `HostLiftFacts`, `rule_park_lifted`, `wake_idle_lead`, `pane_activity`, `unit_run_started`; `backlog_checkpoint.rs`: `artifact_facts`.
- `packages/execution/rust/src/record_facts.rs`: `unit_controller_held`; `packages/run-supervisor/rust/src/controller/lease.rs`: `inspect_run_control`.
- `packages/mailbox/rust/core/src/report.rs`: the `path` values of a send.
- `apps/fgos/tests/supervision_verbs.rs`: `mail_wakes_and_session_type_reach_a_hand_opened_pane_only_while_the_cli_runs_in_it` (the setup in which a wake can really be typed), the `lead-turn-ended` test.

## Files it may write

The footprint of phase 1 in `plan.md`. `.agents/skills` and `plugins/fgOS/skills` are generated: never edit them by hand.

## Steps

1. Add the run form to `lift_conditions` and `LIFTS_ACCEPTED`; update the door and refusal contracts. Test valid, joined and malformed ids.
2. In `record_facts.rs` add the read: for a run id and an instant, nothing, or the outcome and refusal codes of a result later than the instant while no controller holds the run. Test the cases of the risk map.
3. Carry the park instant in `Parked`, from the version of the phase's record. In `park.rs` judge the new condition through `LiftFacts`, put the facts in the message, and add the instant to the event id when a run is named; the ids of other parks stay as they are.
4. In the host, send with `--json` from the project root and close the event only as Approach 4 says.
5. Real-host tests with `parked_on_a_run` in their names, first seen red: a lead with an idle pane and a running ticket, a phase parked on a run with the incident's outcome. One keeper run types one wake and leaves no open event; a second does nothing. Then a run whose result is older than the park, and a wake that is refused.
6. Guidance (Approach 5) in the four skill pages, wherever `<q-id | plan dir | row id>` stands; the two specs; the changelog fragment (`- Added:`).
7. Run `verify.regenerate.run` of `.fgos/config.yaml`, verify, land.

## Verify

```bash
cargo test -p fgos-work-item
cargo test -p fgos-execution record_facts
cargo test -p fgos-supervision park
cargo test -p fgos --test supervision_verbs parked_on_a_run
fgos coding test run --base <branch point>
fgos coding verify --base main --worktree <path>
```

Pass: all green, and no filter selects 0 tests. A reviewer names, for each new test, the line whose removal turns it red, and any process step left in code.

## Rollback

Revert the phase's commits; see the plan's rollback for phases parked on a run.
