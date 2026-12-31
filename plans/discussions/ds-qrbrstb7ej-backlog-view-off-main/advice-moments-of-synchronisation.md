# Advice: where and when work facts reach main

2026-12-31. Adviser: a second Fable agent, one round, read-only, asked by the owner to start from the need for information and the moment it is used. Summary by the shaper.

## Adviser's position

The fault of the checkpoint is a second writer that edits authored files at a moment no reader needs.

1. A fact printed in a file is a claim about that version of the text. Only an end state (settled, ready, done) qualifies the text; holder, host, running and phase progress qualify the world.
2. One writer per file at a time.
3. Whether the reader can signal picks the moment: fgOS readers ask the store when they need it; a reader without fgOS cannot signal, so a timer is right for derived files only.

| Information | Moment and emitter |
|---|---|
| Every fact, row text | at the write, into the store |
| Text and its approved end state | at the author's own land, in one commit |
| Holder, host, running, phase progress | never in an authored file; in the index |
| Index and row files | keeper, on a timer and at release, only when the store changed |
| Final line of a done or withdrawn artifact | keeper, once |

## Shaper's check and disposition

| Point | Disposition |
|---|---|
| Transient facts never go into authored files | accepted; this drops the shaper's idea of printing the holder at the author's land |
| End state rides the author's land | accepted, order changed: land first, then record `settled` or `ready`. The store event starts the next head, so the text must be on main before it. The adviser had the store first |
| Ask for approval on the branch commit and land once after `Approve` | shaper's addition from the owner's question; the adviser had not seen it |
| Print through a keeper worktree and the ordinary branch land, no new git operation | accepted as the first thing to try; it holds the slot longer (p50 9.9 s against 5.9 s). Unknown: whether the keeper may land from its sandbox |
| Row text in the store, atomic close, position guard, no view branch | accepted, as in the candidate |

## Counted by the shaper, main, 7 days to 2026-12-31

Checkpoint writes into `plan.md` and `DISCUSSION.md`: 334. Of these, 172 carried no end state (the adviser counted 198 of 332 with another filter). Of the 162 with one, 14 were followed by an author commit on the same file within 24 hours: ready 7 of 22, done 2 of 67, settled 2 of 36, paused 2 of 27, withdrawn 1 of 10.
Discussions with author commits on main in those days: 229 had one, 48 had two or more.
