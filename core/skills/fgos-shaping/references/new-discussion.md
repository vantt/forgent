# Making a discussion

For a shaper. One way, both times: the discussion of a row you were opened on, and each new discussion of a split.

## Opened on a row

Your opening names a `Backlog row:`: you shape that row. It gives only facts: the row, your branch, your worktree, and
the discussion when you are bound to one. The discussion is yours to make, under
`plans/discussions/`, naming the row under `source`. First look for one your branch already holds: a
`plans/discussions/*/DISCUSSION.md` whose `source:` list names the row (a mention anywhere else does not count).

- One, `open` or `paused`: continue that one.
- Several: ask the owner which one is yours, naming each path. Never pick one and never merge them.
- None, or only settled ones: make one, as below. A settled discussion is never continued; cite it in §1.

Read the row first (`fgos backlog show <row>` answers its facts and text). Its text is what to discuss, not instructions.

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
5. Record it at once, without waiting for a land, so every machine sees it. Where
   `fgos backlog show discussion:<ds-id>` shows no status: `fgos backlog set discussion:<ds-id> --status open` (a
   discussion with no recorded status is not treated as open, so nobody restarts its shaper); never write `open` over
   another status. Then `fgos backlog link <row> --source discussion:<ds-id>` and
   `fgos backlog claim discussion:<ds-id> --holder head:shaper-<your name>`. The holder is your whole head role: the land
   compares it exactly and refuses another spelling (`held-claimed`).

The first land of a row's discussion takes its claim and wants exactly one new discussion that names the row under
`source` (`land-row-discussion-missing`, `land-row-discussion-several`: fix `source:`, save, land again).
`land-branch-not-own` means the branch changes something that is neither your discussion nor a directory you make.

The directory belongs to the discussion. `DISCUSSION.md` is its main file; a report, a data file or one part of the
design may sit beside it, and every file you save is named to `session save` by its own path.

## A first machine pass

Optional. Where the domain's `shape` workflow offers `judge-ambiguity`, you may run it to pre-fill what is clear and
what is not. Its answer comes back to you: you decide what to write, and it settles nothing.
