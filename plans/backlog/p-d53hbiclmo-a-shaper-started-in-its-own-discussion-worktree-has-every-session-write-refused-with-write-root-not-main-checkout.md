---
id: p-d53hbiclmo
title: A shaper started in its own discussion worktree has every session write refused with write-root-not-main-checkout
status: proposed
area: session-host
workType: bug
created: 2026-12-31
createdBy: supervisor:fgos-mxxa@fg-server
---

# Why

A shaper opened on a row runs in its linked discussion worktree. `fgos session write` passes that head's working directory to the catch-up, and `open_main` (apps/fgos/src/wiring/session_write_publish.rs) refuses any directory that is not the main checkout. Seen 2026-12-31 on fg-server: head:shaper-p-oor3otdl4c could not write the owner-agreed text of row p-ofj47ikhk4 and got `write-catch-up-refused: write-root-not-main-checkout`. It put the text in its discussion folder and mailed the secretary, who must ask the owner again before writing it. From the code: the refusal does not depend on the file, so it holds for every write of such a head. Only one refusal was observed.

# Done when

A test starts a head whose working directory is a linked discussion worktree and shows that its session write of a granted backlog row file reaches the main checkout and is published, with the grant, base and clean-path checks still judged against the main checkout.

# Notes

Found by the supervisor from help event cf0fd99f7f3f1a63. The checks after the catch-up (path_clean, path_oid, publish) call open_main with the same directory, so resolving the main checkout only for the catch-up is not enough. Check whether --dir already reaches the supervisor's side before changing anything; that was not tried.
