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
- Write facts with `fgos backlog set <id> --status ...` and `fgos backlog link <id> --depends-on ...`; create with `fgos backlog add --input <file|->`. Only `set`, `link` and `import` take `--base` (the version last read) and `--key` (a replay key). `link` accepts several relation flags in one call.
- Never hand-edit rendered fields (stage, version, derived order); the door derives them and refuses a hand-written stage.
- Without fgOS, edit the markdown, then use `fgos backlog import <path>`: it records valid field edits with the caller's writer and answers each field's verdict (`import`, `refused:<code>` or `both-sides`). Automatic reverse load at land belongs to phase 9 and is not available on main yet.

Verbs, arguments, answers and refusal codes: `packages/work-item/contracts/backlog-door.v1.json`.
