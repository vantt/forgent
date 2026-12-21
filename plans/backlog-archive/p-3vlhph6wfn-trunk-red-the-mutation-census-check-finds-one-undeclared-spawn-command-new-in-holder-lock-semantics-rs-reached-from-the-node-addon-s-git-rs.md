---
id: p-3vlhph6wfn
title: "Trunk red: the mutation census check finds one undeclared spawn, Command::new in holder-lock semantics.rs reached from the node addon's git.rs"
status: done
statusC: done
priority: P2
area: git
workType: task
created: 2026-12-20
createdBy: agent:claude-wzg5@fg-server
---

# Why

On origin/main at d2a39c29b2 the git-one-door scan --check answers 1 undeclared site (unresolved-binary): packages/execution/node-addon/src/git.rs:42 reaches Command::new at packages/holder-lock/rust/src/semantics.rs:127 with an unresolved program path. test/setup/git-mutation-census.test.mjs fails with it. It appeared after the landing named 'name the host executable for borrowed git children on Windows' (7ef3d3afac) made the helper path flow through with_helper. Regenerating the census does not clear it: the site has to be declared or the program made resolvable.

# Done when

git-one-door-scan --check answers 0 undeclared sites and test/setup/git-mutation-census.test.mjs passes on main.

# Notes

Found 2026-12-20 while landing other plans; not caused by them. Owner: the session that landed the Windows helper path.
