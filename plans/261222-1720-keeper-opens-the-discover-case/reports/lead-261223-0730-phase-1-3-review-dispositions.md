# Phases 1 to 3: review of the existing commits, and what each finding becomes

Reviewed 2026-12-23 at `b7af4265f3` (branch `261222-1720-keeper-opens-the-discover-case/plan`, on fg-server2 only, not
pushed). The code was committed on 2026-12-22, before plan `261222-1138` had landed. No phase is `done`: two blocking
defects are open and the tests that run a judge have not run outside a sandbox.

## Blocking (confirmed by the lead in the code)

| Finding | Disposition |
|---|---|
| B1. An item with its three starts spent still claims a discovery place: `collect_records` (`packages/supervision/rust/src/sources.rs`) calls `start_hold` before `decide` (`keeper.rs`) applies the round cap. Two such items hold everything else with `discover-cap` for good. Breaks O2 and criterion 5. | accepted: an item at its round cap claims no place; test with two capped items ahead of waiting ones |
| B2. `write_discussion` lands the file, then `set_discussion` records its status. A process that ends in between leaves an item that `preparation` never feeds again, so `repair_status` is reached only by hand; that repair also skips the land, the value facts and the case close. | accepted: the keeper can start such an item again and that start completes land, status, facts and close; test for the interrupted write |

## Non-blocking (reported by the reviewer; the fix unit confirms each before changing code)

| Finding | Disposition |
|---|---|
| 1. A clear verdict with no decisions, verify or evidence, or an unclear one with no evidence, is accepted | accepted: it is an unfinished run (decision 4) |
| 2. A hand start and a keeper start can open two cases for one item | accepted: one start per item at a time, with an existing lock |
| 3. A refused land drops a good verdict and the judge runs again | accepted: the next start uses the verdict the case already holds (decision 3) |
| 4. A case stays open when a shaper opened a discussion after a failed judge | accepted: the early return closes the open case |
| 5. A start can count as ended between creating its case and taking its hold | accepted |
| 6. Every waiting item re-reads all case ledgers in a pass | accepted: read once per snapshot |
| 7. `--worktree` with `--item`, and `--frame` on a continued case, are ignored | accepted: refused by name |
| 8. Tests: pull order, `item_start_args`, and `closed` for unclear are not asserted | accepted |
| 8b. `definition.rs` runner expectation not updated | accepted: change it only if it states the runner |
| 9. `run.rs` and `command-routes.json` are outside the footprint | accepted: widen recorded for phase 2, criterion 2 (ticket c-20231-1797985217365) |

## Waits for plan 261222-1138

- D10: effort comes from `size` (light S, standard M, heavy L), risk from `rigor` (low low, standard medium, high and
  critical high). The code asks the judge for S/M/L and low/medium/high directly and silently drops any other word,
  while the skill text still says `size` and `rigor`. Align with `core/skills/_shared/value-facts.md` once it is on main.
- The skill and the task spec are rebuilt on the text that plan lands.

## Tests

- Reported passing by the reviewer: `fgos-workflow` projection and definition (38), the `max_discoveries` unit test.
- Not proven: the `workflow_verbs` tests that run a judge and the `supervision_verbs` keeper-pass test. The reviewer's
  sandbox refused them (no nested bubblewrap, no request socket). They must run outside one before the land.
- Not run: `fgos config check`, `fgos coding verify`, `fgos release check`.

## Order when 261222-1138 is on main

1. Rebase the plan branch onto main.
2. Frame approved (`q-fehn5s65kr`: at most 8 runs, 3 writing, rigor `high`; started before `261222-1138` is done by `q-fvkoe5mo2v`): one unit for the accepted findings and the D10 alignment (`reports/slices.json`; widen
   to `packages/supervision/rust/src/sources.rs` if B1 is repaired there), the focused tests, an independent review.
3. Phase 4. Land not before 2026-12-23T03:25Z.
