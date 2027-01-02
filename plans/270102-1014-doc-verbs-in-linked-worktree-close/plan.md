---
contract: plan-v1
title: "The doc verbs run from a linked worktree: guard the landed fix against the real route table and close the row"
status: draft
blockedBy: []
footprint:
  - plans/270102-1014-doc-verbs-in-linked-worktree-close/**
  - apps/fgos/src/invocation_doors.rs
source:
  - p-n3vhv4psyw
created: 2027-01-02
---

# The doc verbs run from a linked worktree: guard the fix and close the row

Mode: small. Flags: none. The fix is on main and in the active release; what is left is one test that does not guard the real declaration, and the
live evidence that closes the row. `tiny` would not cover the proof that the test turns red.

## Outcome

`fgos doc locate`, `doc check` and `doc ticket` keep working from a linked worktree with no `.fgos/`, a test fails if the declaration that allows
it is lost, and row `p-n3vhv4psyw` is closed with evidence.

## Facts found while planning

- **Cause.** The `doc` route declares `store: require` for the whole verb, so store admission refused its read-only sub-commands wherever the
  current directory had no `.fgos/` (`packages/git/rust/src/store_admission.rs`, `admit_store_access_with`).
- **The fix landed** as `eab4d8686f` (2026-12-29 09:06 +0700, ten minutes after the row was recorded): a `storeless` field on the
  route (`packages/host-runtime/contracts/command-routes.json`, `doc`: `locate`, `check`, `ticket`), read once in
  `apps/fgos/src/invocation_doors.rs`. The row stayed open.
- **Live, 2027-01-02, active release `sha256:d68831b4…`,** from a confined head (`FGOS_CONFINED=1`), through `/home/vantt/.local/bin/fgos`, in the
  linked worktree `261222-1321-free-agent-slots-per-machine-p08`, which has no `.fgos/`:

  | call | result |
  |---|---|
  | `doc locate --json --intend none --draft x` | exit 0, `state: ready`, same `data_hash` as the release binary called directly |
  | `doc check --all` | exit 1 with its 41 findings, the same count as the direct call; not refused |
  | `doc ticket` with an empty ticket and answer | exit 4, its own message about the answer file; not refused by the store, nothing saved |
  | control: `search-space status --space doc-locate` | still refused `.fgos/ not found`, so the worktree really has no store |

- **Worker trials** (step 1 of phase 14 of `plans/261127-1003-h2-step2-core-write-door`) are recorded in section 8 of that plan's
  `reports/phase-06-report.md`: a writing worker and a read-only worker both ran `doc locate` on 2026-12-30. It does not say whether their
  worktrees lacked `.fgos/`.
- **The gap.** The test that owns the behaviour,
  `doc_locate_check_and_ticket_run_in_a_directory_without_a_store_while_doc_reserve_is_still_refused`, writes its own `doc` route by hand. The
  worktree tests in `apps/fgos/tests/doc_locate.rs`, `doc_ticket.rs` and `doc_check.rs` pass `--dir`. From reading, deleting `storeless`
  from the real route table turns none of these red; phase 1 step 1 proves or disproves that.
- `impact-analysis: degraded`: GitNexus is present, its tool is not in this session. The change is inside one test, so callers were not traced.

## Approach

Make the owning test read the real route, `crate::routing::command_routes()["doc"]`, as another test in the same file already does, instead of
its hand-written copy. Then run the three verbs live with a real ticket, and close the row.

**Rejected.** Closing the row with no change: the behaviour every head depends on would stay unguarded. Dropping `--dir` from the e2e worktree tests:
a second proof at a higher, slower layer. A new test: the owning one exists.

**Risk map.**

| Part | Risk | What proves it |
|---|---|---|
| The changed test still passes with the declaration gone | low | criterion 1: it is seen red with `storeless` removed |
| The real route differs from the copy in a way that breaks the test | low | the test run itself |

## Acceptance criteria

1. [core] With `storeless` removed from the `doc` route in `packages/host-runtime/contracts/command-routes.json`, the owning test fails with
   `.fgos/ not found`; with the file restored it passes: `cargo test -p fgos doc_locate_check_and_ticket_run`. Both outputs are in `reports/`.
2. [core] The test still proves that `doc reserve` is refused there, and holds no hand-written copy of the `doc` route.
3. [core] On the active release, through the launcher, from a linked worktree with no `.fgos/`, `doc locate`, `doc check` and `doc ticket`
   (a real ticket, saved in that worktree's `.fgos-doc/tickets/`) are not refused by the store. Commands, exit codes and the control call are in `reports/`.

## Non-goals

`fgos search-space status` from a worktree (`p-cqhnaysxbk`). The ranking of `doc locate`. The 41 findings of `doc check --all`. The phase statuses
of the door plan, which still read `draft` although its door is on. A changelog line: `doc check` and `doc ticket` are not in a
released version section yet, and the fragment `261227-1757-locate-without-write-access` already says `doc locate` works from a linked worktree.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| None: an existing test reads the existing route table | docs.host-invocation-routing/command-route-descriptor | no new function, verb or contract |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Guard the real route and record the live run](phase-01-guard-and-record.md) | - | apps/fgos/src/invocation_doors.rs, plans/270102-1014-doc-verbs-in-linked-worktree-close/reports/** | 1 | draft |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan branch | fgos coding verify --base main --worktree <plan-branch worktree> | lead |
| the one land | fgos land doc-verbs-in-linked-worktree-close/plan | lead |

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

One phase and one land; the change is one test, and one revert undoes it.

## Owner questions

The approval question is asked after the reality check; its id is written here.

## Reality check

Pending: a fresh reader checks the landed draft.

## Risks and rollback

- **Failure modes.** The test could be changed and still not guard the declaration; criterion 1 exists for that. Production code does not change.
- **Rollback.** Revert the land commit.
