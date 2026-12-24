---
id: p-mqteweldkv
title: "Backlog checkpoint: skip and name one invalid item instead of refusing the whole batch, and let a session append detail to a row after it is created (work-item door)"
status: wontfix
statusC: dropped
area: work-item
workType: task
created: 2026-12-24
createdBy: agent:claude-noyb@fg-server
---

# Why

Two defects of the work-item door found on 2026-12-24. (1) `fgos backlog checkpoint` refuses the whole batch with checkpoint-row-invalid / unknown-source when a landed discussion cites a row whose file was never landed. It happened twice in one hour with different rows: ds-dewrrfsb7k cites p-feeimsknln (created on fg-server2), ds-zbaxjxckhe cites p-p2fgejsyoe (created on fg-server). Both rows exist in the event store (backlog show answers) but have no plans/backlog file on origin/main, because the discussion landed before the row was rendered; every other row waiting to render is blocked (three rows p-dwkqrwng6e, p-juwcwjf7gz, p-anc7nt2uxd were blocked). Friction record rnd:49d1f8fa6db688e641f0da1e6ae80794. (2) After `backlog add` nothing writes a row's prose (why, doneWhen, notes): `backlog set` changes facts only, and the only route is editing the rendered file then `backlog import`, which exists only after checkpoint, which only the secretary and supervisor run. A session that keeps researching cannot add detail to the row it opened.

# Done when

1) checkpoint renders every pending row first and then validates sources; a discussion that still cites an unknown row is reported by name (item, cited row, discussion) as a warning or a skipped item and never stops the other rows from rendering and landing. 2) One owning proof in packages/work-item for the skipped-item behaviour. 3) Decide, after reading packages/work-item/contracts/backlog-door.v1.json, between a section-append option on `backlog set` (append only to notes or a named section, stdin, same 8 KiB cap, one event, no replacement of title, doneWhen or status) and letting `backlog import` take stdin before the file is rendered; take one, remove no door, add no second write path (L10). 4) Contract file, backlog-door spec and a changelog.d entry updated.

# Notes

Owner choice of 2026-12-24 (option A): fix the root rather than ask each author to land their own row. Unverified: whether the unknown-source check should read the event store instead of the rendered files; whether two machines can both hold a pending file for one row. The row file of an author on another machine is theirs; do not rebuild it by hand.
