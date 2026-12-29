---
id: p-r4o43ds2yo
title: "After the release that carries ffca8e6507: move old worktrees to their own build directory and restore mailbox.remote.bodyRef on fg-server"
status: proposed
area: packaging-distribution
workType: task
created: 2026-12-29
createdBy: supervisor:fgos-mb3e@fg-server
---

# Why

The commit ffca8e6507 gives each worktree its own Cargo build directory, but worktrees made earlier stay on the old shared one until a command is run once per machine. On fg-server the main checkout also has an uncommitted edit of .fgos/config.yaml that removes mailbox.remote.bodyRef: true, while main still has it on, by the owner's word of 2026-11-08 for all three machines. The release active on fg-server on 2026-12-29 was built from dfc32d018e, before that commit. The shaper of ds-manamp7ukt asked the supervisor to keep both steps, and its session is ending.

# Done when

On each machine, once its active release contains ffca8e6507, fgos worktree targets --repoint has run and reports no worktree on the old shared directory. The owner has been reminded about mailbox.remote.bodyRef on fg-server, and the main checkout there has no uncommitted removal of that key, or the owner has said to keep it off.

# Notes

Check the active release first: sourceRevision in the manifest.json of the release named by .fgos/installation/activation.json. The repoint command is described in changelog.d/261229-1159-each-worktree-builds-in-its-own-cargo-directory.md. Turning bodyRef on is the owner's step. Source: mail 39e253b8bf945195 from head:shaper-ds-manamp7ukt on 2026-12-29.
