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
   that release was built from (D1, D4). It is the land `measure-land-slot.py` judges when the lead runs it.
2. [core] The report says whether that land names transaction steps only, as D2 defines it.
3. [core] The report says "AC1-live met" only when `slotHeldMs` is under 10,000 and criterion 2 holds, otherwise
   "AC1-live not met" (D3). It also gives the script's `all:` line, so one fast land does not hide slower ones.

## Non-goals

- Making the land faster, or changing what it records.
- A new land made only to be measured.
- Paths lands (`fgos land --paths`): AC1-live is about branch lands.

## Approach

Every land a head session asks for leaves its complete `--json` answer in a ticket file under
`.fgos/runtime/head-tickets/` of the main checkout. That is the answer D1 asks for, with the step names, and it names the
release binary that ran the land. So the measurement exists already: a script in this directory reads the tickets, and
the lead runs it and writes the report.

**Which land is judged is fixed here, before the run:** the newest Rust-touching branch land whose release was built
from a commit that contains `8381f776ab`, the commit that changed the land. Nobody picks a land by its number.

Rejected: waiting for the next Rust land and catching its output, because it waits on another plan for data that is
already kept. Rejected: the `fgos.land.attempt` records that the discussion's verify command greps, because they hold no
step names (D1) and no release (D4). Rejected: judging the median of all lands, because AC1-live asks about one land; the
report still shows the spread.

`tailSteps` contains `release-candidate`. AC1 forbids a "candidate" step, meaning one that builds or tests a candidate;
this one only removes the temporary checkout after the push, and AC1's own proof test lists it among the allowed steps
(`packages/land/rust/tests/land.rs`, `a_branch_land_runs_no_command_and_names_only_transaction_steps`).

| Component | Risk | Proof |
|---|---|---|
| reading the tickets | low, read only | the script ran in a planner's sandbox, see Facts |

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
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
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

Pending.

## Risks and rollback

- The newest land when the lead runs the script may take 10 seconds or more. The report then says not met, the row still
  closes because its Done when asks for the measurement, and the lead opens a backlog row for the slow land.
- Tickets are untracked files on fg-server2. If they are gone, the script finds no land and the phase says what to do.
- Rollback: `git revert` of the report's land commit.

## Facts

Checked on fg-server2 on 2026-12-26 with `measure-land-slot.py`:

- The land judged now is `ba500e780b` (2026-12-25 21:08 UTC, 11 Rust files): slot held 7,839 ms, transaction steps only,
  release `sha256:e0fd26a10878…` built from `319ef3812c`. AC1-live would be met.
- Since the change was activated on 2026-12-16 the tickets hold 22 such lands. 9 were under 10 seconds; the shortest was
  7.7 s, the median 10.5 s, the longest 56.6 s. All 22 name transaction steps only.
- Only the newest 5 can be judged: the releases of the other 17 are no longer on the machine, so what they were built
  from cannot be proven. They count in the spread only.
- Lands made outside a head session leave no ticket and are not in these numbers.
