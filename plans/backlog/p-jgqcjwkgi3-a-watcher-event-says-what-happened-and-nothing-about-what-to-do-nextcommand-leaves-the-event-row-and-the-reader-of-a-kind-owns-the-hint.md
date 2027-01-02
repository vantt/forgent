---
id: p-jgqcjwkgi3
title: "A watcher event says what happened and nothing about what to do: nextCommand leaves the event row and the reader of a kind owns the hint"
status: proposed
area: supervision
workType: task
created: 2026-12-25
createdBy: shaper:fgos-xajm@fg-server2
---

# Why

Owner, 2026-12-25, in ds-v3czqvjstq: only the keeper holds which command runs for a watcher event; the watcher records only the kind and the details of that kind. Today each of the 18 detection definitions under core/watcher/definitions and core/attention/definitions carries a nextCommand, and several rules in packages/supervision/rust/src/watcher.rs build one. No code was found that runs it: it is a reading hint, printed by the supervisor queue and put in the notify mail. Its name reads like a command that will run, and it puts the reader's knowledge in the detector.

# Done when

A detection definition and an event raised by the watcher carry the kind, the subject, the instant and the details, and no command. What to do or where to look for a kind is stated once, on the side that reads the event (the keeper's rules or the supervisor's guidance). The supervisor queue and the notify mail still tell their reader where to look. Events already recorded with the field stay readable.

# Notes

Found while shaping ds-v3czqvjstq (p-6l2wynngvu), outside its scope. Readers seen: packages/observe/rust/src/definition/mod.rs, packages/supervision/rust/src/queue.rs, supervisor.rs, watcher.rs, keep.rs, and notice() in apps/fgos/src/wiring/supervision.rs. Not checked: readers outside this repository.
