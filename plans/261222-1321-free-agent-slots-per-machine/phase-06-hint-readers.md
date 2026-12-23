# Phase 6: Hints read the free number

Each heartbeat publishes how many more leads this machine would take for this project, and both hint readers use it.
Criterion 6. Decision D5, answers Q4, Q5, fact F8; delivers row `p-ylxxt3ehx3`.

## Inputs

- `plan.md` "Design choices" 9; phase 3's record and phase 5's admission numbers.
- `apps/fgos/src/wiring/presence.rs` (`heartbeat_if_due`, `is_fresh`), `apps/fgos/src/wiring/supervision.rs`
  (`Verb::Heartbeat`, `judge_preference`, `HostClaimWatch::standings`, `current_lead_load`).
- `packages/supervision/rust/src/portfolio.rs` (`preference_holds`), `packages/supervision/rust/src/watcher.rs`
  (`Standing`, `claim_moves`).

## Files this phase may write

`packages/supervision/rust/src/{portfolio,watcher}.rs`, `packages/supervision/rust/tests/{portfolio,watcher}.rs`,
`apps/fgos/src/wiring/{presence,supervision}.rs`, `apps/fgos/tests/{supervision_verbs,backlog_door}.rs`,
`docs/platform/supervision/spec.md`, `changelog.d/261222-1321-hints-count-free-lead-seats.md`.

## Steps

1. Write one host function "how many more leads would this machine admit for this project now", in `supervision.rs`, from
   the facts admission itself reads (`HostAdmission::capacity`), never a second way to count.
   - 0 when `watcher.enabled` is false, when `worker_start_hold` holds, or when the project's lead load has reached `maxLeads`.
   - Otherwise the smaller of what `maxLeads` leaves and `head_seats` less the due but unseated leads (`due_leads`), never
     below 0. In fixed mode `head_seats` is the free worker lanes and `due_leads` is empty, as admission has it; so a machine
     with no level publishes a number too.
   - A fact that cannot be read gives no number, never a guess: the config, the portfolio, the queue, or a seat pool that
     cannot be read (`lanes::view` answers `None`; that is not fixed mode). An unreadable floor counts as no hold, as in admission.
   - The fast-lane reserve is left out on purpose: at `maxLeads` the number is 0 even when a `lane: fast` plan would still
     be admitted. The other machine then takes the plan, which is the safe side.
2. `heartbeat_if_due` takes it as a closure (`&dyn Fn() -> Option<u32>`, the type of the record), calls it only when a publish
   is due, and publishes it. `presence.rs` must not name `supervision.rs`: four test targets compile it by path without that
   file. The caller in `apps/fgos/tests/backlog_door.rs` passes `&|| None`.
3. `watcher::Standing::Fresh` carries whether the machine takes a lead (number above 0). In `claim_moves` a claim is
   left to its preferred machine only then; the holder side (`Fresh` holders keep their claims) does not change.
4. `judge_preference` keeps a preference only when the machine is fresh and its number is above 0. Delete
   `preference_holds` with its `running_there` count and `maxLeads` argument, and replace `is_fresh`. Both readers ask one
   pure predicate in `packages/supervision/rust/src/portfolio.rs`, "fresh and a number above 0"; its proof is in
   `tests/portfolio.rs`.
5. Update the supervision spec (hint rule, what is published, up to about 5 minutes of age accepted, the receiving
   machine always checks again) and its decision history, and add the changelog fragment
   (it also says that every project on a machine now publishes its own presence, phase 3, and that a machine on an older
   release publishes no number, so its hints are passed over).

## Tests

- `tests/portfolio.rs`: move `a_preference_holds_admission_for_another_machine_only_while_it_is_fresh_and_not_busy` to the
  new rule and rename it (the last command of Verify looks for the old name): above 0 holds; 0, missing and stale do not.
- `tests/watcher.rs`: a stale claim hinted to a fresh machine with 0 or no number is taken over; with a number above 0 it
  is left; a fresh *holder* with 0 keeps its claim.
- `supervision_verbs.rs`, test names containing `presence`: a heartbeat with the watcher on publishes a number above 0 that is
  read back from origin; with the watcher off, and at `maxLeads`, it publishes 0; a due lead without a seat takes one off.
  These may skip in a sandbox, so prove the arithmetic in a host unit test that does not.

## Verify

```bash
cargo test -p fgos-supervision portfolio
cargo test -p fgos-supervision watcher
cargo test -p fgos --test supervision_verbs presence
cargo test -p fgos --test backlog_door --test backlog_add --test backlog_checkpoint --test session_write_publish
fgos coding test run --base <branch point>
rg 'preference_holds|running_there|fn is_fresh' apps packages
```

Pass: tests green and the last command finds nothing.

## Rollback

Revert the phase commit: the number is then published as missing, and hints follow the old rule.
