---
id: p-kj4yqujjsm
title: Identity state was written under the repository root (identity/pins/) because the state-root door accepts a path that resolves against the working directory
status: proposed
priority: P3
area: identity
workType: task
created: 2026-12-14
createdBy: planner:fgos-mtnq@fg-server
---

# Why

The main checkout holds an untracked identity/pins/ with three machine pins (fg-server-sqs7es, fg-server2-jdp2bv, design-lap-iezwlz), written 2026-12-07 23:46 +07, state "seen". The real pins live in the state root (~/.local/state/fgos/identity/pins/) with the same keys, state "confirmed" since 2026-11-08. Identity writes pins only to <state root>/identity/pins (packages/identity/rust/src/pins.rs:89), so some process ran with a state root equal to the repository's working directory. state_root_from (packages/holder-lock/rust/src/state_root.rs:104) returns FGOS_STATE_ROOT / FGOS_STATE_HOME / XDG_STATE_HOME as given, with no absolute-path check, so a relative or cwd-like value writes machine state into whatever directory the process runs in, and a second, unconfirmed pin store appears beside the real one.

# Done when

The process that wrote it is identified (or ruled out) and fixed; the state-root door refuses or normalises a non-absolute value by name; a test owns that behaviour; and the stray identity/pins/ in the main checkout is removed through the supervisor once its records are confirmed duplicates.

# Notes

Found while listing leftover files in the main checkout (2026-12-14). Stray records are duplicates of the confirmed ones, so deleting them loses nothing; left in place pending this row (owner chose to leave leftovers untouched).
