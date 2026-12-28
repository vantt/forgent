---
contract: plan-v1
title: "Record how long a Rust-touching branch land holds the merge slot on the activated release, and close the row"
status: draft
base: 912cb2c710343bc3ba1d11ea5198b2127d5142d6
blockedBy: []
footprint:
  - plans/261226-1159-land-slot-hold-live-measure/**
source:
  - plans/discussions/ds-zsgdjb62tv-discover-p-kw5cgkevvt/DISCUSSION.md
  - p-kw5cgkevvt
created: 2026-12-26
---

# Record how long a Rust-touching branch land holds the merge slot on the activated release, and close the row

Mode: tiny

## Outcome

`fgos land` puts finished work on `main`. While it does, it holds the merge slot, a lock that makes every other land
wait. The plan `261215-1220-land-trunk-transaction-only` removed tests and other commands from the land and promised a
hold under 10 seconds (its criterion AC1-live), which only a real land on an activated release can show. After this plan
a report on `main` states that measurement, met or not met, and row `p-kw5cgkevvt` closes as done. No product code
changes.

## Acceptance criteria

1. [core] A report `reports/land-slot-hold.md` in this directory, on `main`, names one branch land that touched Rust
   files: its commit, its `slotHeldMs`, its `outsideSteps` and `tailSteps`, and the release that ran it with the commit
   that release was built from (D1, D4). It is the land `measure-land-slot.py`
   judges when the lead runs it.
2. [core] That land names transaction steps only, as D2 defines it. If it does not, the row's Done when is not met: the
   plan is not set done and the row stays open.
3. [core] The report says "AC1-live met" only when `slotHeldMs` is under 10,000 and criterion 2 holds, otherwise
   "AC1-live not met" (D3). It also gives the script's `with a ticket:` and `every land:` lines, so one fast
   land does not hide slower ones.

## Non-goals

- Making the land faster, or changing what it records.
- A new land made only to be measured.
- Paths lands (`fgos land --paths`): AC1-live is about branch lands.

## Approach

Every land a head session asks for leaves its complete `--json` answer in a ticket file under
`.fgos/runtime/head-tickets/` of the main checkout. That is the answer D1 asks for, with the step names, and it names the
release binary that ran the land. So the measurement exists already: a script in this directory reads the tickets, and
the lead runs it and writes the report.

**Which land is judged is fixed here, before the run:** of the Rust-touching branch lands that left a ticket, the
newest whose release manifest names a source commit that contains `8381f776ab`, the commit that changed the land. Nobody
picks a land by its number. A land made outside a head session leaves no ticket, so its step names are unknown and D1
rules it out; its hold still counts in the `every land:` line, which reads the attempt records.

Rejected: waiting for the next Rust land and catching its output, because it waits on another plan for data that is
already kept. Rejected: the `fgos.land.attempt` records that the discussion's verify command greps, because they hold no
step names (D1) and no release (D4). Rejected: judging the median of all lands, because AC1-live asks about one land; the
report still shows the spread.

`tailSteps` contains `release-candidate`. AC1 forbids a "candidate" step, meaning one that builds or tests a candidate;
this one only removes the temporary checkout after the push, and AC1's own proof test lists it among the allowed steps
(`packages/land/rust/tests/land.rs`, `a_branch_land_runs_no_command_and_names_only_transaction_steps`).

| Component | Risk | Proof |
|---|---|---|
| reading the tickets and records | low, read only | the script ran in a planner's sandbox, see Facts |

impact-analysis: not needed, no symbol changes.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| None; the measured behaviour belongs to the land | `land` | one script kept with this plan, not shipped |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Measure and record](phase-01-measure-and-record.md) | - | plans/261226-1159-land-slot-hold-live-measure/** | 1 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <path> | lead |
| land the report | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase and one land: there is one measurement and one report.

## Owner questions

None yet; the approval question follows the reality check.

## Reality check

Reader: a fresh agent started for this check, which did not write the plan and wrote no file.
Worst case: a slow land is the newest one when the lead runs the script (23 of 41 took 10 s or more, the slowest 56.6 s);
the report then says not met and the row still closes. The other way round, "met" rests on one land of 7.8 s while most
lands missed the bar; the two spread lines show that.
Not checked: reading the tickets and release manifests from a lead's own sandbox (it works in a planner's); that the
judged release was the activated one at that moment, beyond the ticket naming its binary; a command run inside the hold,
which would show only as time (AC1's own test covers it); the closing gate and the row's automatic close.

| finding | disposition |
|---|---|
| Facts gave a false reason for the 17 lands that cannot be judged: their releases are on the machine, but the manifests record no source commit | accepted: Facts and the script's comment corrected |
| The rule did not say it sees only lands with a ticket; the newer `912cb2c710` has none | accepted: said in Approach and Facts |
| The spread covered 22 of 41 lands | accepted: the script also counts every land from the attempt records, and gives the reader's numbers |
| Criterion 2 let the row close with a non-transaction step named | accepted: the plan is then not done and the row stays open |
| The Verify command passed with lines missing, and a later run may judge another land | accepted: it checks each line in the report, which holds the saved output |
| The lead opened a backlog row itself; the standing rule has it ask the secretary | accepted: phase step 5 mails the secretary |
| On a second reading of the revised text: a command in phase step 4 was split over two lines, and a red Verify there was not explained | accepted: one line in a code block, and the step says so |

## Risks and rollback

- The newest land when the lead runs the script may take 10 seconds or more. The report then says not met, the row still
  closes because its Done when asks for the measurement, and the lead asks the secretary for a backlog row about the slow land.
- Tickets are untracked files of one machine. Where there are none, the script finds no land and the phase says what to do.
- Rollback: `git revert` of the report's land commit.

## Facts

Checked on fg-server2 on 2026-12-26 with `measure-land-slot.py`:

- The land judged now is `ba500e780b` (2026-12-25 21:08 UTC, 11 Rust files): slot held 7,839 ms, transaction steps only,
  release `sha256:e0fd26a10878…` built from `319ef3812c`. AC1-live would be met.
- Since the change was activated on 2026-12-16:

  | Rust-touching branch lands | count | under 10 s | shortest | median | longest |
  |---|---|---|---|---|---|
  | with a ticket | 22 | 9 | 7.7 s | 10.5 s | 56.6 s |
  | every land, from the attempt records | 41 | 18 | 7.0 s | 10.2 s | 56.6 s |

- All 22 with a ticket name transaction steps only.
- Only the newest 5 of the 22 can be judged. The release manifests of the other 17 do not record the commit they were
  built from; recording it began with `392be40674` on 2026-12-25.
- The newest land of all, `912cb2c710` (2026-12-26 04:42 UTC, 67 Rust files, 9,208 ms), has no ticket.
