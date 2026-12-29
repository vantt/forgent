---
id: p-bipmnlr7uh
title: Two release gates at once share one Cargo directory, so a release can check or stage another run's code
status: proposed
area: run-supervisor
workType: task
created: 2026-12-29
createdBy: planner:fgos-6tlw@fg-server2
---

# Why

Release checks and stage build in .fgos/runtime/release/cargo-target. With release.gate.ceiling at 1 (the default) that is safe, because each run makes its checkout after it takes the seat, so its files are newer than any artifact. With a ceiling of 2 or more a second run can make a later checkout and build while the first still has steps to go; the first run's next step then takes the second run's crates as fresh, and its stage could package them.

# Done when

With release.gate.ceiling above 1, two release runs of different commits at the same time each compile, test and stage only their own checkout, shown by a test; or a ceiling above 1 is refused by name.

# Notes

Found by reading during the review of plan 261229-1159-each-worktree-builds-in-its-own-cargo-directory; not reproduced. No project is known to set the ceiling above 1. After that plan, the caller of recipe_command chooses the directory, so a directory per checkout is a small change.
