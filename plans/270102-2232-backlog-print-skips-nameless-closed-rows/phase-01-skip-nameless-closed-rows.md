# Phase 1: Skip nameless closed rows and delete the four files

Capability: `code:implement`.

## Inputs

- `plan.md` in this directory: Cause, Acceptance criteria, Approach, Non-goals.
- `apps/fgos/src/wiring/backlog_print.rs`: `new_path`, `render`, and the module comment at the top.
- `packages/work-item/rust/src/render/index.rs`: `render_index` refuses an item without a path. Read only.
- `apps/fgos/tests/backlog_print.rs`: the list of tests in `main()`, `plain_clone`, and the helpers `Scene::record`,
  `close`, `full_print`, `origin_file`, `linked`, `catch_up`.
- `docs/platform/work-state/spec.md`, section 1a, paragraph "Print and import".
- `.agents/skills/_shared/doc-writer-door.md` and `changelog.d/README.md`.

## Files this phase may write

- `apps/fgos/src/wiring/backlog_print.rs`
- `apps/fgos/tests/backlog_print.rs`
- `docs/platform/work-state/spec.md`
- `changelog.d/270102-2232-backlog-print-skips-nameless-closed-rows.md` (new)
- delete `plans/backlog-archive/wf-coding-cutover.md`, `plans/backlog-archive/wf-nested-frame-refund.md`,
  `plans/backlog-archive/wf-physical-rename.md`, `plans/backlog-archive/wf-reopen-watch-measurements.md`

## Steps

1. Add the test `nameless_closed_row` to `apps/fgos/tests/backlog_print.rs` and to the list in `main()`. No existing test
   covers a row the convention door cannot name. Use ids of the shape `wf-some-words`. Cover:
   - a row recorded and closed before any print: no file named after it in `plans/backlog/` or `plans/backlog-archive/`
     on origin, and no row for it in the index;
   - an open row with such an id: it has its file and its index row;
   - that open row closed and printed again (its file moves to the archive), the file then deleted by a commit on the
     trunk (`by_hand` only writes, so the test does its own `git rm`, commit and push after `catch_up`), and one more print: no file and no index row.
2. Run it and see it fail for the expected reason (the file `<id>.md` is there). If it is green or fails for another
   reason, stop: the cause in `plan.md` is wrong.
3. Make `new_path` answer no path when the convention door names the row under neither its title nor the word `row` and
   the row is closed. An open row keeps the name `<id>.md`.
4. In `render`, skip a row with no path, and give `render_index` a view that holds only the rows with a file. Every other
   row has an entry in `linked` by then. Do not change `render_index`.
5. Correct the comments that say every recorded row gets a file (module comment, `render`, `new_path`).
6. State the exception in the "Print and import" paragraph of the spec, inside the existing section: a closed row that no
   file holds and that the convention door cannot name (a hand-written id or one of an older scheme) gets no file and no
   index row. Write the changelog fragment
   (`- Fixed:`). Run `fgos doc check`.
7. Check that each of the four `wf-*.md` files still holds only its frontmatter and the line "the record holds no text of
   this row". Then delete those four named files and nothing else. If one holds more, stop and report it.

## Verify

Run these in the phase worktree; they do not depend on each other. All must be green.

- `cargo test -p fgos --test backlog_print` (the `size_proof` test runs only when named and is not needed)
- `fgos convention check --all` names no `plans/backlog-archive/wf-` path; paths it names elsewhere are not this phase's
- `cargo fmt --all --check`
- `fgos coding test run --base backlog-print-skips-nameless-closed-rows/plan`

`test/scripts/convention-conformance.test.mjs` needs the git addon, which a cage may lack (`git-addon-unavailable`); only
that red is allowed here. The lead confirms from the report of the host's pre-land verify that this test ran and is green;
if the verify did not select it, the land waits until a run on the host shows it green.

Pass condition: all green, and `git diff --stat` against the plan branch shows only the files listed above.

## After the land (lead)

1. Raise the release request of `plan.md`, Host steps. It reaches only the lead's own machine.
2. Open the follow-up row of criterion 6 with `fgos backlog add`, then set its owner and due instant with
   `fgos backlog set`. When the release instant is not known, use 24 hours after the land; the supervisor moves it to 24
   hours after the later activation of the two machines. The row says which machine prints, how to check, and that a lead
   on a branch deletes the files if they are back.
3. Mail this machine's supervisor: the fix is on main (name the commit); fg-server prints the backlog and needs the
   release too; please relay a release request there. If it cannot be relayed, the owner runs, on fg-server in
   `/home/vantt/projects/forgent` or wherever the project is there,
   `fgos supervisor raise --kind release-requested --ref release --reason "print fix"`.

## Rollback

Revert the phase commit on the plan branch. After the land, revert the land commit.
