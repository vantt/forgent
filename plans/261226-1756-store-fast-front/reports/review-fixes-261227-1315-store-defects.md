# Store review defects: fixes on `store-fast-front/fix`

Commits `fa3a18b006` (fixes) and `f52532f9ca` (`fgos events rebuild`), from `origin/main` `329b0d8490`. Not merged, not pushed.

Each defect had a failing test before the fix.

| # | Verdict | Fix | Proof (test) |
|---|---|---|---|
| 1 | Real | Former ids are own writers: sealed (unbroken run only), published, counted. A push refusal for a former id is a warning. `due_for_durable` stops at a gap. | `what_was_written_under_a_closed_id_and_never_pushed_still_reaches_git` |
| 2 | Real | New `fgos events rebuild`. Rebuild also takes the local event ref, treats only a gone or damaged database as broken (new code `store-schema-unknown`), installs the new database before the record, refuses a program that is not the activated host, keeps the old files. | `a_rebuild_takes_in_what_was_sealed_and_never_pushed`, `a_database_of_a_newer_schema_is_not_taken_for_a_damaged_one`, verb mapping test |
| 3 | Real | Conversion refuses a `seen` position that is nowhere and names skipped refs; a ref is read whole or not at all; activation prints what a successful conversion skipped. | `an_event_written_after_one_that_is_nowhere_...`, `a_mirror_refused_midway_...`, `what_a_conversion_left_out_is_read_from_its_answer` (written with its fix) |
| 5 | Real | `events sync` warns and `events status` has `held`; recovery stays `revert-conversion --release-hold`. | `a_sync_of_a_clone_the_way_back_holds_says_that_nothing_comes_in` |
| 6 | Partly: the cause named is wrong | A submodule or `--separate-git-dir` checkout whose Git directory is a file is refused by the Git component before `host.rs` is reached, so no store can exist there. The failing part was activation's `form()` returning that refusal as an error after the release was published. It now answers "no store". `host.rs` also claims a bare repository that activated a release. | `a_checkout_whose_git_directory_is_a_file_has_no_store_to_convert`, `a_bare_repository_that_activated_a_release_is_claimed` |
| 7 | Real | The record follows the database at the next writing open; the way back uses the database's id. | `a_record_left_naming_a_closed_id_follows_the_database_at_the_next_open` |

## Not changed

- Part of defect 1: while a rewritten line waits for an older machine, that ledger's new events stay local. They follow the
  rewritten events in one writer's unbroken line, so sending them needs another design. It is the phase 18 hold.
- A machine ref that carries events under this clone's own former id still reads as `store-machine-ref-shared`. This
  predates the change (events pushed before an id change did the same).

## Verification

- `cargo test --workspace --no-fail-fast` on the committed tree: 2 targets failed.
  - `fgos --test message_bus`: one two-second timing test; 5/5 pass when the target runs alone.
  - `fgos-run-supervisor --test all`: 4 failures; the crate is untouched. Running the package alone, those four pass and
    another one fails (`a_supervisor_killed_after_the_brief_...`, a spawn `NotFound`), also 3/3 when filtered alone. Not
    compared with `origin/main`.
- `cargo clippy --all-targets -- -D warnings` on the eight affected crates, `cargo fmt --check`: clean.
- `coding authority check --diff` on a scratch copy: ok, 0 new violations.
- Not run: `fgos coding test run`/`verify`, the node tests, `previous_release` (ignored tests).

## For the merge with p19

`git merge-tree` against `store-fast-front/p19` at `cec7febf1d` conflicts in `cli_projector.rs`, `main.rs`,
`wiring/events.rs`, `command-manifest.json`, `command-routes.json`, `core/src/store.rs`, `open/src/transfer.rs`. In
`transfer.rs`: only a refusal of a current-id writer may fail the sync; former-id writers stay in `own`. The catalog count in
`host-runtime/rust/src/catalog.rs` must count both new verbs.

## Before land

- The new `seen` check can refuse the conversion of a real clone that holds such an event. Not run against real data.
