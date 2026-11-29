---
id: p-b4bf2p4iv7
title: "A confined shaper's fgos land --branch discussion/<dir> resolves the discussion in the main checkout, so a new discussion that exists only on its branch is refused discussion-not-found (land, session-host, priority P1; source: shaper confined-heads-locks via Miu, 2026-11-29)"
status: proposed
priority: P1
area: land
created: 2026-11-29
---

# Why

Shaper head confined-heads-locks ran `fgos land --branch discussion/ds-7zo4bszuq7-confined-heads-locks` from its head window. The first try (ticket c-16047-1795909397783) passed resolution only because an untracked seed directory existed in the main checkout, then failed `main-checkout-dirty-overlap`. After the seed was removed, the same call was refused before any ticket with `discussion-not-found: no discussion directory starts with "confined-heads-locks" under plans/discussions`. The name it searched dropped the `ds-7zo4bszuq7-` prefix. The branch tip holds the directory. So a shaper can land a discussion only when a copy sits in the main checkout, which the land then refuses as dirty overlap: no path works for a branch-only discussion. Two more shapers hit the same wall the same day (landing-load-dirty-main refused `discussion-not-found`, and `--footprint` refused `bad-args` as the host's to set).

# Done when

A confined shaper lands a discussion that exists only on its own branch, resolved from the branch by its full ds-<id>-<slug> name. One test at the lowest layer covers the resolution.

# Notes

Reported by the shaper by mail as an owner order; the owner has not confirmed this row yet. Related: p-6ock5utzfd (shaper grants), p-5nma4otpmf (branch land refuses on an untracked plan file it does not touch), p-7voq66pfrn. The same session also saw `supervisor raise` refused `host-output-unreadable` because the worktree holds an untracked .fgos/installation.
