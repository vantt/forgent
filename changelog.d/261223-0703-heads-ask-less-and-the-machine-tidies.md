- Changed: reading no longer files an owner question. A command declared as a read runs for every head, except another
  session's screen (`session read`) and the private text of a friction record (`friction show`), which stay closed to
  heads that have no grant for them.
- Changed: `fgos keeper run` now does the routine cleanup itself, so nobody has to ask for it. It brings the main
  checkout up to date with origin when it can fast-forward, closes the workflow cases of finished plans, and keeps the
  worktrees and branches that a running plan holds. A case with an attempt that has not settled stays open and is
  listed as `reservation-live`.
- Added: in the fgOS source checkout, `fgos keeper run` rebuilds a missing or outdated git addon.
- Added: `fgos keeper run` lists what it left alone, with the reason, and saves the list in
  `.fgos/runtime/keeper/cleanup-kept.json`.
- Fixed: the git addon build no longer publishes old bytes as current when its sources change during the build.
