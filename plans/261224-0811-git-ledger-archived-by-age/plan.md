---
contract: plan-v1
title: "Old Git journal receipts are archived on time, crowded or not"
status: draft
base: 6be488112f9e9a738344b57f442987db72d5b4d8
blockedBy: []
footprint:
  - packages/git/rust/src/wal.rs
  - packages/git/rust/src/incidents.rs
  - packages/git/rust/tests/incidents.rs
  - apps/fgos/src/wiring/git_housekeeping.rs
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
hour, and archiving has its own time. On a machine where the keeper runs, an old receipt leaves within about 3 hours
of passing its 6 hours, with nobody running `fgos git compact` and no supervisor session alive.

## Acceptance criteria

1. [core] With few or no retained operations, a pass is due when the last one is an hour old or there was none, and it
   archives receipts past their age. A pass younger than an hour is not due unless the directory is crowded.
   Proof: `a_large_ledger_alone_is_archived_when_a_pass_is_overdue` in `packages/git/rust/tests/incidents.rs`, which
   fails on the old rule, and a test of the stamp ages in `apps/fgos/src/wiring/git_housekeeping.rs`.
2. [core] A pass whose chain budget is already spent still archives old receipts. Proof:
   `a_pass_whose_chain_budget_is_spent_still_archives_old_receipts` in the same test file, which fails on the old code.
3. [core] A pass that stopped at the ledger's bound says so (`fgos.git.pass_end` is `bound`), and the next one is due
   after 5 minutes, not an hour, so a backlog drains at up to 5,000 entries per pass. Proof: tests in the same two files.
4. [core] No other rule moves: `cargo test -p fgos-git` passes, including the two-row age test, and no pass runs in a land.
5. [core] `docs/platform/git/spec.md` states the new rule, and section 20 records the measured cause.
6. [core][live-proof: supervisor] 24 hours after the release that carries this plan is activated, on fg-server, the
   `fgos.git.journal-pass` records under `.fgos/observe/records` since activation show no gap over 3 hours while the
   machine was up, and at least one `complete` pass in the last 3 hours.
7. [core][live-proof: supervisor] At the same time, `time fgos git status` on fg-server answers in under 10 seconds on
   the second of two runs in a row. This needs a release that also carries plan `261224-0746-git-status-one-journal-scan`;
   if it does not yet, this proof moves to 24 hours after the release that does.

## Non-goals

- The time that claim and presence entries stay (30 days, row `p-42y2bz3c6r`).
- Which finished chains are compacted (plan `261224-0717-git-journal-drains-finished-transfers`).
- How a status reads the journal (plan `261224-0746-git-status-one-journal-scan`).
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
  then stops at its first entry. The pass of 2026-12-21 shows it: 269 chains, 20.2 seconds, 0 archived.
- *Whether the sweep ran at all from 2026-12-14 to 21 is not known.* No record tells. The journal was well over the
  threshold on 2026-12-21, which suggests it did not. Since plan `261221-1511` the scheduler starts the keeper, with no
  supervisor session.

Passes are frequent now because finished claim transfers keep the directory crowded. Plan `261224-0717` ends that, so
without this plan the archive would run less often afterwards.

**The change.**

1. The sweep's door takes one more input, "overdue", and is renamed `compact_git_journal_when_due`. A pass is due when
   the directory is crowded or the pass is overdue. The pass itself stays `compact_git_journal`.
2. The sweep calls a pass overdue when its stamp is missing or an hour old. When the last pass left ledger entries at its
   bound, it writes `more` into the stamp, and the next is overdue after the usual 5 minutes.
3. `PassBound.deadline` becomes two budgets, each counted from the start of its own part: 20 seconds for chains, as
   today, and 10 for the ledger. `Archived` gains `stopped_at_bound`, as `Drained` has.

**Alternatives rejected.** A threshold on the ledger's entry count: entries that stay 30 days would hold it exceeded for
good, and below it old receipts would stay. Checking every entry's age on every sweep: up to 150,000 file lookups every
5 minutes. Archiving before chains under the shared deadline: a slow ledger would then starve the chains.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Make a pass due by time and give the archive its own budget](phase-01-pass-due-by-time.md) | - | packages/git/rust/src/wal.rs, packages/git/rust/src/incidents.rs, packages/git/rust/tests/incidents.rs, apps/fgos/src/wiring/git_housekeeping.rs, packages/git/contracts/mutation-census.v1.json, docs/platform/git/spec.md, changelog.d/261224-0811-git-ledger-archived-by-age.md | 1 | draft |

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
| The row says the ledger stays bounded. This plan bounds the fetch and push receipts (`remote-*`). Claim and presence entries still stay 30 days and may reach about 150,000, until row `p-42y2bz3c6r` is done. | pending: the approval question |
| The row says "on a machine that fetches and pushes all day". It holds only where the keeper runs (`watcher.enabled`, off by default). | pending: the approval question |
| The status time on fg-server (criterion 7) is reached only together with plan `261224-0746-git-status-one-journal-scan`. | pending: the approval question |

### Split
One phase and one land: the rule and the budget change the same functions, and one revert undoes them.

## Owner questions

The approval question is asked after the reality check.

## Risks and rollback

| Risk | Level | What proves or limits it |
|---|---|---|
| A slow disk lets the 10 seconds end before the listing does, always at the same entries | low | criterion 3 records `bound` and retries in 5 minutes; the live proof wants a `complete` pass |
| A pass may spend 30 seconds instead of 20, off the land path, in a keeper run. The budget only stops new work: under load one pass of 2026-12-23 took 162 seconds | low | the budgets are constants in one file; `fgos.duration` is recorded per pass |
| A quiet journal is now read once an hour | low | at most 256 chains; the 9 passes of 2026-12-24 took at most 6.7 seconds |
| Plans `261224-0717` and `261224-0746` change `wal.rs`, `incidents.rs`, their tests, the spec and the census | medium | the one that lands later rebases and regenerates the census |

An unreadable chain still stops the whole pass before the archive, as today; the sweep raises an event for it.

Impact-analysis: degraded. GitNexus is configured, but this planning session had no tool to call it, so callers were
traced with `git grep`: the sweep's door has one caller and one
test, and `PassBound` is built in `git_housekeeping.rs` and in the tests.

Rollback: `git revert` of the land commit. Archived entries come back with `fgos git compact --restore-archive`.
