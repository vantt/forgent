# Phase 2: the land closes the rows of every plan it turns done

## Inputs

- `plan.md` of this directory, F2 to F7 and "The design". Phase 1 merged into this worktree.
- `packages/supervision/rust/src/land.rs`: `paths_attempt`, `door_files_in`, `close_cited_items_in`, `checkpoint_files`,
  `settle_checkpoint_data`, and the types around `CheckpointPort`.
- `apps/fgos/src/wiring/session_write_publish.rs`: `checkpoint_load_with_edit`, `checkpoint_close_items`,
  `checkpoint_settle`, `enum Deferred`, `with_backlog_port_and_edit`.

Run the impact tool on `close_cited_items_in` and `checkpoint_load_with_edit` first and write the callers in the phase report.

## Files it may write

The footprint of phase 2 in `plan.md`.

## Steps

1. Reproduce. Rewrite the test of F7 so its rows start at `backlog` and `todo` and the plan is set `done` through the store,
   with `plan.md` still saying `running`. Run it and keep the failure in the phase report. The `delivered` case stays covered
   by `a_concurrent_land_between_publish_and_settle_cannot_revert_the_import`.
2. Port: let the land ask the checkpoint which plans the store calls `done` while their file under the given root does not.
   Serve it from the view the land already reads; do not fold the stream once per plan.
3. Land: the plans turning `done` are those found today plus those from step 2, each only if the target tip does not already
   say `done`. Ask whenever the checkpoint will run, not only when the caller's paths name a `plan.md`. Apply pending widens
   before this, so both see the same file. Read `source` and `keepOpen` from the text the land commits.
4. Land: resolve and dry-run the rows plan by plan, and carry each row with its plan in `closing`. A failure in the land's own
   plan refuses, with the plan and the row in the detail. A failure in another plan puts that plan in a held list with the
   reason. "Own" means the land commits a file under `plans/<dir>/`. Clear both lists at the start of every attempt.
5. Checkpoint: pass the plan of each closing row into the dry run and `Deferred::Close`. For a held plan write neither its file
   nor its render record. Join the held reasons into `checkpoint_warning` for a paths land and a branch land.
6. Reverse load (F6): when a row's file says `done`, set `plan_closed` from phase 1's function over the plans under the request's
   root, and carry that plan into the dry-run `set` and `Deferred::SetStatus`.
7. Settle (F5): when a row's close fails, leave its blob out of the render record, so the next land reads the file again and
   imports `done` through step 6.

## Tests

Extend the files that own the behaviour. In `apps/fgos/tests/session_write_publish.rs`, over the real record:

- own plan, store-only `done`, rows at `backlog` and `todo`: closed, archived, reason names the plan (step 1);
- the same plan rendered by another plan's paths land, and by a branch land;
- a `blocked` row: refused in its own plan's land; held with a warning in another plan's land, and the plan still reads
  `running` on the target and in the index;
- a `keepOpen` row is untouched when the store alone says `done`;
- a close that fails in settle is recovered by the next land;
- a store that is behind does not refuse a row a `done` plan closed, and still refuses a hand-set `done` with no such plan.

In `packages/supervision/rust/tests/land.rs`, with the stand-in checkpoint: what the land hands the port (`closing` with its
plan, the held list) and that a held plan reaches the warning.

## Verify

```bash
cargo test -p fgos-supervision --test land --test portfolio
cargo test -p fgos --test session_write_publish --test supervision_verbs
node scripts/test-affected.mjs run --base <branch point>
```

Pass: all green, or red only where the branch point is red too; and the step 1 failure is in the report.

## Rollback

Revert the phase's commit. Phase 1 stays valid alone.
