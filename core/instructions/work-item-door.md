---
id: work-item-door
kind: procedure
owner: core
scope: repo
mode: append
specificity: 10
title: Work-item door
description: Read items with fgos backlog show|query, write them with set|link, never hand-edit rendered fields
lifecycle: live
valid_from: 2026-12-10
---

# Work-item door

Items (backlog rows and the facts on them) live in the event record; the markdown files are rendered from it.

- Read facts with `fgos backlog show <id>` and `fgos backlog query <ready|order|what-if|stale-blocked|top-unblock|goal|goals> [id]`.
- A head that does the work corrects the row's text itself: `fgos session write` on the row's file in `plans/backlog/` (a row already
  rendered; a fact still goes through the verbs below).
- Write facts with `fgos backlog set <id> --status ...` and `fgos backlog link <id> --depends-on ...`; create with `fgos backlog add --input <file|->`. Only `set`, `link`, `import` and `claim` take `--base` (the version last read) and `--key` (a replay key). `link` accepts several relation flags in one call.
- `fgos backlog set <row> --intent discuss|investigate|plan` records what the owner wants done with a row: only a person, or the secretary passing on the owner's own word. An agent never writes an intent the owner did not say.
- Take a plan or discussion claim with `fgos backlog claim <plan:dir|discussion:id> --holder <role>`; `--advance --claim-base <ref>` hands it to a successor on this machine and `--release --reason ...` gives it up. The claim is a ref on origin, so a holder on another machine refuses with `held-other-machine:<host>`.
- Never hand-edit rendered fields (stage, version, derived order); the door derives them and refuses a hand-written stage.
- Without fgOS, edit the markdown, then use `fgos backlog import <path>`: it records valid field edits with the caller's writer and answers each field's verdict (`import`, `refused:<code>` or `both-sides`). Automatic reverse load at land is not available yet.
- A backlog row closes `done` only through a plan whose status is `done` and that cites the row under `source`; the door has no other way to done, and `wontfix` is not a stand-in for "delivered". So work that has a row starts as a plan: open the row, then run `fgos supervisor fast-lane <row>` for small work, and keep the work, its evidence and the close in that one plan. Work done urgently before a plan exists still gets its row and a thin plan in the same change, never later.

Verbs, arguments, answers and refusal codes: `packages/work-item/contracts/backlog-door.v1.json`.
