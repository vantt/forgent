---
contract: plan-v1
title: "The backlog print gives no file to a closed row that has no conventional name"
status: draft
blockedBy: []
source:
  - p-fp2sffqocj
footprint:
  - apps/fgos/src/wiring/backlog_print.rs
  - apps/fgos/tests/backlog_print.rs
  - docs/platform/work-state/spec.md
  - changelog.d/270102-2232-backlog-print-skips-nameless-closed-rows.md
  - plans/backlog-archive/wf-coding-cutover.md
  - plans/backlog-archive/wf-nested-frame-refund.md
  - plans/backlog-archive/wf-physical-rename.md
  - plans/backlog-archive/wf-reopen-watch-measurements.md
  - plans/270102-2232-backlog-print-skips-nameless-closed-rows/**
created: 2027-01-02
base: a6a257f4a49fb754a6f1597e6ecaef24a1ed0d95
---

# The backlog print gives no file to a closed row that has no conventional name

Mode: small. The change is one rule in one file, its test, one spec paragraph and four deletions. It is not `tiny` and
not `lane: fast`, because it deletes tracked files under `plans/`, which the fast lane does not admit.

## Outcome

Releases are no longer stopped by the four archived files the backlog print brought back. A closed row that no file
holds and that the convention door cannot name gets neither a file nor an index row, and the four files are gone from main.

## Cause

Read from the source and the print commits; not yet reproduced by a test (the phase does that first).

- `render` in `apps/fgos/src/wiring/backlog_print.rs` calls `new_path` for every recorded row that no trunk file holds.
  When the convention door refuses the row's id, `new_path` falls back to `plans/backlog/<id>.md`, moved to
  `plans/backlog-archive/` for a closed row.
- The four `wf-*` rows have hand-written ids. They were dropped and re-added under minted ids on 2026-12-15, and their
  files were removed on purpose (`ec1e76cee8`). The first print on main, `f7e648dc5f` (2027-01-02 19:24 +07), added them again.
- The convention test judges every name under `plans/backlog-archive/` and fails on these four.

## Which machine prints

This corrects the timing note of the row, which expected the next old print at about 23:24 on 2027-01-02.

- The machine fg-server prints: its active release is source `912c19a175`, which contains the print (answer of
  `fgos fleet ask fg-server-sqs7es distribution.running-builds`, 2027-01-02).
- The machine fg-server2 does not: its active release, source `ba2b4d12b3`, has no `backlog print` verb.
- Prints landed at 19:24 and at 22:15 on 2027-01-02, less than the 4 hour interval apart. So no safe window of 4 hours
  can be assumed. The cause of the short gap was not found.

A release certifies a clean checkout of the trunk tip taken when it starts, so a later print does not fail it. But the
old print can add the files again until **fg-server** runs a release with the fix. The fixed print would then keep them,
because it keeps every file that exists. Criterion 6 covers this.

## Acceptance criteria

1. [core] A print writes no file and no index row for a closed row that no file holds and that the convention door
   cannot name. Command: `cargo test -p fgos --test backlog_print nameless_closed_row`.
2. [core] An open row with such an id keeps its file and its index row, and a closed row with a minted id and no file
   still gets its archived file. Commands: `cargo test -p fgos --test backlog_print nameless_closed_row` and
   `cargo test -p fgos --test backlog_print plain_clone`.
3. [core] When the printed file of such a closed row is deleted by hand, the next print does not bring it back.
   Command: `cargo test -p fgos --test backlog_print nameless_closed_row`.
4. [core] The four `wf-*.md` files are gone from `plans/backlog-archive/` on main, and the convention test passes on the
   landed tree. Commands: `git ls-tree --name-only origin/main plans/backlog-archive/ | grep /wf-` prints nothing;
   `fgos convention check --all` names no `plans/backlog-archive/wf-` path (on 2027-01-02 it names all four); and
   `test/scripts/convention-conformance.test.mjs` is green on the host, in the pre-land verify.
5. [core] The "Print and import" paragraph of `docs/platform/work-state/spec.md` states the exception.
6. [core][live-proof: supervisor] After both fg-server and fg-server2 run a release with the fix and one print has
   landed since, main has no `plans/backlog-archive/wf-*.md` file and `plans/backlog.md` has no row for the four ids. If
   an old print added the files again before that, they are deleted once more by a lead on a branch of a new small plan
   for the follow-up row, because the supervisor has no door that deletes a printed file. Each repeat asks the owner once.

## Non-goals

- Giving a row with a hand-written id a minted one, or renaming a badly named file that exists: `p-qszir5m3y4`. An open
  row with such an id still has a badly named file, and when it closes that file moves to the archive under the same name.
- Judging `plans/` differently in the convention test or in `checks.recordPaths`.
- Editing `plans/backlog.md` by hand. It links the four files until the next print, and `index-drift` of the portfolio
  check names that difference meanwhile; no check of the pre-land verify or the release runs it.
- The one-line descriptions of the verb in `backlog-door.v1.json` and the command manifest: they stay a summary, and the
  spec holds the exception.

## Approach

The rule covers every id the door refuses, not only the four: ids of older schemes (`STR…`, `p-` with eight hex digits) are
refused too. Such a closed row keeps the file it has; only when someone deletes that file do the file and the index row stay gone.

Chosen: `new_path` answers no path for a closed row the door cannot name, `render` skips that row, and the view given to
`render_index` keeps only the rows that have a file. `render_index` refuses an item without a path (`unknown-item`), and
that strictness stays.

Rejected:

- **Let `render_index` skip items without a path.** It would hide a real defect of any other caller.
- **Write the file under another, valid name.** The name would carry an id the row does not have.
- **Let the print delete the badly named files itself.** Its land consent refuses a deletion with no archive twin, and
  widening that consent opens a door for losing rows.
- **Turn the print off on fg-server until the release.** It needs a config change and a second one to undo it, and a
  forgotten switch stops the backlog copy for everybody. The deletion can be repeated instead.

Prior art: the fallback name came with the full print (`d0782dd7ee`); before it, a row with no file was not written.
The deletion repeats `ec1e76cee8`.

impact-analysis: degraded (GitNexus is present but this session has no tool to call it). `rg` finds `new_path` and
`render` used only inside `backlog_print.rs`; both are private.

| Component | Risk | Proof |
|---|---|---|
| A row disappears from the index | low: only closed rows without a file and without a conventional name | criteria 1 and 2 |
| An open row is hidden | low: the fallback name stays for open rows | criterion 2 |
| An old print adds the files again before the release | medium: a release that starts after it fails once more | criterion 6 |
| Text is lost with the four files | none found: each holds only the line "the record holds no text of this row", and the rows stay in the record | read on 2027-01-02 |

## Authority map

| New thing | Model row | Note |
|---|---|---|
| a closed row with no conventional name has no printed file | `work-item` | extends `new_path` and `render` of the existing print; no new function, verb or contract |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Skip nameless closed rows and delete the four files](phase-01-skip-nameless-closed-rows.md) | - | `apps/fgos/src/wiring/backlog_print.rs`, `apps/fgos/tests/backlog_print.rs`, `docs/platform/work-state/spec.md`, `changelog.d/270102-2232-backlog-print-skips-nameless-closed-rows.md`, `plans/backlog-archive/wf-coding-cutover.md`, `plans/backlog-archive/wf-nested-frame-refund.md`, `plans/backlog-archive/wf-physical-rename.md`, `plans/backlog-archive/wf-reopen-watch-measurements.md` | 1 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <plan-branch worktree> | lead |
| land the plan branch; it deletes tracked files, so the land door asks the owner once | fgos land backlog-print-skips-nameless-closed-rows/plan | lead |
| ask for the release right after the land | fgos supervisor raise --kind release-requested --ref plan:270102-2232-backlog-print-skips-nameless-closed-rows --reason "main has the fixed print and no wf files" | lead |
| ask this machine's supervisor to get fg-server released too | fgos mailbox send --to head:supervisor-forgent --need-ack "<text of phase 1, After the land, step 3>" | lead |
| open the follow-up row of criterion 6 | fgos backlog add --input - | lead |
| give the follow-up row its due instant and owner | fgos backlog set <new row> --not-before <instant> --waiting-on owner:supervisor | lead |

### Cleanup
Standing rule.

### Beyond the rule

| item | question |
|---|---|
| The land deletes four tracked files. The land door asks the owner about every deletion, also inside an approved footprint, so one yes/no question comes at the land. If an old print adds the files again, deleting them again asks once more. | q-bbmhqw5m7o |

### Split
One phase and one land: the files must not go before the fix is ready to follow them, and the whole change is small enough for one lead.

## Owner questions

- `q-bbmhqw5m7o`: approval of this plan, with the deletion of the four files. Answered `Approve` by the owner on 2027-01-02.

## Reality check

Reader: a fresh agent started for this check; it did not write the plan and wrote no file.
Worst case: fg-server gets no release, its old print restores the four files after the land, releases fail again, and each new deletion waits for one owner answer.
Not checked: the new test (not written or run), whether the verify selects the convention test for this diff, the lead's permissions live (read from the table only), why two prints came less than 4 hours apart, and live mail delivery.

| finding | disposition |
|---|---|
| The supervisor, owner of criterion 6, has no door that deletes the files again | accepted: criterion 6 names a lead on a branch of a new small plan, and the owner question each repeat costs |
| A mail to `head:supervisor-*` reaches the supervisor of the lead's own machine, not fg-server's | accepted: the mail asks the local supervisor to relay, with the owner's command as the fallback; mail and row are now host steps |
| The convention test cannot run in a cage without a git addon | accepted: the phase uses `fgos convention check --all`, which was run in a cage and names the four files; the test itself is proven in the host verify |
| `backlog add` takes no due instant and no owner | accepted: a `backlog set` step was added, with a provisional instant |
| The rule also covers ids of older schemes | accepted: said in Approach, and the spec text must say it |
| The Beyond-the-rule item has no answered question yet | accepted: the approval question `q-bbmhqw5m7o` carries it, answered `Approve` |
| `plans/backlog.md` links four missing files until the next print | accepted: said in Non-goals |

## Risks and rollback

- An old print on fg-server adds the files again after the land. The tree on main then fails the convention test until they are
  deleted again. A release that had already started is not affected.
- A release that failed its checks is not retried by itself while only files under `plans/` change
  (`checks.recordPaths`). The land of this plan changes code, so it lifts that hold. A later land that only deletes the
  files again does not; the supervisor then starts `fgos release run` by hand, which is not held.
- Rollback: revert the land commit. That also restores the four files, so releases fail again until they are removed.
