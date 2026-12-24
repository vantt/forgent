---
contract: plan-v1
title: "Old Git journal receipts are archived on time, crowded or not"
status: running
lead: head:lead-forgent-261224-0811-git-le-9ce65
host: fg-server2-jdp2bv
base: efbf60d53c417de495c734d331db106762ddc4c3
blockedBy: []
footprint:
  - packages/git/rust/src/wal.rs
  - packages/git/rust/src/incidents.rs
  - packages/git/rust/tests/incidents.rs
  - apps/fgos/src/wiring/git_housekeeping.rs
  - packages/supervision/rust/observe-kinds.json
  - packages/git/contracts/mutation-census.v1.json
  - docs/platform/git/spec.md
  - changelog.d/261224-0811-git-ledger-archived-by-age.md
  - plans/261224-0811-git-ledger-archived-by-age/**
source:
  - p-djw435fsb4
created: 2026-12-24
---

# Old Git journal receipts are archived on time, crowded or not

Mode: small (one rule and one budget, in one component and its caller)

## Outcome

fgOS keeps one small ledger entry for every finished fetch and push. An entry should leave the scanned ledger 6 hours
after it was written. Today that happens only when a different directory, the one of retained operations, is crowded,
and only with the time that work leaves over. After this plan a housekeeping pass is also due when none ran for an
hour, and archiving has its own time. On a machine where the keeper runs, an old receipt leaves within 4 hours of
passing its 6 hours (one hour, plus the wait for the next keeper run, whose longest gap seen was 152 minutes), with nobody
running `fgos git compact` and no supervisor session alive.

## Acceptance criteria

1. [core] With few or no retained operations, a pass is due when the last one is an hour old or there was none, and it
   archives receipts past their age. A pass younger than an hour is not due unless the directory is crowded.
   Proof: `an_overdue_pass_archives_old_receipts_although_the_directory_is_not_crowded` in
   `packages/git/rust/tests/incidents.rs`, which fails on the old rule, and a test of the stamp in
   `apps/fgos/src/wiring/git_housekeeping.rs`.
2. [core] A pass whose chain budget is already spent still archives old receipts. Proof:
   `a_pass_whose_chain_budget_is_spent_still_archives_old_receipts` in the same test file, which fails on the old code.
3. [core] A pass that stopped at the ledger's bound says so (`fgos.git.pass_end` is `bound`), and the next one is due
   after 5 minutes, not an hour, so a backlog drains at up to 5,000 entries per pass. A pass record says when the pass
   ran because it was overdue (`fgos.git.trigger` is `overdue`). Proof: tests in the same two files.
4. [core] No other rule moves: `cargo test -p fgos-git` passes, including the two-row age test, and no pass runs in a land.
5. [core] `docs/platform/git/spec.md` states the new rule, and section 20 records the measured cause.
6. [core][live-proof: supervisor] On fg-server, 24 hours after the release that carries this plan is activated, the
   `fgos.git.journal-pass` records since activation show no more than 4 hours between two `complete` passes while the
   machine was up (a complete pass leaves no receipt past its age), and at least one pass with the trigger `overdue`.
   The trigger fires only once the directory is no longer crowded, which needs plan
   `261224-0717-git-journal-drains-finished-transfers` active. Without such a pass the supervisor looks again each day
   for 7 days, then records what it saw and asks the owner.
7. [core][live-proof: supervisor] In the same check, `time fgos git status` on fg-server answers in under 10 seconds on
   the second of two runs in a row. Both times are recorded with the chain and ledger counts and `/proc/pressure/io`.
   It needs plans `261224-0717` and `261224-0746-git-status-one-journal-scan` active, and has the same last day.

## Non-goals

- The time that claim and presence entries stay (30 days, row `p-42y2bz3c6r`).
- Which finished chains are compacted. Plan `261224-0717` (row `p-fkbm6ao62y`) covers that: finished claim and presence
  transfers leave the operation directory. It does not change when a pass is due.
- How a status reads the journal. Plan `261224-0746` (row `p-5tprbf4be4`) covers that: one reading instead of up to
  five. It does not make the ledger smaller.
- A new config key, verb, record kind or journal format, or a second cleanup mechanism.
- Starting the keeper where `watcher.enabled` is off, and the orphaned `bwrap git` processes the row mentions.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The rule for when a journal housekeeping pass is due | `git` | extends the sweep's door in `incidents.rs`; survivor: git; retired: `compact_git_journal_when_crowded`; at: packages/git/rust/src/incidents.rs |

## Design

**Measured cause** (fg-server, `fgos.git.journal-pass` records, read 2026-12-24 08:10):

| Day (UTC) | Passes | Chains compacted | Ledger entries archived |
|---|---|---|---|
| 2026-12-14 | 1 | 229 | 2,916 |
| 2026-12-15 to 20 | 0 | 0 | 0 |
| 2026-12-21 | 1, stopped at its bound | 269 | 0 |
| 2026-12-22 | 187 | 2,233 | 157,168 |
| 2026-12-23 | 183 | 1,220 | 2,446 |

- *The trigger does not see the ledger.* `compact_git_journal_when_crowded` asks only whether more than 256 operation
  directories exist. This is proven in the code.
- *Chains eat the archive's time.* Both parts share one 20 second deadline and chains go first; `archive_old_ledger`
  then stops at its first entry. Two passes show it: 2026-12-21 (269 chains, 20.2 seconds, 0 archived) and 2026-12-22
  10:39 (51 chains, 20.8 seconds, 0 archived). Since then 20 more passes ran over 20 seconds with 1 to 18 chains and were
  recorded `complete`; the archive was probably cut short there too, but a record does not split the time.
- *The sweep probably did not run at all for part of the time*, the row's second reading. The journal was well over the
  threshold on 2026-12-21, and the pass that stopped at its bound had no successor for 21 hours. The first recorded
  watcher tick is one second before the pass that ended this gap. No record proves it. This plan does not fix a keeper
  that does not run; since plan `261221-1511` the scheduler starts it, with no supervisor session.
- *Ledger size on fg-server*, from other plans' reports: 22,272 entries on 2026-12-22, 10,661 on 2026-12-24 at 07:46.
  The spread of ages was not read: a hook keeps agents out of `.git`, and no fgOS verb prints it.

Passes are frequent now because finished claim transfers keep the directory crowded. Plan `261224-0717` ends that, so
without this plan the archive would run less often afterwards.

**The change.**

1. The sweep's door takes one more input, "overdue", and is renamed `compact_git_journal_when_due`. A pass is due when
   the directory is crowded or the pass is overdue. The pass itself stays `compact_git_journal`.
2. The sweep calls a pass overdue when its stamp is missing or an hour old. When the last pass left ledger entries at its
   bound, it writes `more` into the stamp, and the next is overdue after the usual 5 minutes. A failed pass is stamped
   too, so a journal that cannot be read is not tried on every keeper run. When only the chains stopped at their
   bound, crowding decides, as today.
3. `PassBound.deadline` becomes two budgets, each counted from the start of its own part: 20 seconds for chains and 20
   for the ledger, so neither gets less than today. `Archived` gains `stopped_at_bound`, as `Drained` has; the
   JSON of `fgos git compact` shows it.
4. The declared values of `fgos.git.trigger` gain `overdue`; `sweep` keeps meaning a crowded directory.

**Alternatives rejected.** A threshold on the ledger's entry count: entries that stay 30 days would hold it exceeded for
good, and below it old receipts would stay. Checking every entry's age on every sweep: up to 150,000 file lookups every
5 minutes. Archiving before chains under the shared deadline: a slow ledger would then starve the chains.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Make a pass due by time and give the archive its own budget](phase-01-pass-due-by-time.md) | - | packages/git/rust/src/wal.rs, packages/git/rust/src/incidents.rs, packages/git/rust/tests/incidents.rs, apps/fgos/src/wiring/git_housekeeping.rs, packages/supervision/rust/observe-kinds.json, packages/git/contracts/mutation-census.v1.json, docs/platform/git/spec.md, changelog.d/261224-0811-git-ledger-archived-by-age.md | 1 | running |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the branch | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| The row asks that a large ledger alone makes a pass due. The rule here is time, not size: a pass is due each hour, whatever the ledger's size. | `q-qimm2f2gvw`: approved |
| The row says the ledger stays bounded. This plan bounds the fetch and push receipts (`remote-*`). Claim and presence entries still stay 30 days and may reach about 150,000, until row `p-42y2bz3c6r` is done. | `q-qimm2f2gvw`: approved |
| The row holds for any machine that fetches and pushes all day. The plan holds only where the keeper runs (`watcher.enabled`, off by default). | `q-qimm2f2gvw`: approved |
| The row says a status on fg-server answers in seconds under load. The proof is under 10 seconds on the second of two runs, and only with plans `261224-0717` and `261224-0746` active. | `q-qimm2f2gvw`: approved |
| The row asks for the spread of entry ages first. It was not read; the cause rests on the code and the pass records. | `q-qimm2f2gvw`: approved |

### Split
One phase and one land: the rule and the budget change the same functions, and one revert undoes them.

## Owner questions

`q-qimm2f2gvw` (approve the end state): the owner answered `Approve` on 2026-12-24, which accepts the five items under
Beyond the rule. The 30 days of claim and presence entries stay as they are.

`q-6s55zfvxw6` (approve the run frame): the owner chose `Duyệt khung 8 lượt` on 2026-12-24: at most 8 dispatches, 3 of them
writing, 12 seat launches per dispatch, rigor floor high. The case is `wf-run-1798086293580-edc66d0c`.

## Reality check

Reader: a fresh agent started for this check, which did not write the plan and wrote no file.
Worst case: on a saturated disk the ledger listing runs out of its time pass after pass, and old receipts stay until a
retry finds a warm cache. Where the keeper does not run, as probably happened for 21 hours on 2026-12-21, nothing is
archived and this plan does not help.
Not checked: no build or test was run, so "fails on the old code" is from reading; the current ledger count and age
spread; how a pass splits its time between chains and ledger; a listing of 150,000 entries; whether the sweep raised
errors between 2026-12-14 and 22; row `p-42y2bz3c6r`, which has no file on main yet.

| finding | disposition |
|---|---|
| Criterion 6 already passes on today's code | accepted: it now asks for a pass with the trigger `overdue`, which today's code cannot record, and for complete passes |
| Criterion 7 left out plan 0717, had no last day and narrowed the row silently | accepted: both plans named, 7 days, counts and disk pressure recorded, put to the owner |
| The row's size rule became a time rule without telling the owner | accepted: under Beyond the rule, and the test is named after the real rule |
| "The cause is measured first" is only partly met | accepted: counts, the 21 hour gap and the first tick added; the age spread is put to the owner |
| The 10 second ledger budget had no measurement behind it | accepted: 20 seconds, never less than today; the 20 long passes are cited and the risk is now medium |
| "About 3 hours" depends on the keeper's cadence | accepted: 4 hours, with the longest gap seen |
| A missing stamp after a failed pass means an attempt on every keeper run | accepted: a failed pass is stamped too |
| A stamp dated in the future, a chain-only bound, the 30 second claim and the new JSON field were not stated | accepted: all four are now in the Design, the risks or the phase |

## Risks and rollback

| Risk | Level | What proves or limits it |
|---|---|---|
| A slow disk lets the 20 seconds end before the listing does, always at the same entries | medium | criterion 3 records `bound` and retries in 5 minutes; the live proof wants a `complete` pass |
| A pass may spend 40 seconds instead of 20, off the land path, in a keeper run. That is not a cap: reading the chains comes before the budget is checked, and one pass of 2026-12-23 took 162 seconds | low | the budgets are constants in one file; `fgos.duration` is recorded per pass |
| A quiet journal is now read once an hour | low | at most 256 chains; the 9 passes of 2026-12-24 took at most 6.7 seconds |
| Plans `261224-0717` and `261224-0746` change `wal.rs`, `incidents.rs`, their tests, the spec and the census | medium | the one that lands later rebases and regenerates the census |

An unreadable chain still stops the whole pass before the archive, as today; the sweep raises an event for it.

Impact-analysis: degraded. GitNexus is configured, but this planning session had no tool to call it, so callers were
traced with `git grep`: the sweep's door has one caller and one
test, and `PassBound` is built in `git_housekeeping.rs` and in the tests.

Rollback: `git revert` of the land commit. Archived entries come back with `fgos git compact --restore-archive`.
