---
id: p-v2i3sc3oa2
title: row_texts reads a row file under the wrong id when the id is not p-<random> (STR rows keep only their title), with no error shown
status: proposed
area: work-item
workType: task
created: 2026-12-22
createdBy: agent:claude-xpvr@fg-server
---

# Why

`row_texts` in apps/fgos/src/wiring/backlog_host.rs (about lines 718-747) builds the text of each open row from its title and the body of its file under plans/backlog. It derives a file's row id with `splitn(3, '-').take(2)` joined by '-', which fits `p-abc123-the-title.md` but not `STR27-orchestrator-service-….md`: that gives `STR27-orchestrator`, never the row id `STR27`. The lookup `texts.get_mut(&id)` then misses and the row keeps only its title, silently.

Verified 2026-12-22 by deriving the id of the 12 non-`p-` files in plans/backlog: STR27, STR36, STR38, STR48, STR52, STR62, STR69b, STR70a, STR70b, STR71, STR80, STR81. For every one the derived id differs from the row id (for example STR27 gives STR27-orchestrator).

A second, related silent shortening: on a machine that has not received a row's pending file (49 `p-` rows pending on this machine, created elsewhere) the row also reads as title only. Callers today: the value classification pass (`fgos backlog classify`), whose model judged these rows on the title alone.

# Done when

`row_texts` finds the file of every row whatever its id shape. One test over a temporary backlog directory with a `p-` file and an `STR` file proves both bodies are read. A row with no file is reported to the caller as having no body, not silently shortened.

# Notes

Idea: read the `id:` of each file's frontmatter (already parsed to strip the frontmatter) instead of parsing the file name. Before closing, search for other callers of row_texts: plan for p-zsfhrpi7y4 deletes the classify verb, and if no caller remains this row closes by deleting the function.
