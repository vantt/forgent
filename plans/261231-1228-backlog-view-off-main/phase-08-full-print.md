# The full print

Capability: `code:implement`. Decisions D1, D3, D4. Criteria 5, 7, 15 of [plan.md](plan.md). The old checkpoint still exists beside it until phase 9.

## Inputs

- `backlog_print.rs` of phase 3 and its `reports/print-slot-hold.md`; `packages/work-item/rust/src/render` (`render_item_over`, `render_index`, `archive_moves`).
- `core/config-standard/scheduler.yaml` (`builtinJobs`), `packages/distribution/contracts/doctor-registry.v1.json`, `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md` section 3 (what a pointer row may do).

## Files it may write

The footprint of phase 8 in `plan.md`.

## Steps

1. Print every row file, the index and the archive moves. The index gains a section with the status, holder and machine of each plan and discussion that has not ended. File names stay as they are; a new row's name comes from the convention door.
2. First print only (no marker in the index at origin's tip): when row files have no text in the record and the copy has not run on this record, answer `text-not-copied` with their number and the copy command, and print nothing. A row the copy answered `broken` or `unmatched` does not count: its file is
   left alone. After the first print a row file with no text is left alone and named, whatever put it there.
3. A row whose file on main differs from what the last print wrote is left alone and named with `fgos backlog import <path>`; at the first print the file must match the record's text. A row that cannot be rendered is written with a warning line and its last good text.
4. `fgos backlog print [--json]` in the manifest, the routes and the door contract; it takes no path and no text. Answer: `printed`, `nothing-to-print`, `skipped`, `text-not-copied` or a refusal, with the files left alone and why.
5. Built-in job `backlog-print`, with `backlog.print.intervalSec` (14400) and `backlog.print.enabled` (true) in the config standard and schema.
6. Doctor: one read-only pointer row with the age of the last print, the number of files left alone and of rows not copied. It warns when the age is over three intervals or a number is not 0; it never fails and never repairs.
7. Tests `broken_row` (a row that cannot be rendered, a row the copy refused, and a row file added by hand after the first print), `plain_clone` (a clone read with git and a text reader only), `unmatched_text`, a hand-edited file, a project with old files, and the job in the scheduler table.

## Verify

```bash
cargo test -p fgos --test backlog_print
cargo test -p fgos --test scheduler_verbs
cargo test -p fgos-work-item render
cargo test -p fgos --test all backlog_door_schema
fgos coding authority check --diff <branch point>
fgos coding test run --base <branch point>
```

Pass: all green, and the named tests ran.

## Rollback

Revert the phase's commits on the plan branch.
