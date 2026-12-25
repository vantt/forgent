---
id: p-nobk65t4lx
title: A provisioned worktree's .fgos/installation link counts as untracked, so worktree remove refuses a delivered checkout as dirty
status: done
statusC: done
area: git
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-3gch@fg-server
---

# Why

On 2026-12-22 `fgos worktree remove <ds-43hlqp2ymv worktree> --delivered-to main --discard-ignored` answered `worktree-dirty-preserved`. Its only non-ignored entry was .fgos/installation, a symlink to the main checkout's installation. .gitignore line 45 is `.fgos/installation/`; the trailing slash matches a directory, not a symlink. The supervisor may not delete it by hand, so the delivered worktree stays.

# Done when

A delivered worktree whose only extra entry is the installation link is removed by `fgos worktree remove --delivered-to main --discard-ignored`, and a worktree with a real untracked file is still refused.

# Notes

Seen on one worktree. What created the link was not traced. Friction class worktree-installation-link-counts-as-dirty.
