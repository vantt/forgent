# The print replaces the checkpoint

Capability: `code:implement`. Decisions D1, D3, D4. Criteria 5, 7, 8, 15 of [plan.md](plan.md).

## Inputs

- `backlog_print.rs` of phase 3 and its `reports/print-slot-hold.md`; `packages/work-item/rust/src/render` (`render_item_over`, `render_index`, `archive_moves`).
- Everything that names the old command: `rg -l 'backlog checkpoint|backlog_checkpoint|work-item-checkpoint|pending-files' apps packages core`.
- `core/config-standard/scheduler.yaml` (`builtinJobs`), `packages/distribution/contracts/doctor-registry.v1.json`, `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md` section 3 (what a pointer row may do).

## Files it may write

The footprint of phase 8 in `plan.md`.

## Steps

1. Full print: every row file whose text the record holds, the index, the archive moves. The index gains a section with the status, holder and machine of each plan and discussion that has not ended. File names stay as they are; a new row's name comes from the convention door.
2. Guards per file: no text in the record, leave it; main's copy differs from the last print's, leave it and name it with `fgos backlog import <path>`; before the first print the copy must match the record's text (criterion 15). A row that cannot be rendered is written with
   a warning line and its last good text.
3. `fgos backlog print [--json]` in the manifest, the routes and the door contract. Answer: `printed`, `nothing-to-print`, `skipped`, or a refusal, with the files left alone and why. Built-in job `backlog-print` with `backlog.print.intervalSec` and `backlog.print.enabled` in the config standard and schema.
4. Delete `backlog_checkpoint.rs`, its test file, the reverse load inside `session write`, the pending row files, the render ledger and the `work-item-checkpoint` lock. Move what other modules still use (`artifact_facts`, `widen_refusal`) to the module that owns it. For each deleted test name the
   test that owns the behaviour now, or say the behaviour is gone. A pending row file an old release left is still read by `import --text`.
5. Permissions: remove `backlog checkpoint` and `plans/backlog/*` from every persona; `backlog print` is allowed for supervisor and secretary, and `session write` refuses a printed file by naming the `backlog set` command. No permission is added elsewhere.
6. Doctor: one read-only pointer row that shows the age of the last print and warns when it is over three intervals; it never fails and never repairs.
7. Tests `broken_row`, `plain_clone` (a clone read with git and a text reader only), `unmatched_text`, a hand-edited file, and the job in the scheduler table.

## Verify

```bash
cargo test -p fgos --test backlog_print
cargo test -p fgos --test session_write_publish
cargo test -p fgos-session-host
cargo test -p fgos-land
cargo test -p fgos --test all backlog_door_schema
fgos coding authority check --diff <branch point>
fgos coding test run --base <branch point>
```

Pass: all green, and the `rg` of Inputs finds nothing in `apps` and `packages`, except the reader of an old release's pending row files.

## Rollback

Revert the phase's commits on the plan branch.
