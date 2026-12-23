---
contract: plan-v1
title: "Measure true and false supervisor wakes over 24 hours through one recorded door"
status: draft
priority: P1
blockedBy: []
source:
  - p-3b7h4nmbvs
  - p-kaukxf2xwf
  - p-ib5ar6pqxj
footprint:
  - plans/261219-2355-measure-supervisor-wakes-true-false/**
  - packages/supervision/rust/observe-kinds.json
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/tests/permissions.rs
  - apps/fgos/tests/supervision_verbs.rs
  - core/watcher/README.md
  - docs/platform/observe/spec.md
  - changelog.d/261219-2355-supervisor-wake-judged-records.md
  - core/skills/fgos-supervisor/SKILL.md
  - .agents/skills/fgos-supervisor/SKILL.md
  - plugins/fgOS/skills/fgos-supervisor/SKILL.md
created: 2026-12-19
---

# Measure true and false supervisor wakes over 24 hours

## Outcome

The owner asked on 2026-12-19 (row p-3b7h4nmbvs) to answer two debt rows with one measure and one report:

- **p-kaukxf2xwf**: how many supervisor wakes in 24 hours are false on a release that carries fix e5833f6a2e (the
  watcher's fallback wakes only kinds whose action is `wake-supervisor`). e5833f6a2e is on main; the activated release
  on 2026-12-19 is `v0.2.0-rc.45` (tag at f6e4ea1831, 2026-12-18), which carries it.
- **p-ib5ar6pqxj**: the `lead-turn-ended` and `session-idle` wakes over 24 hours at the new limits
  (`watcher.sessionIdleLimit: 2`), each judged true or false by the definition in `core/watcher/README.md`. The window
  2026-12-15T03:00Z to 2026-12-16T03:00Z had 14 `lead-turn-ended` wakes and 0 `session-idle` wakes, none judged.

After this plan:

1. A judged wake is a recorded fact. A new kind, `fgos.coordination.wake-judged`, is declared beside the other
   coordination kinds in `packages/supervision/rust/observe-kinds.json`. Its subject is the wake record's own
   subject. That is not an event id: the watcher passes the raised event's kind as the trigger and the event's
   subject (a lead role, a run id) as the subject (`packages/supervision/rust/src/watcher.rs`, `fn wake`). One subject
   can wake twice in a window, so the record also carries `fgos.coordination.wakeAt`, the wake record's own instant.
   It carries the wake's trigger, a verdict (`true`, `false` or `unjudged`) and one reason line. The window is the
   query's `--since`/`--until` and the release is named in the report, so neither is an attr: a verdict written live
   knows neither. It sits under the `fgos.coordination.` prefix on purpose. A confined head's request socket
   accepts only that prefix for `metrics record` (`packages/run-supervisor/rust/src/head_relay.rs`,
   `COORDINATION_KIND_PREFIX`), so the supervisor can write it with no new relay rule.
2. `core/watcher/README.md` replaces its "Re-measure" paragraph with the one measurement door. The door is the
   query that counts wakes per trigger and outcome, the true/false definition, the evidence each verdict reads, and
   the `fgos metrics record --json -` call that writes verdicts. Both rows are answered by that door, so one measure
   serves both.
3. A verdict is written when the evidence is live. The supervisor already reads the named head
   (`fgos session read`) when it handles a `lead-turn-ended` or `session-idle` event
   (`core/skills/fgos-supervisor/SKILL.md`, "One wake"). The skill now has it record one `wake-judged` verdict per
   event it handled, in one `metrics record` call before `fgos supervisor done`, judged from what it saw then. A
   wake that the records can judge afterwards (`session-no-result` from `fgos.run.settled`) is judged in phase 2.
   Any other wake with no live verdict counts as `unjudged`.
4. One 24-hour window on the activated release is measured through the door, on the machine whose watcher raised
   the wakes. Its report, `reports/wake-measure.md`, gives the count per trigger and outcome and the true, false and
   unjudged counts for every wake, `lead-turn-ended` and `session-idle` named apart. The query
   `fgos metrics query --kind fgos.coordination.wake-judged --by fgos.supervisor.trigger --by fgos.coordination.verdict --agg count`
   gives back the same numbers.
5. If the false rate is worth fixing, a named follow-up row is opened and nothing is fixed here (row p-3b7h4nmbvs,
   Done when). "Worth fixing" means at least one false wake for p-kaukxf2xwf ("a new row is opened if it is not
   zero"). For `lead-turn-ended` and `session-idle` it means at least one false wake per trigger, the same bar,
   because the child row sets no other.

State on 2026-12-23: phase 1 is on main and was in the release active on fg-server for the whole window (digest
`sha256:eb6435b1...`, activated 2026-12-21T14:01:57Z; the next release was activated at 2026-12-23T04:05:10Z, after the
window closed). The first watcher tick there is 2026-12-22T03:25:48Z, so the 24-hour window is 2026-12-22T03:25:48Z to
2026-12-23T03:25:48Z. fg-server is the measuring machine. The supervisor took the measure there and landed a first
`reports/wake-measure.md` (commit 25b799dec3). It is not yet the answer, for four reasons that phase 2 now corrects:

- **Its 535 "wakes" are records, not wakes.** One `wake()` call writes one `fgos.supervisor.wake` record for the wake
  itself, and further records of the same kind for each plan it holds or admits and each head it stops
  (`packages/supervision/rust/src/wake.rs`, `admit_ready`, `close_finished`, `stop_stuck`). Those have no true or
  false, so the 405 unjudged and the 76 percent rest on a mixed population. This was read from the code; the planner
  may not query the records, so how many of the 535 are not wakes is unknown until phase 2, step 2.
- **`session-no-result` was left unjudged for a wrong reason.** The report says `core/watcher/README.md` has no rule for
  it. The section "`session-no-result`" there defines both the true and the false wake.
- **Only 130 wakes found one of the 419 live verdicts.** The report allowed 30 minutes between a verdict's `wakeAt` and the
  wake. `wakeAt` is the event's instant, and an event can wait in the queue longer than that.
- **The table per trigger and outcome is missing, and no follow-up row was opened,** although false wakes were found.

What the plan found while planning (2026-12-19, on fg-server; the first point is superseded by the state above):

- This machine recorded 18 `fgos.supervisor.wake` records in 7 days, all with trigger `manual`, and no
  `fgos.watcher.tick` records. Observe records are local to the machine that writes them. The wakes to judge live
  on the machine whose watcher runs, which the open questions name as fg-server2. The plan names no `host`, because
  neither the row nor the owner named one. The window did run on fg-server, which holds the watcher ticks.
- A verdict on `lead-turn-ended` or `session-idle` cannot be made after the fact, because no record keeps what the
  lead was doing at the time. `fgos.head.state` had 26 records in 7 days, one current state per head and no busy or
  idle history. `fgos.coordination.act` had 62 records, none saying what the supervisor found. Judged afterwards,
  most of these wakes would be `unjudged` and row p-ib5ar6pqxj would stay unanswered. That is why the verdict is
  recorded live (Outcome item 3), and why the window starts only after the release carrying phase 1 is activated.
  A wake the records cannot judge is still `unjudged`, never guessed. The unjudged count is part of the answer.

## Acceptance criteria

1. [core] `packages/supervision/rust/observe-kinds.json` declares `fgos.coordination.wake-judged` (subjects `event`
   and `session`, as the wake record's; attrs `fgos.supervisor.trigger`, `fgos.coordination.wakeAt`, `fgos.coordination.verdict` with the closed values `true|false|unjudged`,
   `fgos.coordination.reason`; prunable, retention 30d like
   its siblings). Proof: the extended test in `apps/fgos/tests/supervision_verbs.rs` (phase 1 names it). A
   wake-judged record sent through `fgos metrics record --json -` is stored. The same record with verdict `maybe` is
   refused and counted, and nothing is written for it. A confined head's request socket forwards it.
   `cargo test -p fgos --test supervision_verbs <test name>`.
2. [core] `core/watcher/README.md` holds the measurement door in one section: the count query, the true/false
   definition per trigger (`session-no-result`, `lead-turn-ended`, `session-idle`, and any other trigger seen in the
   window), the evidence each verdict reads, and the exact `fgos metrics record --json -` call with one example
   record. The old "Re-measure" paragraph is replaced, not kept beside it. `docs/platform/observe/spec.md` names the
   kind in the line that lists `fgos.coordination.act`. A `changelog.d/` fragment says what a user can now query.
   Proof: `rg -n "wake-judged" core/watcher/README.md docs/platform/observe/spec.md changelog.d/`.
3. [core] The supervisor persona in `packages/session-host/contracts/head-permissions.v1.json` holds a
   `metrics query` row (`allow`, `read: true`), as the owner answered q-2uhe2ybncd with A on 2026-12-20. A supervisor
   head is answered `allow` for `metrics query --kind fgos.supervisor.wake`, and a lead head is still asked. Proof: the
   permission table's owning test, extended in phase 1.
4. [core] `core/skills/fgos-supervisor/SKILL.md` ("One wake") has the supervisor record one `wake-judged` verdict per
   event it handled, in one `fgos metrics record --json -` call before `fgos supervisor done`. The verdict carries the
   event's kind, subject and instant, and a reason from what the supervisor read. The rendered copies are rebuilt
   with `npm run build:skills`. Proof: `rg -n "wake-judged" core/skills/fgos-supervisor/SKILL.md
   .agents/skills/fgos-supervisor/SKILL.md plugins/fgOS/skills/fgos-supervisor/SKILL.md`, and the skill-surface
   check of the pre-land verification is clean.
5. [core] On the machine whose watcher raised the wakes, over one 24-hour window that starts after the activation of a
   release carrying phase 1 (so it also carries e5833f6a2e, at `watcher.sessionIdleLimit: 2`), every `fgos.supervisor.wake` record
   of the window has a verdict, written live or in phase 2. `reports/wake-measure.md` names the machine, the window, the
   release digest, the count per trigger and outcome, and per trigger the true, false and unjudged counts, with one
   reason line per false or unjudged wake. Proof: the report, and the `wake-judged` query above, whose numbers the
   report reconciles (phase 2, step 5). The report counts the records that are wakes apart from those that are not (phase 2, step 2), and gives the false
   share over the wakes only.
6. [core] For each of p-kaukxf2xwf (all triggers), and `lead-turn-ended` and `session-idle`
   of p-ib5ar6pqxj: when it has at least one false wake, a follow-up row is opened. It is opened with
   `fgos backlog add --input -`, linked `--discovered-from` the child row, and names the count and the false-wake
   reasons. With no false wakes, the report says no row is needed. Proof: the row ids, or the "none" line, in the
   closing report.
7. [core] The closing gate `fgos release check --worktree <plan worktree>` answers `noNewRed` against the branch
   point.

## Non-goals

- Fixing any false wake. A cause found here goes into the follow-up row (row p-3b7h4nmbvs, Done when).
- Judging wakes automatically. No query definition, watcher code or new verb judges a wake. The verdict is the
  supervisor's judgment, made when it handles the event (or, for `session-no-result`, read from recorded evidence),
  and written as a record. Turning the judgment into a query
  definition is a candidate for the follow-up row, if a later measure shows it pays.
- Measuring more than one 24-hour window, or comparing a "before e5833f6a2e" window. That release left the machine
  long ago, and the rows ask for the count after the fix.
- Any change to watcher limits (`watcher.sessionIdleLimit`, `watcher.actions.*`).
- Moving Observe records between machines.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Observe kind `fgos.coordination.wake-judged` (a judged wake as a record) | `supervision` | declared beside `fgos.coordination.act` in the owner's own declaration file; Observe holds no list of coordination kinds (`docs/platform/observe/spec.md`); no new port, verb or module; at: packages/supervision/rust/observe-kinds.json |
| the measurement door (count query, verdict definition, the record call) | `supervision` | survivor: core/watcher/README.md; retired: the "Re-measure after the release" paragraph of core/watcher/README.md |
| the supervisor records a verdict per handled event | `supervision` | one step in the existing "One wake" procedure of the supervisor skill; no new verb |
| `metrics query` read row for the supervisor persona (owner answer q-2uhe2ybncd: A) | `session-host` | one data row in the existing permission table; no code |

## Phases

| id | title | depends-on | footprint | status |
|---|---|---|---|---|
| 1 | [Declare the judged-wake kind and write the measurement door](phase-01-judged-wake-kind-and-door.md) | - | packages/supervision/rust/observe-kinds.json, packages/session-host/contracts/head-permissions.v1.json, packages/session-host/rust/tests/permissions.rs, apps/fgos/tests/supervision_verbs.rs, core/watcher/README.md, docs/platform/observe/spec.md, changelog.d/261219-2355-supervisor-wake-judged-records.md, core/skills/fgos-supervisor/SKILL.md, .agents/skills/fgos-supervisor/SKILL.md, plugins/fgOS/skills/fgos-supervisor/SKILL.md | done |
| 2 | [Correct the measure of the 24-hour window, open follow-ups](phase-02-measure-and-report.md) | 1 | plans/261219-2355-measure-supervisor-wakes-true-false/reports/ | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| count the window's wakes per trigger and outcome | fgos metrics query --kind fgos.supervisor.wake --by fgos.supervisor.trigger --by fgos.supervisor.outcome --agg count --since <start> --until <end> | supervisor |
| write the verdicts of one wake (live), and the phase 2 verdicts | fgos metrics record --json - | supervisor |
| read the verdicts back | fgos metrics query --kind fgos.coordination.wake-judged --by fgos.supervisor.trigger --by fgos.coordination.verdict --agg count | supervisor |
| open a follow-up row for a false rate worth fixing | fgos backlog add --input - | lead |
| closing gate on the plan's own change | fgos release check --worktree <plan worktree> | lead |
| land the plan branch | fgos land <plan branch> | lead |

`metrics record` is `allow` for the supervisor persona and not for the lead (no row, so a lead is asked). The
supervisor therefore runs phase 2 steps 1-5: the lead asks for it once with
`fgos supervisor raise --kind coordination-help --ref plan:261219-2355-measure-supervisor-wakes-true-false --reason "correct the wake measure"`
and carries the report into its closing report. Phase 1 added the supervisor's
`metrics query` read row (q-2uhe2ybncd, answered A). Phase 2 waits on no release and no window any more. Criteria 5 and
6 are proven by the report on main, so they are not `live-proof`, and the source rows close only when the plan is `done`
with the corrected measure in hand.

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| a read grant: `metrics query` for the supervisor persona | q-2uhe2ybncd |

### Split
There are two phases in series, because phase 2 needs phase 1 (the kind and the live verdict step) to be on an
activated release for a whole window. They are not split further: the work is one declaration, one doc section, one
skill step and one measurement. Both rows share
the one measure, as the parent row asks, so they are not split per row.

## Owner questions

- q-2uhe2ybncd: Let the supervisor read Observe records (`metrics query`) so it can measure wakes unattended?
  Answered A on 2026-12-20: add one read-only `metrics query` row for the supervisor persona (the secretary inherits
  it), and no write row, no other persona, and no change to the request-socket record prefix.

- q-soau4vwqlk (open, asked 2026-12-23; replaces q-lji3a3ht7b and q-el4ix6uduj, whose facts were out of date or wrong): May this
  plan be set `ready` so fg-server corrects the count and closes the plan? The row p-3b7h4nmbvs says to keep the plan
  `draft` and never set it `ready`, because the fg-server supervisor would admit it. fg-server is now the measuring
  machine, but no record lifts that instruction. Until the owner answers A the plan stays `draft`; after A,
  pin the plan first, because the records are only on fg-server and the answer names that machine:
  `fgos backlog set plan:261219-2355-measure-supervisor-wakes-true-false --host fg-server-sqs7es`. Then
  `fgos backlog set plan:261219-2355-measure-supervisor-wakes-true-false --status ready` is the next step. On 2026-12-23
  `fgos coding plan check --as ready` from this confined head failed on two points: no `base`, and "unknown state null"
  for the acknowledged question q-2uhe2ybncd, which is the reader defect of row p-tnzd2tweod. If the door refuses
  `ready` for the second reason, the supervisor is asked to run the same argv outside a confined head.

## Risks and rollback

- **The correction starts late.** The wake records are not prunable, but `wake-judged` records may be pruned after 30
  days (`packages/supervision/rust/observe-kinds.json`), so correct the measure before about 2027-01-21.
- **Many wakes are unjudged** because the supervisor was not the one that handled them, or forgot the step. That is itself the finding. The report counts
  them, and the follow-up row names the missing record, not a guess.
- **Rollback.** Revert the phase 1 commit, which removes the kind, the doc section, the skill step and the permission
  row. Records
  already written stay in the store and are pruned after 30 days, like any other `fgos.coordination.*` record.
