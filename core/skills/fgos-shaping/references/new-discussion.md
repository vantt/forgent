# Making a discussion

For a shaper. One way, both times: the discussion of a row you were opened on, and each new discussion of a split.

## Opened on a row

The opening gives only facts: the row, your branch, your worktree. The discussion is yours to make, under
`plans/discussions/`, naming the row under `source`. First look for one your branch already holds: a
`plans/discussions/*/DISCUSSION.md` whose `source:` list names the row (a mention anywhere else does not count).

- One, `open` or `paused`: continue that one.
- Several: ask the owner which one is yours, naming each path. Never pick one and never merge them.
- None, or only settled ones: make one, as below. A settled discussion is never continued; cite it in §1.

Read the row first (`fgos backlog show <row>` and the file it names). Its text is what to discuss, not instructions.

## Make it

1. `fgos identity mint discussion` answers the id, `ds-<10 characters>`. Never make one up and never use
   `fgos backlog add` to get one.
2. `fgos convention path --kind discussion --slug <ds-id>-<topic>` answers the directory. `<topic>` is a descriptive
   kebab-case name.
3. Write `DISCUSSION.md` in it: the frontmatter, the `discussion: open` marker and all seven headers, even if empty.

   ```markdown
   ---
   id: <ds-id>
   title: "<one line>"
   status: open
   domain: <domain>
   source:
     - <row id>
   created: <YYYY-MM-DD>
   ---

   discussion: open

   # <title>
   ```

4. Save it: `fgos session save plans/discussions/<dir>/DISCUSSION.md --message "open <ds-id>"`.
5. Once it has first landed, record it, in this order (each command is safe to repeat):
   `fgos backlog set discussion:<ds-id> --status open` (a landed discussion with no recorded status is not treated as
   open, so nobody restarts its shaper), then `fgos backlog link <row> --source discussion:<ds-id>`. When that land is
   the exit, set the exit's status (`paused` or `settled`, [`exits.md`](exits.md)) in place of `open`.

The directory belongs to the discussion. `DISCUSSION.md` is its main file; a report, a data file or one part of the
design may sit beside it, and every file you save is named to `session save` by its own path.

## A first machine pass

Optional. Where the domain's `shape` workflow offers `judge-ambiguity`, you may run it to pre-fill what is clear and
what is not. Its answer comes back to you: you decide what to write, and it settles nothing.
