# Row text through the backlog door

Capability: `code:implement`. Decisions D2, D5. Criteria 2, 16, 17, 18 and the copy of criterion 15 of [plan.md](plan.md).

## Inputs

- `packages/work-item/contracts/backlog-door.v1.json`; the `backlog` entries of `command-manifest.json` and `command-routes.json`; `main.rs` and `routing.rs` (how `backlog add --input -` reads stdin).
- `packages/run-supervisor/rust/src/head_request.rs` `window_stdin`: a head's window already carries stdin; only its test changes.
- `backlog_host.rs` `has_done_when`; `head_claim.rs` (the `Done when` check and `backlog_row_path`); `portfolio.rs` `tracked_rows`, `open_rows`, `closed_rows`, the add's pending file.
- `model/text.rs` of phase 2. The nearest earlier commit that added flags to `backlog set`: `6a28ba2968`; copy its file set.

## Files it may write

The footprint of phase 6 in `plan.md`.

## Steps

1. `backlog set <row>`: `--title`, `--area`, `--domain`; `--replace <why|done-when|notes>` with stdin JSON `{"old","new"}`; `--append-note` with stdin text; `--rewrite <section>` with stdin text. One text operation per call. Text never comes as an argument.
2. `--replace`: `old` must occur exactly once in the current section; else refuse `text-moved` or `text-ambiguous`, write nothing and show the current section. `--append-note` takes no base. Text over 10 KB in a row adds a warning; `set` never refuses for size, and `add` keeps its cap of 8 KiB a section.
   `show` names a change that was not applied and prints its text.
3. `backlog add` writes the text in its `created` event and makes no pending file; `backlog show <id> [--section <name>] [--history]` reads text from the record.
4. `backlog import --text [--check]`: the copy of Approach 7, with the never-matching base of phase 2, so it pushes out no fact written at the same time. Per row it answers `copied`, `already`, `unmatched` with the first differing line, or `broken`. `--check` writes nothing. A row whose record text exists is never replaced. Any `set` text command on a row with no
   text copies that row first, in the same append.
5. The claim of a row, the intent check and `backlog_row_path` read the record; the near-duplicate search, related rows and closed rows take their text from it too (the file only for a row not yet copied).
6. `import <path>` of one hand-edited row file takes its text as well as its fields, and answers a verdict per section.
7. Tests by the names in the criteria, with a two-machine store, and each text command once through a head's window with backticks, `$`, a table and a fenced block.

## Verify

```bash
cargo test -p fgos --test backlog_door
cargo test -p fgos --test backlog_add
cargo test -p fgos --test all backlog_door_schema
cargo test -p fgos-run-supervisor --features supervise --test all head_request
fgos coding test run --base <branch point>
```

Pass: all green, and `text_commands`, `sentence_moved`, `long_row`, `text_on_the_other_machine` ran.

## Rollback

Revert the phase's commits on the plan branch.
