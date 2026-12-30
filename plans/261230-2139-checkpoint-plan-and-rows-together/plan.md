---
contract: plan-v1
title: "A checkpoint lands a done plan and its rows together, and never takes another machine's render for a hand edit"
status: draft
blockedBy: []
footprint:
  - plans/261230-2139-checkpoint-plan-and-rows-together/**
  - apps/fgos/src/wiring/backlog_checkpoint.rs
  - apps/fgos/tests/backlog_checkpoint.rs
  - docs/platform/work-state/spec.md
  - changelog.d/261230-2139-checkpoint-plan-and-rows-together.md
base: 74c267ec04ff5671d6ebce6bafe576fc7a0ca2bd
source:
  - plans/discussions/ds-vw32sp3qkk-discover-p-zmt4sl2wmt/DISCUSSION.md
  - p-zmt4sl2wmt
created: 2026-12-30
---

# A checkpoint lands a done plan and its rows together

Mode: standard. Flags: existing covered behavior, and a wrong fix blocks every checkpoint of a machine or lands wrong statuses. The change is small, but
`small` would skip the proof those two need. One phase: both changes sit in one function chain and one test file.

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
  5. It cleared at 21:37 with `ce86bab814`, also without a local reflog message: the other machine's ledger knew its own render.
- **Two older cases, less certain.** 2026-12-19 (`261219-1634-fast-p-7t2jdbzscj`): the landed file and the later render differ in `lead` and `base`, claim fields a
  file may not write. 2026-12-26 (`261225-2308-fast-p-xlsrv65xxn`): it too cleared with a commit that is not in the local reflog, but the last two `running`
  renders differ only in the phase row, which the trigger above does not explain by itself. The hold (change 1) does not depend on the trigger.
- **While a claim is held** the same stale comparison gives the verdict "both sides" and asks the owner a question nobody needs.
- **What exists and is reused.** The checkpoint already holds a plan back when a row cannot close and judges again without it (`HeldPlan`, the loop in `render`).
  The load already recognises an unrendered store value on a machine with an empty ledger (`unrendered_tip_fields`, `prior_field_snapshots`). A machine whose
  ledger is old, not empty, was left out.
- **The item's own cause does not hold** (discussion summary): rendered files are written before the index step, and
  `a_plan_the_store_calls_done_closes_its_backlog_and_todo_rows_at_the_checkpoint` covers the ordinary path.
- `impact-analysis: degraded`: GitNexus is present, its tool is not in this session. Callers were traced with `rg`; `apps/fgos/tests/session_write_publish.rs`
  compiles the same source file and must stay green.

## Approach

1. **Hold the plan when the load skips one of its files (D2).** After `port.load` answers, `render` looks for a skipped path that is the `plan.md` of an accepted
   plan or the file of a row that plan closes. Such a plan joins `held` with the skip's code and detail, the writes roll back to the mark, and the loop judges
   again without it: the path an `unclosed` answer takes today. Each pass holds at least one more plan, so it ends. A row file counts too, because D2 says both
   or neither.
2. **Read another machine's render as the store's own value.** When the ledger entry is older than the trunk, a field counts as an unrendered store value if the
   file's value equals the trunk's and the record held that value after the entry's position. The store wins: no refusal, no question. This extends the rule for
   an empty ledger, limited to the time after the last render, so a landed hand edit back to an older value still asks.
3. **No drift check added to the store-rendered index (D4).** `checkpoint_index` has none, but after change 1 it never receives rows closed under a held plan. A
   test proves it for both index paths.

**Rejected.** Relaxing or reordering `drift-done-item-plan-running` (D2). Only change 1: it stops the blockade, but the plan stays held on this machine until the
other one renders it. Only change 2: any other skip brings the refusal back. Sharing the ledger between machines: a new mechanism for what the event record
already tells.

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| A real hand edit is taken for a foreign render and lost | medium | tests: an uncommitted edit is still refused; a landed edit to a value the record did not hold since the last render still asks |
| A plan is held forever with nobody told | medium | the warning names plan, file and reason; the test reads it, then repairs the file and sees the next checkpoint close both |
| The trigger is not the real one | medium | step 1 must be red with the recorded refusal text before any code changes |
| The judge loop does not end | low | each pass adds a plan to `held`; the test has two plans skipped at once |

## Acceptance criteria

1. [core] Before the fix, a test in `apps/fgos/tests/backlog_checkpoint.rs` fails with `checkpoint-row-invalid` and `drift-done-item-plan-running` for a `done`
   plan whose `running` render came from another machine; after it, the same checkpoint renders the plan `done`, closes its row and files no owner question. The
   red output is in `reports/`.
2. [core] When the load skips a `done` plan's `plan.md`, or the file of a row it closes, that checkpoint lands neither the plan's `done` nor any of its rows',
   names the plan and the reason in its warnings, and lands the other files. After the file is repaired the next checkpoint lands both. Proven with the
   generator's index and with the store's index (`cargo test -p fgos --test backlog_checkpoint`).
3. [core] An uncommitted hand edit of a claim field is still refused, and a landed hand edit to a value the record did not hold since the last render still becomes
   one owner question (same command).
4. [core] `drift-done-item-plan-running` is unchanged: `git diff <branch point> -- apps/fgos/src/wiring/portfolio.rs` is empty and
   `cargo test -p fgos --test all portfolio_check` passes.
5. [core][live-proof: supervisor] On the activated release, a plan last rendered `running` by the other machine and set `done` here is landed `done` with its row
   by this machine's own checkpoint.

## Non-goals

The drift rule itself. The render ledger's format or place. A row already `done` while another plan citing it still runs: a different cause of the same refusal,
older than this item. The checkpoint timeouts of 2026-12-26.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The hold of a plan whose file the load skipped | work-item | extends the existing hold in `render`; survivor: work-item; retired: none |
| The foreign-render rule for an older ledger entry | work-item | extends the empty-ledger rule in `checkpoint_load`; survivor: work-item; retired: none |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Reproduce, hold, recognise](phase-01-reproduce-hold-recognise.md) | - | apps/fgos/src/wiring/backlog_checkpoint.rs, apps/fgos/tests/backlog_checkpoint.rs, docs/platform/work-state/spec.md, changelog.d/261230-2139-checkpoint-plan-and-rows-together.md, plans/261230-2139-checkpoint-plan-and-rows-together/reports/** | 1 | draft |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan branch | fgos coding verify --base main --worktree <plan-branch worktree> | lead |
| the one land | fgos land checkpoint-plan-and-rows-together/plan | lead |

Criterion 5 does not hold the plan: at close the lead opens its backlog row, due 24 hours after the release that carries the change is activated, waiting on
`owner:supervisor`.

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

One phase and one land: change 1 without change 2 leaves plans held on one machine, and one revert undoes both.

## Owner questions

The approval question is asked after the reality check.

## Reality check

Pending: a fresh reader checks the landed draft.

## Risks and rollback

- **Failure modes.** A plan is held that should land: the checkpoint still lands the rest and says why, which is better than today's full refusal. A hand edit is
  lost: criterion 3 guards it.
- **Rollback.** Revert the land commit and activate a release without it. No stored format changes. Rows a checkpoint closed stay closed, as they do today.
