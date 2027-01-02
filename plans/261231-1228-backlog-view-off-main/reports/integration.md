# Integration and the corpus proof (phase 11, steps 3 to 6)

2027-01-02, fg-server, branch `backlog-view-off-main/p11` (phases 1 to 10 and main merged). Steps 3 and 5 ran at
`fcb66380c6`; steps 4 and 6 were run again at `c9e49eea25`.

Summary: the corpus copy has 0 unmatched rows, but the slice is **not fully proven from this seat**. Open for the lead
and the host: criteria 12 and 13 and the close from a head's window skip themselves inside the fgOS gate and must be run
outside it; criteria 8 and 15 are not met by their letter; the rollback rehearsal ran no older release; the regenerated
`rules.json` is still not committable from this seat; `fgos coding test run` on the host answered exit 1 and its failing
test was not identified here.

## How the scratch proofs ran

Bash approval in this seat refused running binaries, `git init` and `mktemp`, so nothing was driven by hand in a
shell. Steps 3 and 5 ran as a temporary test in `apps/fgos/tests/backlog_print.rs` (as the measurement of phase 3
did), removed afterwards: `cargo test --release -p fgos --test backlog_print zz_`. It used that file's scratch scene:
own state root, own store, own bare origin and two clones under `/tmp` (on the NVMe disk, not `/dev/shm`). The host
modules are compiled from this tree's source into the test binary; it is not the `bin/fgos` of a release. Nothing
touched the project's store, main checkout or origin.

## Step 3: corpus proof

Corpus: the 2120 row files and `plans/backlog.md` of this worktree. Main has moved since the merge (`git diff main`:
8 files differ under the backlog paths), so this is the merged tree's copy, not main's tip.

Seeding: the scratch record learned each row from its file's frontmatter alone, so it held no text. That took 247 s and
is not part of the product. 2119 of 2120 were seeded. Rows that link to a later row went round again.
`p-xfmgdaml2u` was refused (`hand-written-stage: field "intent"`), because its file carries a field that the import of
a new row does not take.

