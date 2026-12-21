---
id: p-kz4ijtwdda
title: Land checks for dirty-overlap early and names the files, instead of failing late
status: proposed
priority: P2
area: supervision
workType: task
mergedInto: p-6gir6iutxi
created: 2026-12-11
createdBy: agent:claude-b3fr@fg-server
---

# Why

A land whose paths overlap an uncommitted edit in the main checkout is refused only after the long gate has run (20-35 minutes when Rust is touched), and the refusal does not always name the files. Dirty tracked files in the main checkout refuse every land that writes the same path (core/instructions/writes-to-main.md). Seen in the 2026-12-11 landing round.

# Done when

`fgos land <branch>` compares the branch's footprint with the dirty paths of the main checkout before the gate starts, refuses at once with the overlapping file names, and one owning test proves the early refusal and the names.

# Notes

Different from p-afcct2wcum (leftover staged content after a land): this is the check before the gate. Extend the land door's existing precheck; do not add a second checker (L10). The refusal should be recorded like any land refusal (see p-flcz3o5pwo).
