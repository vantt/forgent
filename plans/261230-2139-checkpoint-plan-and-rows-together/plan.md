---
contract: plan-v1
title: "A checkpoint lands a done plan and its rows together, or holds that plan alone"
status: running
lead: head:lead-forgent-261230-2139-checkpoint-p
host: fg-server-sqs7es
blockedBy: []
footprint:
  - plans/261230-2139-checkpoint-plan-and-rows-together/**
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/tests/backlog_checkpoint.rs
  - docs/platform/work-state/spec.md
  - changelog.d/261230-2139-checkpoint-plan-and-rows-together.md
base: dca283cde6
source:
  - plans/discussions/ds-vw32sp3qkk-discover-p-zmt4sl2wmt/DISCUSSION.md
  - p-zmt4sl2wmt
created: 2026-12-30
---

# A checkpoint lands a done plan and its rows together

Mode: standard. Flags: existing covered behavior, and a wrong fix blocks every checkpoint of a machine or lands wrong statuses. The change is small, but
`small` would skip the proof those two need. One phase: one function and one test file.

This is the first piece of the direction the owner chose on 2026-12-31 (`q-co5uyda6us`): move the backlog renders off main. The rest of that direction is designed
under row `p-e5hfbk7yuj`, not here.

"The discussion" is `plans/discussions/ds-vw32sp3qkk-discover-p-zmt4sl2wmt/DISCUSSION.md`; D1 to D4 are its decisions.

## Outcome

`fgos backlog checkpoint` no longer refuses everything because one finished plan still reads `running` in its `plan.md`. A finished plan and the rows it
closes reach the trunk in the same checkpoint or not at all. When a file really cannot be taken, its plan alone is held back and named in the warnings, and
the rest lands.

## Facts found while planning

Read in the code and the git history; nothing was run or reproduced yet (D1 makes that step 1 of the phase).

- **What fails.** `checkpoint_load` leaves out a file whose hand edit it refuses. A plan already judged `done` can be such a file: its `plan.md` keeps
  `running`, while the rows in `request.closing` still close and render `done`. The index generator then refuses `drift-done-item-plan-running`, correctly.
- **The trigger that fits 2026-12-30** (plan `261230-1740-locate-marks-registered-units`, row `p-nqu7y7rr3j`):
  1. This machine rendered the plan as `ready` (`c9ea888888`) and kept that text in its render ledger, `.fgos/cache/work-render.json`, one per machine.
  2. The `running` render (`4839fafd28`) has no message in this checkout's reflog, unlike local commits, so it probably came from the other machine.
  3. The plan turned `done`, which releases its claim (work-state spec, "Claim ref").
  4. The load compares the trunk's `running` with the old `ready`, takes it for a hand edit, and refuses it `claim-not-held`, because no claim holds the plan
     (`check_artifact_status`, `packages/work-item/rust/src/model/artifact.rs`). The file is skipped, and the refusal above follows.
  5. It cleared at 21:37 with `ce86bab814`. The ledger's version of the row `p-nqu7y7rr3j` names a writer on `fg-server2` at 14:37:16Z, six seconds after that
     commit: the other machine, whose ledger knew its own render, closed the row.
- **2026-12-26 fits too** (`261225-2308-fast-p-xlsrv65xxn`). The last render made here (`52758be301`) has phase 1 `running`; the later one (`8e4f4c844a`, not in the local
  reflog) has it `parked`, and by then the store had the phase and the plan `done` (friction record of 2026-12-26T03:12Z). A file that says `parked` gives no reason or
  lifter, so it is refused and skipped although the plan's own status did not differ. It was rendered `done` 8 h 39 min later.
- **2026-12-19 is less certain** (`261219-1634-fast-p-7t2jdbzscj`): the landed file and the later render differ in `lead` and `base`, claim fields a file may not write.
  Change 1 does not depend on the trigger.
- **What exists and is reused.** The checkpoint already holds a plan back when a row cannot close and judges again without it (`HeldPlan`, the loop in `render`).
- **The item's own cause does not hold** (discussion summary): rendered files are written before the index step, and
  `a_plan_the_store_calls_done_closes_its_backlog_and_todo_rows_at_the_checkpoint` covers the ordinary path.
- `impact-analysis: degraded`: GitNexus is present, its tool is not in this session. Callers were traced with `rg`; `apps/fgos/tests/session_write_publish.rs`
  compiles the same source file and must stay green.

## Approach

1. **Hold the plan when the load skips one of its files (D2).** After `port.load` answers, `render` looks for a skipped path that is the `plan.md` of an accepted
   plan or the file of a row that plan cites under `source` and does not keep open. Such a plan joins `held` with the skip's code and detail, the writes roll back to the mark, and the loop judges
   again without it: the path an `unclosed` answer takes today. A row file counts too, because D2 says both or neither.
   An accepted plan is held as well when it would close a row that a held plan names under `source`, `keepOpen` entries included, repeated until nothing changes. The
   drift rule reads `source` alone, so otherwise that plan closes the row while the held one still reads `running`: the same refusal again. This holds for every held
   plan, also one `judge` held because its rows did not resolve, so the rows come from the held plan's file, not from its closing rows. Each pass holds at least one
   more plan, so it ends.
2. **No drift check added to the store-rendered index (D4).** `checkpoint_index` has none, but after change 1 it never receives rows closed under a held plan. A
   test proves it for both index paths.

**What stays.** On the trigger above, this machine still takes the other machine's render for a hand edit. The finished plan and its rows then stay unrendered, with a
warning at each checkpoint, until the machine that rendered it last runs a checkpoint; that is how 2026-12-30 cleared. Everything else lands meanwhile. Step 2 of the
chosen direction removes the cause by deleting the per-machine render ledger.

**Rejected.** Relaxing or reordering `drift-done-item-plan-running` (D2). Teaching the load to recognise another machine's render from the event record, the second
change of the earlier draft: it repairs the ledger that the chosen direction deletes. Sharing the ledger between machines, for the same reason.

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| A plan is held for long with nobody told | medium | the warning names plan, file and reason; the test reads it, then repairs the file and sees the next checkpoint close both |
| The trigger is not the real one | medium | step 1 must be red with the recorded refusal text before any code changes |
| The refusal returns through a row that a held and an accepted plan both cite | medium | tests: both close it; the held one keeps it open; the held one was held by `judge` |
| The judge loop does not end | low | each pass adds a plan to `held`; the test has two plans skipped at once |

## Acceptance criteria

1. [core] Before the fix, tests in `apps/fgos/tests/backlog_checkpoint.rs` fail with `checkpoint-row-invalid` and `drift-done-item-plan-running` for a `done`
   plan whose last render came from another machine, once with the plan `running` and once with only a phase changed to `parked`; after it, the same checkpoint
   succeeds, holds that plan and its row, and lands the other files. The red output is in `reports/`.
2. [core] When the load skips a `done` plan's `plan.md`, or the file of a row it closes, that checkpoint lands neither the plan's `done` nor any of its rows',
   names the plan and the reason in its warnings, and lands the other files. A second `done` plan that would close a row the held
   plan cites is held with it, also when the held plan lists that row under `keepOpen` and when `judge` held it. After the file is repaired the
   next checkpoint lands them all. Proven with the generator's index and with the store's index (`cargo test -p fgos --test backlog_checkpoint`).
3. [core] `drift-done-item-plan-running` is unchanged: `git diff <branch point> -- apps/fgos/src/wiring/portfolio.rs` is empty and
   `cargo test -p fgos --test all portfolio_check` passes.
4. [core][live-proof: supervisor] On the activated release, for 7 days no checkpoint is refused `drift-done-item-plan-running` because of a skipped file; a plan
   held for that reason is named in the warnings of a checkpoint that landed.

## Non-goals

The drift rule itself. A row that is `done`, or closes, while another plan citing it is not finished: a different cause of
the same refusal, older than this item. A row whose file or store already says `done` before the checkpoint, while its
plan is held: it needs a hand edit or an earlier close, and holding the plan does not undo it. A skipped `plan.md` that also has a pending widen (`p-gs42lr5rxf`).
The checkpoint timeouts of 2026-12-26. The render ledger's verdict on another machine's render, and everything else of the chosen direction.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The hold of a plan whose file the load skipped | work-item | extends the existing hold in `render`; survivor: work-item; retired: none |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Reproduce and hold](phase-01-reproduce-and-hold.md) | - | apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/tests/backlog_checkpoint.rs, docs/platform/work-state/spec.md, changelog.d/261230-2139-checkpoint-plan-and-rows-together.md, plans/261230-2139-checkpoint-plan-and-rows-together/reports/** | 1 | running |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan branch | fgos coding verify --base main --worktree <plan-branch worktree> | lead |
| the one land | fgos land checkpoint-plan-and-rows-together/plan | lead |

Criterion 4 does not hold the plan: at close the lead opens its backlog row, due 7 days after the release that carries the change is activated, waiting on
`owner:supervisor`.

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| The row's Done-when says a plan whose fact is done renders `done` in the same checkpoint that closes its row. On the recorded trigger this plan delivers "both or neither" (D2): plan and row stay unrendered, with a warning, until the other machine runs a checkpoint. No upper limit; recorded waits were 5 minutes and 8 h 39 min | `q-zk33bir4g5`: approved 2026-12-31 |

### Split

One phase and one land; one revert undoes it.

## Owner questions

- `q-co5uyda6us` (direction): the owner chose on 2026-12-31 to move the backlog renders off main. This plan was cut to change 1 for it. Options and measurements:
  [the analysis](reports/analysis-261230-2226-backlog-checkpoint-off-main.md).
- `q-zk33bir4g5` (approval): the owner chose `Approve` on 2026-12-31, with the item under Beyond the rule. Run frame: dispatches=14, mutatingDispatches=6,
  rigorFloor=standard.

## Reality check

Reader: two fresh agents that did not write the plan. The first, 2026-12-30, read the draft landed as `7e2c328b9b`, which still had a second change; the second,
2026-12-31, read the cut text landed as `0da1ab2157`. Nobody but the planner has read the corrections made after the second.
Worst case: a finished plan and its rows stay unrendered, with a warning at each checkpoint, for as long as the other machine runs none.
Not checked: any red or green result, since no build or test was run; the ledger and reflog of `fg-server2`; the 2026-12-19 trigger; whether other readers of
`plan.md` act wrongly while a finished plan still reads `running`.

| finding | disposition |
|---|---|
| First: two finished plans citing one row: holding one lets the other close the row, and the refusal returns | accepted: change 1 holds both; criterion 2 |
| First: the 2026-12-26 case does fit: a phase changed to `parked` | accepted: fact corrected after checking both commits; a `parked` test added |
| First: the reproduction is not red in the plain test scene, and `running_plan` renders too late | accepted: phase step 1 forces the generator and builds its own scene |
| First: a missing reflog message is weak evidence for step 5 of the trigger | accepted: the row's recorded version is cited instead |
| First: three findings on the second change (ledger `position`, folding later events, a landed hand edit replaced without a question) | accepted: closed by removing that change |
| Second: the `parked` reproduction is not red: the store must have moved phase 1 on first | accepted: phase step 1 and the 2026-12-26 fact |
| Second: "shares a closing row" misses `keepOpen` rows, plans held by `judge`, and rows listed only under the first plan | accepted: change 1 uses the held plan's `source`; criterion 2, phase steps 2 and 3 |
| Second: a row already `done` escapes the hold, and a skipped one is not matched | accepted: a skipped row file is matched by the cited ids; the already-`done` cases are a named non-goal |
| Second: the finished plan may stay unrendered, narrower than the row's Done-when | accepted: under Beyond the rule, for the owner |
| Second: D1's check of the withheld and held paths was made conditional | accepted: phase step 1 always does it |
| Second: a skipped `plan.md` with a pending widen is still committed | deferred: older than this plan, and the widen must not be lost; row `p-gs42lr5rxf` |

## Risks and rollback

- **Failure modes.** A plan is held that should land: the checkpoint still lands the rest and says why, which is better than today's full refusal. The reverse load
  is not changed, so no hand edit is treated differently.
- **Rollback.** Revert the land commit and activate a release without it. No stored format changes. Rows a checkpoint closed stay closed, as they do today.