| Fact | Result |
|---|---|
| Row files | 2120 (origin holds 2122 after the print: the scene's 2 fixture rows) |
| `import --text` | 1.54 s; copied 2118, already 2 (fixtures), **unmatched 0**, broken 2 |
| The 2 broken | `STR48` (broken on purpose: text removed, "the file holds no text"); `p-xfmgdaml2u` (seeding above, "the record holds no such row") |
| `import --text --check` after | 54 ms; already 2120, unmatched 0, broken 2 |
| Lowered headings | 56, in 44 rows |
| Rows compared with their file after the print | 2119 of 2119 (all but `STR48`), 0 differ in anything but `# ` to `## ` and blank lines |
| Store growth by the copy | `.git` 9,990,768 to 22,020,720 bytes (+12.0 MB, of which `.git/fgos/events` +12.0 MB); `.fgos` 2,567,042 to 6,279,431 bytes (+3.7 MB) |
| First print | 3.8 s in all, 75 landed paths; 2 files named and left alone |
| Second print | 3.0 s in all, 5 landed paths |

Broken before the copy: `STR48` was named by the first print ("the file holds no text"), its file on origin was
unchanged, and it was still unchanged after the second print.

Broken after the first print: the text of `plans/backlog/STR27-...md` was removed by hand and pushed. The second print
named it ("changed on main since the last print: `fgos backlog import ...`") and left it unchanged. The 4 other rows
that got a note in the same round were all printed.

The main checkout's `git status` was empty afterwards and no print worktree or branch was left.

### Merge-slot hold (criterion 14, release build, real disk)

| Run | Row files | First print `slotHeldMs` | Second print `slotHeldMs` |
|---|---|---|---|
| Reported run | 2120 | **1162** | **1004** |
| Earlier run, same harness, 85 rows unseeded | 2120 | 1749 | 1436 |

Both are under the 15 s limit. Limits of the number: the origin is a local bare repository (no network), nothing else
competed for the slot, and the 1-minute load read after the runs was 2.3 (phase 3 measured 16 s with a debug build at
load 21 to 31). The live p50 and the daily total stay criterion 14's live proof.

### Finding: blank lines change in 7 printed files

The files of `p-4nmomwje7j`, `p-hia45sd2zc`, `p-ktsfyt24vw`, `p-px3sk7w2uy`, `p-rdl2guk75f`, `p-vvplbvjdjh` and
`p-yoec2tz5nf` differ from their old file in blank lines (their other lines are the same). The copy counts them as
matched, because `compared_lines` (`packages/work-item/rust/src/model/text.rs:131`) drops blank lines beside a section
heading and at either end. No text is lost. Criterion 15 names `# ` to `## ` as the only accepted difference, so the
lead decides whether this one is accepted too.

## Step 4: wrong statuses and a close from a head's window

| Command | Result |
|---|---|
| `cargo test -p fgos --test supervision_verbs wrong_statuses_in_files` | 1 passed |
| `cargo test -p fgos-run-supervisor close_plan_runs_once_through_a_leads_request_window` | **skipped, not proven**: printed `skip: running under the fgOS gate`, then counted as 1 passed (`tests/all.rs`) |

## Step 5: rollback rehearsal

**Not proven at the level the plan asks.** No older release ran. Running the installed shim is refused here (`fgos
--version`: "This command requires approval"), so no older binary was run in the scratch clone and none was built from
`base`. So "confirm with the release of `base` the rows, texts and footprint it shows" is **not done**, and the old
checkpoint was played by hand: its one effect used here, an index without the print marker.

What this tree's code did, in the order of `Risks and rollback`:

| Step | Result |
|---|---|
| A note on a row, a live widen on `plan:x` | widen listed live: 1 |
| Print until nothing is left | printed 3 paths, then `nothing-to-print`, 0 files left alone |
| The widen written into `plan.md` by hand, pushed | done; the row file on origin held the note |
| Row edited by hand after going back, then the index loses its marker | done, in this order |
| Forward: first print | named the edited file ("its text differs from the record: `fgos backlog import ...`") and did not print over it |
| `import <path>` of that file | `why` imported; `done-when` and `notes` same |
| Print after the import | 0 left alone; the file held both the edit and the earlier note |
| Widen after | still listed live (1), now also in `plan.md` |

Older readers at the level of their data model: `a_stream_with_text_facts_reads_the_same_by_an_older_release_in_both_arrival_orders`
passed (in the criterion 11 run). `approved_commit_event_is_read_by_the_question_structs_of_base` (criterion 13 run)
**skipped** inside the fgOS gate, so it proves nothing here.

## Step 6: acceptance criteria

Each command was run on its own, with `-- --nocapture` added so that a test which returns early says so.

| # | Command | Count | Result |
|---|---|---|---|
| 1 | `cargo test -p fgos --test backlog_door close_plan` | 18 passed | green |
| 2 | `cargo test -p fgos --test backlog_door text_on_the_other_machine` | 2 passed | green |
| 3 | `cargo test -p fgos --test supervision_verbs wrong_statuses_in_files` | 1 passed | green |
| 4 | `cargo test -p fgos --test backlog_print stopped_at` | 1 passed (11 `stopped:` points) | green |
| 5 | `cargo test -p fgos --test backlog_print broken_row` | 1 passed | green |
| 6 | `cargo test -p fgos --test backlog_print older_record` | 1 passed | green |
| 7 | `cargo test -p fgos --test backlog_print plain_clone` | 1 passed | green |
| 8 | the search below | 10 lines | **not met by its letter: 3 registry lines are not spec history** |
| 9 | `cargo test -p fgos --test backlog_print authored_files` | 1 passed | green |
| 10 | `cargo test -p fgos-coding --test all record_holder` | 5 passed | green |
| 11 | `cargo test -p fgos-work-item text` | 10 passed | green |
| 12 | `cargo test -p fgos --test all new_discussion_on_record` | 1 counted, 1 skipped | **not proven: skipped by the sandbox** |
| 13 | `cargo test -p fgos --test all approved_commit` (corrected, see below) | 8 counted, 8 skipped | **not proven: skipped by the sandbox** |
| 14 | live proof | - | not due; scratch holds 1.16 s and 1.00 s above |
| 15 | `cargo test -p fgos --test backlog_print unmatched_text` and step 3 | 1 passed; 2120 rows, unmatched 0 | **not met by its letter: 7 files also differ in blank lines** (finding above) |
| 16 | `cargo test -p fgos --test backlog_door text_commands` | 2 passed | green |
| 17 | `cargo test -p fgos --test backlog_door sentence_moved` | 1 passed | green |
| 18 | `cargo test -p fgos --test backlog_door long_row` | 1 passed | green |
| 19 | live proof | - | not due |

**Skipped because of the sandbox.** Each test below returns early and cargo still reports `ok`. The message is
`skip: <name>: running under the fgOS gate` (for the run-supervisor test, `skip: running under the fgOS gate`).

- `close_plan_runs_once_through_a_leads_request_window` (step 4)
- `new_discussion_on_record` (criterion 12)
- criterion 13, all in `head_session::approval`: `approved_commit_old_question`, `approved_commit_asked_before_the_land`,
  `approved_commit_on_record_by_short_id_is_settled`, `approved_commit_on_record_by_short_id_before_the_land`,
  `approved_commit_is_settled_from_the_other_machine`, `approved_commit_event_is_read_by_the_question_structs_of_base`,
  `approved_commit_asks_nothing_of_text_the_branch_has_not_saved`, `approved_commit_refuses_a_changed_criterion`

No other command above printed a `skip:` line.

**Criterion 13, corrected command.** `plan.md` names `--test questions_verb approved_commit`. That filter matches no test
(`0 passed; 9 filtered out`), which is a red result. The tests are in `apps/fgos/tests/head_session.rs`, in the `all`
target, so the command above was run instead (correction by the lead).

### Criterion 8: every line the search finds

`rg -n 'backlog checkpoint|backlog_checkpoint|work-item-checkpoint' apps packages core domains .agents plugins docs/platform AGENTS.md`

| Line | What it is |
|---|---|
| `docs/platform/supervision/spec.md:410` | decision history |
| `docs/platform/work-state/spec.md:1449` | decision history |
| `docs/platform/land/spec.md:219`, `:266` | decision history |
| `docs/platform/session-host/spec.md:292` | decision history |
| `docs/platform/git/spec.md:1239`, `:1240` | decision history |
| `packages/holder-lock/contracts/lock-registry.v1.json:9`, `:160`, `:164` | not history: the retired rank and lock row, kept so a hold an older release left is still listed and can be fenced |

No code, permission or guidance calls the verb. The three registry lines are outside what criterion 8 allows by its
letter, so the criterion stays open until the lead accepts them or has the retired row removed.

## Not run here

`fgos coding test run`, the whole `cargo test -p fgos --test all` and the pre-land verify: the host runs them. The
host's `fgos coding test run` after the round before answered exit 1 with 8732 tests run; the output handed to this seat
shows no failing test name. Checked here after that: `node --test test/docs/*.test.mjs` 33 passed, `cargo check -p
fgos-land` clean.

## Leftovers of the slice before

- `.fgos/instructions/effective/rules.json`: `git update-index --no-skip-worktree` on that file was refused in both rounds
  ("This command requires approval"), so the branch does **not** carry it yet. In the round before, the disk copy differed
  from `HEAD` (sha256 `1cc68ee0...` against `434f15e2...`) and `npm run build:skills` answered "instruction projections
  already up to date" and left its sha256 the same.
- `docs/platform/land/spec.md`: the two sentences that named a held-slot client are corrected. `with_target_slot` is used
  only by `catch_up`, and `land_paths_held` no longer exists. The doc comment of `HeldSlot` in
  `packages/land/rust/src/land.rs` now says the same.
- Same stale wording in code, not in my write scope: the doc comment at `packages/git/rust/src/lib.rs:11` still says the
  slot is held across "a client's own work and a paths land".
