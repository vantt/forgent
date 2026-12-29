---
id: doc-writer-door
kind: procedure
owner: core
scope: repo
mode: append
specificity: 10
title: Documentation Write Door
description: Maintained documentation is written through the documentation write door — locate with an intent, read, save the ticket, write, check — and the commit refuses a new file or section no ticket names
lifecycle: live
valid_from: 2026-12-29
related:
  - "[[before-touching-code]]"
---

# Documentation Write Door

**Documentation write door.** Before writing, changing, moving or retiring maintained documentation, follow the
documentation write door: find the unit that already carries your claim with `fgos doc locate --intend`, read it, save a
ticket with `fgos doc ticket`, write, and run `fgos doc check` before you report done; a commit that adds a file or a
section with no ticket, or in another place than its ticket says, is refused. Grow the unit that carries the claim,
move a section by leaving a link in its old place, and request admission instead of creating a document. The steps are
the shared `doc-writer-door.md` fragment of the core skills.
