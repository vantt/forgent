---
contract: plan-v1
title: "The doc verbs run from a linked worktree: guard the landed fix against the real route table and close the row"
status: ready
blockedBy: []
base: d00a5e58964923f9bd1568ddd76b64ba71dd4d59
footprint:
  - plans/270102-1014-doc-verbs-in-linked-worktree-close/**
  - apps/fgos/src/invocation_doors.rs
source:
  - p-n3vhv4psyw
  - p-frl6p3k3yq
created: 2027-01-02
---

# The doc verbs run from a linked worktree: guard the fix and close the row

Mode: small. Flags: none. The fix is on main and in the active release; what is left is one test that does not guard the real declaration, and the
live evidence that closes the row. `tiny` would not cover the proof that the test turns red.

## Outcome

`fgos doc locate`, `doc check` and `doc ticket` keep working from a linked worktree with no `.fgos/`, a test fails if the declaration that allows
it is lost, and row `p-n3vhv4psyw` is closed with evidence. Row `p-frl6p3k3yq`, whose live proof is already on main, is closed with it.

## Facts found while planning

- **Cause.** The `doc` route declares `store: require` for the whole verb, so store admission refused its read-only sub-commands wherever the
  current directory had no `.fgos/` (`packages/git/rust/src/store_admission.rs`, `admit_store_access_with`). This does not explain the row's note that
  the same release binary, called directly, worked: today the launcher and the direct binary behave alike. That difference was not reproduced.
- **The fix landed** as `eab4d8686f` (2026-12-29 09:06 +0700, ten minutes after the row was recorded): a `storeless` field on the
  route (`packages/host-runtime/contracts/command-routes.json`, `doc`: `locate`, `check`, `ticket`), read once in
  `apps/fgos/src/invocation_doors.rs`. The row stayed open.
- **Live, 2027-01-02, active release `sha256:d68831b4…`,** from a confined head (`FGOS_CONFINED=1`), through `/home/vantt/.local/bin/fgos`, in the
  linked worktree `261222-1321-free-agent-slots-per-machine-p08`, which has no `.fgos/`:

  | call | result |
  |---|---|
  | `doc locate --json --intend none --draft x` | exit 0, `state: ready`, same `data_hash` as the release binary called directly |
  | `doc check --all` | exit 1 with 41 findings, as the direct call; not refused. Main gives 0 findings and exit 0; that branch's tip is from 2026-12-23 |
  | `doc ticket` with an empty ticket and answer | exit 4, its own message about the answer file; not refused by the store, nothing saved |
  | control: `search-space status --space doc-locate` | still refused `.fgos/ not found`, so the worktree really has no store |

- **Worker trials** (step 1 of phase 14 of `plans/261127-1003-h2-step2-core-write-door`) are recorded in section 8 of that plan's
  `reports/phase-06-report.md`: a writing worker and a read-only worker both ran `doc locate` on 2026-12-30. It does not say whether their
  worktrees lacked `.fgos/`.
- **The gap.** The test that owns the behaviour,
  `doc_locate_check_and_ticket_run_in_a_directory_without_a_store_while_doc_reserve_is_still_refused`, writes its own `doc` route by hand, so it
  cannot see the real one. The worktree tests in `apps/fgos/tests/doc_locate.rs`, `doc_ticket.rs` and `doc_check.rs` pass `--dir`. Two tests call
  `doc check --all` with the real route and no `--dir` (`the_corpus_of_this_repository_checks_clean_as_the_script_recorded` in `doc_check.rs`, and
  the live self-check in `test/scripts/doc-health.test.mjs`): from reading, they turn red without `storeless` only when the checkout they run in has
  no `.fgos/`, and they say nothing about `locate` and `ticket`.
- **A worktree gains `.fgos/` through use** (test and build runs write there), so the live run comes before any of them.
- **The second row, `p-frl6p3k3yq`,** needs only its close. Its live proof ran on 2027-01-01 and is on main (`7d8f75a362`,
  `plans/261230-1740-locate-marks-registered-units/reports/live-proof-270101-retro-rerun.md`): two claims, both ended in an
  `outside the registry:` line, no slip refused. It did not show an accepted attest on a registered page live; only a test covers that.
- `impact-analysis: degraded`: GitNexus is present, its tool is not in this session. The change is inside one test, so callers were not traced.

## Approach

Run the verbs live first, in the plan's own fresh worktree, which also re-runs step 1 of phase 14 of the door plan. Then make the owning test read the
real route, `crate::routing::command_routes()["doc"]`, as another test in the same file already does, and close the row.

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
3. [core] On the active release, through the launcher, from a lead's cage, in the plan's own linked worktree with no `.fgos/` (checked before and after),
   the three verbs answer as from the main checkout: `doc locate` with the same draft gives `state: ready` and the same candidate paths;
   `doc check --all` gives the same exit code and finding count, with the worktree at main's tip; `doc ticket` accepts a real ticket and saves it in the
   worktree's own `.fgos-doc/tickets/`.
4. [core] Step 1 of phase 14 of the door plan passes again on this machine: the lead, one read-only worker and one writing worker each get `state: ready`
   with candidates from `fgos doc locate --json` in a linked worktree, `git status` of main shows nothing new from the calls, and each call left one
   record naming its run or session (in the store for the workers, in the attempt's outbox for the lead). Raw answers are in `reports/`.
5. [core] The live proof that `p-frl6p3k3yq` asks for is on main and says its criterion is met:
   `git show main:plans/261230-1740-locate-marks-registered-units/reports/live-proof-270101-retro-rerun.md | grep -F 'Verdict: criterion 4 met.'`
   prints the line. The proof is not run again.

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

| item | question |
|---|---|
| The row asks for phase 14 step 1 to be re-run, and that step also covers the other machine that runs heads (fg-server2). This plan re-runs it on the machine of the lead only | `q-ux6g3wc23w`: approved 2027-01-02 |

### Split

One phase and one land; the change is one test, and one revert undoes it.

## Owner questions

- `q-ux6g3wc23w` (approval): the owner chose `Approve` on 2027-01-02, with the item under Beyond the rule. Run frame: dispatches=8,
  mutatingDispatches=4, rigorFloor=standard.
- `q-v4emtshaea` (merge): the owner chose on 2027-01-02 to close `p-frl6p3k3yq` through this plan: one more source row and criterion 5. Everything
  approved before, the run frame included, stays as it was.

## Reality check

Reader: a fresh agent that did not write the plan, 2027-01-02, on the draft landed as `d00a5e5896`. Nobody but the planner has read the corrections.
Worst case: of the draft it read, the row closes while its phase 14 condition was never met. Of the corrected plan, one failed pre-land verify or a live
run that has to be repeated in a fresh worktree; production code does not change.
Not checked: the owning test and the two `doc check --all` tests were not run with or without `storeless`; the test edit was not compiled;
a lead's and a worker's real write access was not tried; fg-server2 was not looked at; which command creates `.fgos/` in a worktree is not known.

| finding | disposition |
|---|---|
| The criteria leave out the cage, the equal answers and the phase 14 re-run of the row's Done-when | accepted: criteria 3 and 4; the other machine is under Beyond the rule |
| The live run came after the tests, when the worktree may already have `.fgos/`, and named no worktree | accepted: it is step 1, in the plan's own worktree, checked before and after |
| No executor for the live run; a worker would not prove a head's cage | accepted: the lead runs it, the two workers run only their own call |
| Two existing tests may turn red, and the first step could not disprove the gap | accepted: facts corrected, the step removed |
| The test edit leaves a needless borrow that the pre-land clippy refuses | accepted: step 2 passes `route`, and the phase runs clippy with `-D warnings` |
| The cause does not explain why the direct binary worked | accepted: said in Facts |
| The 41 findings have no comparison with main | accepted: main's result added; criterion 3 compares at main's tip |

## Risks and rollback

- **Failure modes.** The test could be changed and still not guard the declaration; criterion 1 exists for that. Production code does not change.
- **Rollback.** Revert the land commit.
