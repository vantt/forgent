# Backlog checkpoint: can it stop blocking main?

Asked by the owner on 2026-12-30. Adviser: a Fable agent, two rounds, read-only. The planner measured and checked the claims marked "checked". Nothing was built or run.
Serves row `p-e5hfbk7yuj` (redesign the checkpoint) and goal `p-y62qg6h6ql`.

## Conclusion

As long as rendered files are commits on main, each checkpoint must take main's merge slot, and publishing alone costs about what any land costs. Only publishing the renders to their own
branch makes "a checkpoint cannot block main" true. The way there starts with steps that already remove most of the harm and are needed anyway.

## Measured on fg-server

| Measure | Value |
|---|---|
| Checkpoint lock holds, 12-24 to 12-30 (174); main's merge slot is held at least as long | p50 11 s, max 937 s |
| The same, 12-29 and 12-30 (55) | p50 11.5 s, p90 48 s, max 133 s |
| Total checkpoint hold on 12-30 | about 600 s in 30 holds |
| Total merge-slot hold of all branch lands on 12-30 | about 228 s in 21 lands (paths lands not counted) |
| Merge-slot hold of a landed branch land since 12-28 (40) | p50 8.8 s, p90 21.9 s |
| Files per checkpoint commit since 12-28 (103) | p50 3, max 22 |
| Friction records naming it (63) | 35 cut at 60 s, 13 whole-batch refusals, 8 leftovers in the main checkout |

The 937 s hold came minutes before fix `087ff888e2`. Reading the ledger and all rendered files takes under 0.1 s, so files are not the cost. The split inside a hold is not measured.

## Why it blocks

- Checked: the merge slot is taken first, and sync, judging, rendering, writing into the main checkout, commit, push and settle all run under it (`checkpoint`, `under_slot` in
  `apps/fgos/src/wiring/backlog_checkpoint.rs`). A process cut half-way leaves files in the main checkout, and later lands are refused over them.
- Checked: one bad row refuses the batch, because the index generator judges all rows together.
- Checked: a new row's prose waits in a machine-local pending file, so the other machine sees the row but not its file.
- Checked: a branch land also builds its worktree and merge candidate under the slot (`packages/git/rust/src/land.rs`, after `acquire_or_busy`). This is why the first proposal, "prepare
  outside and publish through the branch land", cannot reach its target of 3 s. The adviser withdrew it on these numbers.

## Options

| | A. Renders on their own branch | B. Renders stay on main, rarely | C. Patch only |
|---|---|---|---|
| Can a checkpoint block main | no | yes, a few times a day | yes, as today |
| One bad item stops the rest | no | no | only the plan case fixed |
| Leftovers in the main checkout | none | still possible | still possible |
| What a tool without fgOS sees | prose on main, status on the view branch | status on main, hours old | as today |
| Decisions changed | D24 (prose, reverse load), D27 (3), D28 (renders reach main) of ds-3in4yb5thk | cadence and grant only | none |

## Recommended: A, in steps that stand on their own

1. **Stop most of the harm, days.** Doors that decide something read plan status from the record, not from a rendered file (`citing_of` and its callers, `backlog_row_path` in `head_claim.rs`). Heads
   stop running a checkpoint at every wake; the keeper runs it on a timer. The keeper runs none today, so this is new work in it. A plan whose file is skipped is held alone (change 1 of the draft plan).
2. **Record-only inputs.** A new row's prose and the last-render fact go into the record; the pending row files and the per-machine render ledger are deleted. This ends the refusals between machines.
3. **Off main.** Build the view outside the main checkout and push it to its own branch by compare-and-swap. One commit removes rendered lines and `plans/backlog.md` from main. A status line someone
   still lands on main is imported.

Separate work: find where a land spends 9 to 22 s under the slot and shorten it. It helps every land and is not a substitute.

## Acceptance

| When | Measure | Target |
|---|---|---|
| After step 1 | checkpoint commits on main | at most 6 a day per machine |
| After step 1 | `verb-timeout` naming a checkpoint | none in 7 days |
| After step 3 | merge-slot holds by a checkpoint | none |
| After step 3 | main checkout after a kill at any step | `git status` unchanged |
| After step 3 | whole-batch refusals | none |
| After step 3 | a row added on one machine | visible on the other with no hand step |

## The draft plan `261230-2139`

Keep change 1 (hold only the affected plan). Drop change 2: it repairs the per-machine ledger that step 2 deletes.

## Not checked

The split of time inside a hold; the size limit of an event for row prose; push rights of a confined head on a view branch; every reader of `plans/backlog.md` in skills and scripts; the
hold log of fg-server2.
