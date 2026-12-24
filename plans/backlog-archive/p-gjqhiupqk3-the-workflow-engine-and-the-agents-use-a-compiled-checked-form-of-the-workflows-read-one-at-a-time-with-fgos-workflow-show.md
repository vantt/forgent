---
id: p-gjqhiupqk3
title: The workflow engine and the agents use a compiled, checked form of the workflows, read one at a time with fgos workflow show
status: done
statusC: done
area: workflow
workType: task
created: 2026-12-23
createdBy: planner:fgos-m5pr@fg-server2
---

# Why

The workflow engine parses the YAML files of the main checkout each time a case starts, so a file edited on main takes effect at once, and one file it refuses stops every workflow of the project from loading (packages/workflow/rust/src/definition/catalog.rs). After plan 261223-1413 a file can also say proof: none and drop a check with only the reviewer to notice. The backlog door already reads domains/<domain>/compiled.json so that one YAML typo cannot take down a verb; the engine does not use the workflows in that file.

# Done when

Workflows and the configuration they need are compiled into a data file by an fgos command (no Rust build, no fgOS release) after a full check; the engine reads only that form, and an edit of a YAML file changes nothing until it is compiled again. A failed compile leaves the form in use as it was. An agent gets exactly one workflow, the one in force, with one command such as `fgos workflow show coding/review`, in a compact form, and is told when the source was edited but not compiled. Skills point to that command, never to compiled.json or a path.

# Notes

Chosen by the owner in chat, 2026-12-23, as a separate piece of work beside plan 261223-1413-rule-homes-and-workflow-entry-point, whose key `proof` it needs. The two requirements the owner chose: (1) one workflow through one command; the command does not exist yet; (2) skills name the command, not the file; one compiled file per workflow is allowed too. Reason for (1): the whole compiled.json is about 34 KB against 2.4 KB for an average YAML file, a cost in tokens for every agent that opens it. Comments of the YAML are lost in the compiled form, so a sentence that matters needs a field. Not decided: who may put a new compiled form in force. Proposed, not answered by the owner: anyone may compile to see errors and the difference; the supervisor puts ordinary changes in force; a change that loosens (drops a proof, adds a write right) needs the owner. To check: whether an agent in a sandbox can run the command, else the brief must carry the workflow; the session-run stages shape and plan read the file themselves today; how a project compiles at install and upgrade; whether it replaces the engine-first land order of that plan.
