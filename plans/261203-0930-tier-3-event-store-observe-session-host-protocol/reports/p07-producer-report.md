# Phase 07 producer report

The patch at the absolute path could not be read (read and `git apply` were both denied by the sandbox), so I implemented step 1 myself in `src/session-host/head-plan.mjs` (`discussionOfHead`).

- With a branch, the head name now resolves through the same rule as the no-branch case (exact directory or topic wins, else a prefix). It must resolve to exactly one discussion, and that discussion must be the branch's. Two matches give `task-ambiguous`; none, or another discussion, gives `land-branch-not-own`.
- The test committed at 831cd42 (unique-prefix shaper lands its own branch; another shaper's branch refused; ambiguous prefix refused) passes.

Verify: `node --test test/session-host/head-plan.test.mjs` gives 6 pass and 7 fail. All 7 failures are `git-addon-not-shipped` (native git addon missing in this sandbox) in tests that read a git trunk or branch tip. They fail before reaching the changed logic, so criterion 8 is proven only by the 3 injected-port tests: land-branch-not-own, unique-prefix, and discussion resolution.
