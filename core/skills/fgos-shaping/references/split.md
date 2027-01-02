# Splitting a discussion that is too large

For a shaper.

## Before anything moves

- **The owner decides.** The owner asks for the split, or you propose a cut and the owner says yes to it. A cut names
  what goes where (§3 rows, decisions, log entries, tasks), what stays and what is shared. No yes, no split; a changed
  cut asks again.
- **Never split a discussion that is `settled` or that a running plan names.** Look: `rg -l "<ds-id>" plans/*/plan.md`,
  then `fgos backlog show plan:<dir>` for each hit.
- **Choose the level.** Parts that will be settled together stay one discussion: move each into its own file of the same
  directory, and `DISCUSSION.md` keeps the state, the shared decisions and the list of files. That needs no row, no id
  and no order below; "What stays behind" still applies, and you save every file in one `session save`. A part that
  needs settling or planning on its own becomes a new discussion: follow the order.
- **Open owner questions** on a point that would move are answered and written back first. An answer cannot be written
  into a new discussion after the split has landed. If the owner will not answer now, keep the point where it is, or,
  with the owner's yes, `fgos questions cancel <q-id> --reason "moved to <ds-id>"` and copy the whole question into the
  new discussion's §1 for its shaper to ask.

## The order

Write a table into §1 of the old discussion (part, row, id, directory) and fill it as you go: it is how you, or your
successor, continue after a stop. Never open a row or mint an id for a part the table already has one for.

1. **Mark the commit before.** Save the discussion as it is (`fgos session save ... --message "before the split"`; with
   nothing new to save, skip the save), then read `git log -1 --format=%h` and write it in §1. That commit holds every
   word that will move.
2. **One row per new discussion.** The *source row* of a part is the row in the old discussion's `source:` the part
   came from; when you cannot tell which, ask the owner. A part that already has a row of its own keeps it, except the
   row you were opened on: that one stays with the old discussion, and no new discussion names it in `source:`. Else
   `fgos backlog add --input -` (`title`, `why`, `doneWhen`, `notes`, `area`), then
   `fgos backlog link <new row> --discovered-from <source row>`. **Set no `ceiling` yet.** A `near-duplicate` refusal
   names the row that exists: check it is your part before you reuse it.
   **A row you reuse may already run.** Read it first (`fgos backlog show <row>`). If it has a `ceiling`, the keeper may
   start it before the split is wired: keep that part out of the split until the owner has said what to do with the row.
   Never lower an owner's ceiling yourself.
3. **Make each new discussion** as [`new-discussion.md`](new-discussion.md) says (steps 1 to 3; its `source:` is the new
   row), move the content into it and leave the references below in the old one. The old discussion keeps at least one
   part. Regenerate §6 on both sides. Finish every new file now: after the land they are no longer yours to land.
4. **One save, one land.** Save every changed file in one `fgos session save <path> <path>...`, check the old and the
   new files against the commit of step 1 (nothing lost, nothing in two places), then
   `fgos land --branch "$(git branch --show-current)"` once. Main never holds a part twice or not at all.
5. **After the land, in this order**, for each new discussion. Read its facts before each pass
   (`fgos backlog show discussion:<ds-id>` and `fgos backlog show <new row>`) and skip what is done. If this was also
   the old discussion's first land, record that one too ([`new-discussion.md`](new-discussion.md), step 5).
   1. Only where no status is recorded: `fgos backlog set discussion:<ds-id> --status open`. Nothing records it later,
      and without it nobody treats the discussion as open. Never write it over another status: its shaper may have
      paused or settled it.
   2. `fgos backlog link <new row> --source discussion:<ds-id>`
   3. Dependencies between the parts, once every part has 1 and 2:
      `fgos backlog link <row> --depends-on <row it needs>`.
   4. **Last**, and only on a new row with no ceiling: the source row's ceiling (`fgos backlog show <source row>`),
      `fgos backlog set <new row> --ceiling <ceiling>`. A source row with no ceiling gives none: the new rows then stay
      still, and you tell the owner so. No ceiling is ever raised past the source row's without the owner's word.

No program runs this order for you. Then run `fgos backlog checkpoint` once and tell the owner the new ids, and which
rows wait.

## What stays behind

Content moves; it is not copied and not struck through. Each thing has one home.

- A moved decision keeps its D-id in the new place, and its row in the old §4 keeps the id with "moved to
  `<path>`" in place of the text. New ids in either place continue from the highest one used before the split.
- The moved §5 entries become one line per destination: "moved to `<path>`; before the split: commit `<hash>`".
- Moved §3 rows and §7 tasks leave one pointer line each.
- What several parts share stays in one place, normally the old discussion; the others point at it by path and anchor.

This is the one exception to the append-only rule of §4 and §5.

## When it stops halfway

- **Before the land of step 4** main has not changed. Read the §1 table and `git log`, and continue from the first
  missing step. To give up the split, first carry back anything written in the new files since step 1, then put the
  moved text back into the old file from `git show <hash>:<path>`, remove the new directories and save every changed
  path; tell the owner which rows you opened.
- **A land refused `land-branch-conflicted`**: solve the named files, save, land again (skill `fgos-shaping`, Saving).
  Any other refusal: [`doors-and-rows.md`](doors-and-rows.md). Nothing of step 5 runs before the land passed.
- **After the land, step 5 unfinished**: go on with step 5, reading the facts first. A new row without a ceiling stays
  still; one whose ceiling is set may already be running, and its shaper may have paused or settled its discussion.
