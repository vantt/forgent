---
id: work-item-door
kind: procedure
owner: core
scope: repo
mode: append
specificity: 10
title: Work-item door
description: Read items with fgos backlog show|query, write them with set|link, never hand-edit a printed file
lifecycle: live
valid_from: 2026-12-10
---

# Work-item door

Items (backlog rows, their text and the facts on them) live in the event record; a write is visible on every machine at once. Main's row files and `plans/backlog.md` are a dated copy that the scheduler prints on a timer: nobody runs or waits for a print, and a printed file is never edited by hand.

- Read facts and text with `fgos backlog show <id>` (`--section why|done-when|notes` for one) and `fgos backlog query <ready|order|what-if|stale-blocked|top-unblock|goal|goals> [id]`.
- A head that does the work corrects the row's text itself, one command each, the text on stdin: `fgos backlog set <id> --replace <section>` (stdin `{"old":"...","new":"..."}`), `--append-note`, `--rewrite <section>`.
- Write facts with `fgos backlog set <id> --status ...` and `fgos backlog link <id> --depends-on ...`; create with `fgos backlog add --input <file|->`. Only `set`, `link`, `import` and `claim` take `--base` (the version last read) and `--key` (a replay key). `link` accepts several relation flags in one call.
- `fgos backlog set <row> --intent discuss|investigate|plan` records what the owner wants done with a row: only a person, or the secretary passing on the owner's own word. An agent never writes an intent the owner did not say.
- Take a plan or discussion claim with `fgos backlog claim <plan:dir|discussion:id> --holder <role>`; `--advance --claim-base <ref>` hands it to a successor on this machine and `--release --reason ...` gives it up. The claim is a ref on origin, so a holder on another machine refuses with `held-other-machine:<host>`.
- Never write a derived field (stage, version, order); the door derives them and refuses a hand-written stage.
- Give the write that closes work a `--key`; one that timed out is tried once more with the same `--key`, then the work goes on.
- The printed files are the page for people and for tools without fgOS. An edit such a tool made is taken into the record only with `fgos backlog import <path>`: it records valid field edits with the caller's writer and answers each field's verdict (`import`, `refused:<code>` or `both-sides`).
- A backlog row closes `done` only through a plan whose status is `done` and that cites the row under `source`; the door has no other way to done. `fgos backlog set plan:<dir> --status done` closes the plan and those rows in one write; if one row cannot close, nothing is written and the refusal (`plan-rows-not-closable`) names each such row and the command that settles it. `wontfix` is not a stand-in for "delivered". So work that has a row starts as a plan: open the row, then run `fgos supervisor fast-lane <row>` for small work, and keep the work, its evidence and the close in that one plan. Work done urgently before a plan exists still gets its row and a thin plan in the same change, never later.

Verbs, arguments, answers and refusal codes: `packages/work-item/contracts/backlog-door.v1.json`.
