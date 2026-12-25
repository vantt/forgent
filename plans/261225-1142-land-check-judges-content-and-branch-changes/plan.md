---
contract: plan-v1
title: "A land stops refusing over a main-checkout file it would not change or that already holds the incoming content"
status: running
lead: head:lead-forgent-261225-1142-land-c-1c647
host: fg-server-sqs7es
base: d2d9cf5ca3d62d0a03e66fe20bd266bf97d6fab8
blockedBy:
  - 261224-0813-large-land-and-sync-fit-the-journal
footprint:
  - packages/git/rust/src/land.rs
  - packages/git/rust/tests/land.rs
  - packages/git/rust/tests/land_push_catch_up.rs
  - packages/git/rust/tests/land_crash_matrix.rs
  - packages/land/rust/src/land.rs
  - packages/land/rust/tests/land.rs
  - docs/platform/git/spec.md
  - docs/platform/land/spec.md
  - changelog.d/261225-1142-land-check-judges-content-and-branch-changes.md
  - plans/261225-1142-land-check-judges-content-and-branch-changes/**
source:
  - p-gfclyktgb4
  - p-zud52bjkug
  - p-6gir6iutxi
created: 2026-12-25
---

# A land stops refusing over a main-checkout file it would not change or that already holds the incoming content

Mode: standard (3 flags: data model, public contract, existing covered behaviour). Not smaller: a first attempt as one
fast-lane phase ended on a defect in crash recovery.

## Outcome

`fgos land` puts work on main and then updates the main checkout, the shared working folder. Before that it refuses
when a file with uncommitted changes there would be overwritten (`main-checkout-dirty-overlap`). Two of those refusals
protect nothing:

- The file already holds exactly the content being landed.
- The land would not write the file at all: only main changed it since the branch started.

After this plan both go through and no byte in a main-checkout file is lost. A file that refuses today for any other
reason still refuses, and a branch land finds it before anything is pushed. The refusal has been recorded 35 times since
2026-12-13, the last on 2026-12-25; the records do not say how many were of these two kinds.

## Acceptance criteria

1. [core] A catch-up and a branch land go through when a dirty or untracked main-checkout file already holds the
   incoming content. The file's bytes are unchanged afterwards, `git status` does not list it, and the receipt says
   `reconciled`. Shown for an edited file, a staged edit, a new untracked file, a staged new file, an executable file, a
   name starting with `:`, a file Git would write with other line endings (`text eol=crlf`, LF in the working file), and
   a CRLF file equal to an incoming CRLF blob under `text=auto`. Proof:
   `a_dirty_path_already_at_the_incoming_content_does_not_refuse_the_move` in
   `packages/git/rust/tests/land_push_catch_up.rs`.
2. [core] A path that would lose bytes still refuses `main-checkout-dirty-overlap` before main's ref moves, and file,
   index and ref stay as they were. Shown for other content, another executable bit, a staged version that is neither
   the old nor the incoming one, a staged deletion with the file back in place, a symlink, and one equal path beside one
   unequal path. Proof: `a_dirty_path_that_would_lose_bytes_still_refuses_beside_an_equal_one` in the same file.
3. [core] A dirty path that only the target changed since the branch's base does not refuse the prepare, and a dirty
   path the branch changed still refuses it. Proof: `prepare_judges_only_the_paths_the_candidate_writes` in
   `packages/git/rust/tests/land.rs`; its first half fails on today's code.
4. [core] A dirty path that only the built candidate writes (a declared file of the request) is refused by the prepare,
   so before any push. The refused prepare leaves no candidate worktree, no pin and no open journal chain. This guards
   the Git port: `fgos land` itself declares no file today. Proof:
   `prepare_refuses_a_dirty_path_only_the_candidate_writes_and_leaves_nothing_behind` in the same file.
5. [core] A land or a catch-up killed at any step while such an equal file is present is settled by the existing
   recovery, with the file's bytes unchanged. The move also changes one ordinary file and adds one new file, and both
   reach their incoming content. Proof: the land crash matrix
   (`sigkill_at_every_acknowledged_wal_pin_cas_checkout_and_receipt_boundary` in
   `packages/git/rust/tests/land_crash_matrix.rs`) runs a second time with an equal file present, and
   `an_interrupted_catch_up_with_an_equal_dirty_path_is_settled_by_recovery` in `land_push_catch_up.rs`.
6. [core] `fgos land <branch>` lands and pushes when a file the branch changes is dirty in the main checkout at the
   branch's content. Proof: `a_branch_land_goes_through_over_a_main_checkout_file_already_at_its_content` in
   `packages/land/rust/tests/land.rs`.
7. [core] `docs/platform/git/spec.md` (section 9 and its decision history) and `docs/platform/land/spec.md` (flow and
   refusal table) state the new rule.

## Non-goals

- A deletion already made in the main checkout, a symlink, a submodule or an ignored file, even when equal to the
  incoming one: they refuse as today.
- A dirty file with other content, however it got there.
- An edit made between the prepare and the publish. It is found at publish, after the push, as today.
- An untracked file under `.fgos/` that is not ignored and that the land would add. The check skips it today, and
  `read-tree` refuses after main has moved. This older gap gets its own row (`p-d77a7ua22o`).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Judge whether an overlapping dirty path already holds the incoming content | `git` | extends the existing overlap scan, no second checker; at: packages/git/rust/src/land.rs |
| Put the accepted paths' incoming entries in the index before the tree move | `git` | at: packages/git/rust/src/land.rs |
| One digest field in the land's checkout proof | `git` | internal record of the land journal; at: packages/git/rust/src/land.rs |
| The door's early check passes the commit it compares with | `land` | changes one existing call; at: packages/land/rust/src/land.rs |

## Design

### The prepare judges the candidate (phase 1)

Today the prepare compares main's tip with the branch's tip, so a path only main changed counts as written by the land.
It also judges too early: the merged commit, which is exactly what the land will write, is built a few lines later. The
gate moves to just after that build and judges the merged commit. Nothing is added; one call moves. It follows that:

- a path only main changed is no longer counted (`p-zud52bjkug`);
- a path the door itself writes into the candidate is counted before the push (`p-6gir6iutxi`);
- the rule of phase 2 meets the final content before the push. Without this, content equal to the branch's but not to
  the merged result would pass early and fail after the push.

The door's own early check (`refuse_early`, on the branch's diff from the merge base) stays, so the ordinary refusal
still comes before a candidate is built. The gate at publish stays as it is.

### An equal file is left alone (phase 2)

**The rule.** An overlapping dirty path is accepted when all of these hold; one path that fails refuses the land:

- the incoming commit holds a regular file at that path, and the working file is a regular file reached through real
  directories with the same executable bit;
- the working file is the incoming blob, either byte for byte or as Git would store it (`git hash-object` without and
  with the path's filters). The first covers a CRLF blob under `text=auto`, the second a file Git wrote through a filter;
- the index entry is the old tip's or the incoming one, and is absent only when the old tip has no such path.

**The act.** After main's ref has moved and before `read-tree -m -u`, the accepted paths' incoming entries are written
to the index in one `git update-index --index-info` call. `read-tree` keeps an index entry that already equals the
incoming one and does not touch its file. The working file is never written: an editor's save in that moment simply
shows as a normal uncommitted change. One limit stays: raw Git ignores fgOS's lock, so another version staged by hand
between the check and the index write is replaced in the index. The working file is still untouched.

This departs from the row, which says the door "restores that one path". The first attempt did that and failed: a
restored file that Git does not see as clean makes `read-tree` refuse after main has moved
(`plans/261223-0541-fast-p-gfclyktgb4/reports/lead-261223-0708-land-overlap-escalated.md`).

**Checked on Git 2.53.0** in scratch repositories on 2026-12-25: untracked, edited, staged, executable and nested files,
a file edited again after the check, a smudge filter that does not round-trip, and a CRLF blob being normalised. In all
eight, `read-tree` exited 0, the index equalled the new commit and the working bytes were unchanged. Without the index
write `read-tree` exits 128.

**The receipt.** The index refresh runs after the index write, and staged paths are counted without the accepted ones,
so an accepted path alone answers `reconciled`, not `pending`.

**Recovery.** A crash can now fall between the index write and `read-tree`.

- Land: the journal's proof records the accepted paths' next state as their present bytes, and one optional digest of
  the index with the accepted entries in it. Recovery finishes from the old index or from that one, when the files are
  still as recorded.
- Catch-up: it records no proof. Recovery accepts an index in which every entry that differs from the old tip already
  equals the incoming one. A file changed since then is judged as it stands.

Both find the accepted paths again, so no record grows with their number. They cannot use the check's own scan: it is a
`git status`, which compares with `HEAD`, and `HEAD` has already moved. Recovery looks only at the paths the move
changes that differ from the **old** commit in the index or on disk, after an index refresh. It accepts those that pass
the rule and leaves the others to `read-tree`, which refuses an unsafe one and keeps its bytes. An untouched file never
differs from the old commit, so it is never accepted by mistake.

**Checked** the same way on 2026-12-25, stopped before and after the index write, with a move that changes two ordinary
files and adds one beside two equal ones. Without a later edit every run ended clean. With a file edited after the stop,
`read-tree` either finished and kept the edit, or refused (128) and kept every byte.

### Alternatives rejected

- Restore the old file, then move: failed above, for three separate causes.
- Compare only raw bytes, or only what Git would store: each alone refuses files that are equal in the other sense.
- In the prepare, compare the branch with its merge base: fixes `p-zud52bjkug` only, and leaves the case where the
  branch's content and the merged content differ to fail after the push.

### Prior art

`main_checkout_overlap` is the one scan, shared by the door, the prepare, the publish and the catch-up. It was narrowed
twice, on 2026-11-29 and 2026-12-18 (git spec, section 20). The first attempt's judging step and test cases are in the
branch `261223-0541-fast-p-gfclyktgb4/plan`, on fg-server2 only. They may be reused; nothing here depends on them.

impact-analysis: degraded. GitNexus is present, but on 2026-12-23 its index lacked `main_checkout_overlap` and was
thousands of commits behind. Callers come from a text search: `main_checkout_overlap` is called by `land_gate`, by
`refuse_early` and by tests; `land_gate` by the prepare, the publish and the catch-up. Plan
`261224-1020-paths-land-clean-no-op` will add one more caller.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [The prepare judges the merged candidate](phase-01-prepare-judges-the-candidate.md) | - | packages/git/rust/src/land.rs, packages/git/rust/tests/land.rs, docs/platform/git/spec.md, docs/platform/land/spec.md | 1 | running |
| 2 | [A file already at the incoming content does not refuse, then integrate](phase-02-equal-content-does-not-refuse.md) | 1 | packages/git/rust/src/land.rs, packages/git/rust/tests/land.rs, packages/git/rust/tests/land_push_catch_up.rs, packages/git/rust/tests/land_crash_matrix.rs, packages/land/rust/src/land.rs, packages/land/rust/tests/land.rs, docs/platform/git/spec.md, docs/platform/land/spec.md, changelog.d/261225-1142-land-check-judges-content-and-branch-changes.md | 2 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch | fgos land 261225-1142-land-check-judges-content-and-branch-changes/plan | lead |

### Cleanup
Standing rule. The kept worktree `261223-0541-fast-p-gfclyktgb4-plan` on fg-server2 has uncommitted files, so nobody
deletes it; the closing report says it is no longer needed.

### Beyond the rule
| item | question |
|---|---|
| `p-gfclyktgb4` says the door restores the equal file. Instead the file is left untouched and only Git's index is updated. | q-7w56xzejmi, answered Approve on 2026-12-25 |
| `p-gfclyktgb4` covers any path with equal bytes. A symlink, a submodule, an ignored file and an already deleted file still refuse. | q-7w56xzejmi, answered Approve on 2026-12-25 |
| The Git spec says a staged rename refuses when either half is written by the land. Each half is now judged as its own path, so a rename onto an equal file goes through and the removal of the other half stays staged. | q-7w56xzejmi, answered Approve on 2026-12-25 |
| `p-6gir6iutxi` is added to the two rows the owner asked to plan together, because phase 1 meets its Done when. It names a file that the land's regeneration rewrites; the land has regenerated nothing since 2026-12-16, so only files the door writes are left to prove. | q-7w56xzejmi, answered Approve on 2026-12-25 |
| Run budget: at most 24 agent runs, 9 of them writing (8 runs per phase, and one reserve of 8 for a rework or a refresh against main). | q-7w56xzejmi, answered Approve on 2026-12-25 |

### Split
Two serial phases in the same file, one land: phase 1 is small and phase 2 relies on it, and one revert undoes both.

## Owner questions

- `q-7w56xzejmi`: approve the plan with the five items under Beyond the rule. Answered Approve on 2026-12-25.

## Reality check

Reader: a fresh agent started for this check, which did not write the plan and wrote no file. The corrected recovery
rule was tried by the planner in scratch repositories; the reader did not read the corrected text.
Worst case: as first drafted, a land killed between moving main and updating the folder, with one equal file and one
ordinary file, could not be settled by `fgos git recover`, and every later land on that machine would refuse until a
person repaired it. No file bytes would be lost. With the correction, the cost left is one candidate build under the
merge slot when the prepare refuses something the early check missed. The gain cannot be replayed: the refusal records
hold only the code and the step, so nobody knows how many of the 35 would have gone through.
Not checked: no test was built or run. The code of 261224-0813 is not on this machine, so phase 2 was judged against its
plan text. Windows, macOS, `core.fileMode=false`, sparse checkouts, and the time a candidate build takes here.

| finding | disposition |
|---|---|
| Recovery cannot apply the check's rule: `git status` compares with `HEAD`, which has moved, so ordinary files look dirty | accepted: recovery compares with the old commit; see Recovery, and phase 2 steps 5 and 6 |
| The crash tests change one file only and would pass without the new recovery code | accepted: criterion 5 and phase 2 step 7 need an ordinary and a new file in the move |
| The driver refuses a filter set in the repository's config, so the filter test cannot be built | accepted: criterion 1 uses the `text eol=crlf` attribute, which needs no config |
| A byte-identical CRLF file under `text=auto` would still refuse | accepted: the rule takes raw or stored equality; criterion 1 shows it |
| An untracked file under `.fgos/` that the land adds is skipped by the check, and `read-tree` fails after main moved | deferred: `p-d77a7ua22o`; the Outcome no longer claims it |
| "Nothing to lose" ignores a version staged by hand between check and write | accepted: stated as a limit, here and in the spec |
| The child-process test compares two setups and would miss an extra call on both | accepted: phase 2 step 4 makes it assert that no such call is made |
| The spec steps miss places, and the staged-rename rule changes | accepted: phase 2 step 8 names them; the change is under Beyond the rule |
| An older release answers the new digest field with a parse failure, not recovery required | accepted: risk corrected |
| Criterion 4 cannot be reached from `fgos land` today | accepted: said in the criterion |

## Risks and rollback

| risk | level | what proves it |
|---|---|---|
| An unequal file is taken as equal and its bytes are lost | low | the file is never written; criterion 2 |
| Recovery finishes a checkout it should refuse, or refuses one it should finish | medium | criterion 5, and the existing recovery tests pass with no assertion weakened |
| An ordinary land becomes slower | low | the rule runs only when an overlap was found; the test that counts Git child processes of a catch-up also asserts that a clean one makes none of the new calls |
| A refused prepare now has a built candidate to remove | low | criterion 4; it uses the removal every failed prepare uses |
| An older fgOS meets a journal record with the new digest | low | the field is written only when a path was accepted; the older release fails to read the record and changes nothing |

- `blockedBy`: `261224-0813-large-land-and-sync-fit-the-journal` rewrites the checkout proof that phase 2 extends, and
  both its code phases are done. Building on the old form would mean doing it twice.
- `261224-0738-land-refuses-second-plan-branch` and `261224-1020-paths-land-clean-no-op` change other functions of the
  land crate. Whichever lands second refreshes.
- Rollback: run `fgos git recover`, then `git revert` the land. No state outside the repository changes, except journal
  records that recovery has settled.
