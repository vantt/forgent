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
- Write facts with `fgos backlog set <id> --status ... ` and `fgos backlog link <id> --depends-on ...`; create with `fgos backlog add --input <file|->`. Pass `--base` to write on a known version, `--key` to make a retry safe.
- Never hand-edit rendered fields (stage, version, derived order); the door derives them and refuses a hand-written stage.
- Without fgOS, edit the markdown; the reverse load imports a valid edit at land with its writer, refuses an invalid one with the check's message, and raises one owner question when a field changed on both sides since the last render.

Verbs, arguments, answers and refusal codes: `packages/work-item/contracts/backlog-door.v1.json`.
