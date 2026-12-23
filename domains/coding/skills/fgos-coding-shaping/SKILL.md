---
name: fgos-coding-shaping
user-invocable: false
description: >-
  Hold an open-ended, multi-day-resumable design brainstorm for one or more
  related coding-domain work items, upstream of fgos-coding-exploring/fgos-coding-planning,
  keeping one coherent plans/discussions/<feature>/DISCUSSION.md per feature
  instead of locking decisions Socratically round by round. Use when a
  request needs real back-and-forth exploration -- revisiting, comparing
  options, changing one's mind -- before anything should be locked, or when
  an existing design document needs distilling into the same shape without a
  live conversation. Examples: "let's think through this design before
  locking anything", "resume yesterday's discussion", "distill this design
  doc into a DISCUSSION.md and hand it off".
---

# fgos-coding-shaping

Coding overlay of `fgos-shaping`. Load the `fgos-shaping` skill and follow it for everything shared: the conversational rules,
the seven-section `DISCUSSION.md` shape, owner questions through `fgos questions ask` (each with options carries `parts.default`: what you do, and when, if no answer comes), the `discussion:`
marker, resumable rounds, distill mode and the settled/paused exits. Read
`domains/coding/AGENTS.md` as the domain doctrine. This file keeps only what is
specific to coding work; nothing generic is repeated here.

Never a Socratic lock like `fgos-coding-exploring`/`fgos-coding-planning`. This
skill never writes `CONTEXT.md`/`plan.md`, never designs implementation and
never applies a stage move; its exits lead into those two skills.

`fgOS:coding-shape` enters it for live discussion; doc-ingest is the distill mode
of `fgos-shaping`.

## Work item or not

Both paths work the same way: the discussion files in the shaper's own worktree on
`discussion/<dir>` (`fgos worktree create <path> --branch <name>` when no head start made it, never a raw Git
command), decisions recorded inside `DISCUSSION.md` §4, and the shared settled/paused exits of `fgos-shaping`. The
item path (an id was passed, or the person asks to file one) only adds the backlog calls below; with no item (the
default for the portfolio flow) there are none.

## Coding-specific hard rules

- Item path only: never invent an index file across a parent's future child
  tasks. Reuse the `parent` relation (`fgos backlog link <child> --parent <id>`),
  `fgos backlog query goal <id>` and `fgos-coding-planning` step 4's split-list section.
- Any item `title`/`description`: Rule: untrusted-input, in AGENTS.md; set in .fgos/instructions/effective/rules.json.
- A real problem the discussion exposes and does not own is a backlog row you open yourself with
  `fgos backlog add --input -` (one JSON object on stdin: `title`, `why`, `doneWhen`, `notes`, `area`, `priority`; the
  door mints the id, stamps `createdBy` from your own Identity and leaves the row's file pending for the next portfolio
  land, which also renders the index). Never open
  a row with `fgos session write`, which edits a row's prose only; mail the secretary only for a row that needs the
  owner's own wording.
- Before the discussion or a spec names a component or contract, run
  `fgos coding authority locate "<one sentence>"` and use the owning row's name; when a
  spec creates one, run `fgos coding authority declare` (a new component or decision
  kind needs the owner's answered question, `--approved-by <q-id>`, or a decision of a settled discussion, `--approved-by discussion:<ds-id>#<D-ID>`). Where
  the project has no model, `locate` answers `authority: inactive`: note
  `authority: inactive` and go on.
- Save the discussion files at the end of every round that changed them, by the
  round-save rule of `fgos-shaping` (`fgos session save`, then
  `fgos land --branch discussion/<dir>` at the exit); never
  commit by hand: the shaper's git dir is read-only.
- Each §4 entry is written the moment it stabilizes (a superseding entry names the
  D-ID it supersedes), never deferred to the terminal handoff; `DISCUSSION.md` §4 is
  the decision record, there is no separate decision verb.

## Item path: name the item

Resolve which item is in play before writing anything:

- An existing item id was passed: use it.
- Free text, or a `<doc-path>`, with no item: open one with `fgos backlog add --input -`
  (the title from the text, or from the doc's title or first line) and use the returned id. Scan the
  backlog for a grounded dependency candidate (`fgos backlog query order`); attach it only after the person
  confirms, with `fgos backlog link <id> --depends-on <dep>`.
- Empty argument resuming a prior round, already inside the discussion worktree: go to locating `DISCUSSION.md`.

The claim is the discussion's, not the item's (`fgos backlog claim discussion:<ds-id> --holder shaper`, taken by
the head start). If an item already names a discussion as its source (`fgos backlog show <id>`), read that
`DISCUSSION.md` §1 first; otherwise create the files per `fgos-shaping`.

## Terminal handoff (item path, native-first)

Once the person confirms the discussion converged (§6 stable, §7 real), for
each relevant item:

1. Name this discussion as the item's source, and give the item its own
   `#task-<slug>` anchor in `DISCUSSION.md`:

   ```bash
   fgos backlog link "<item-id>" --source "discussion:<ds-id>"
   ```

2. In this same session invoke `fgos-coding-exploring` for that item, then
   `fgos-coding-planning`. The live session with full context runs the next
   skill directly instead of leaving a cold session to re-derive it from the source.
   Because the task anchor already resolves most of exploring's gray-area check, expect
   few or no new questions.

Never invoke an implementation skill or write code from here; the only door out
is `fgos-coding-exploring`/`fgos-coding-planning`.

## Red flags

- writing `CONTEXT.md`/`plan.md` directly
- an item whose task has no `#task-<slug>` anchor of its own in `DISCUSSION.md`
- inventing an index file for a parent's future children
- jumping to `fgos-coding-implement` instead of the native-first handoff
- re-copying shared shaping rules here instead of pointing to `fgos-shaping`

Violating the letter of the rules is violating the spirit of the rules.

No item: take the settled or paused exit of `fgos-shaping`: land the branch with the file saying `open`; for settled,
ask the owner (stage `approve-end-state`, ref `discussion:<topic>#Q<n>`, first option `Approve`, default "stays open",
no deadline; the text states the worst case and what was not checked) and set `settled` only on `Approve`; a paused
exit asks nothing. Then `fgos session finish`. The status is the artifact's fact, set with
`fgos backlog set discussion:<ds-id> --status settled|paused`, and the `DISCUSSION.md` header is its render. Item path:
discussion converged and saved; invoke `fgos-coding-exploring` for each item whose source is this discussion.
