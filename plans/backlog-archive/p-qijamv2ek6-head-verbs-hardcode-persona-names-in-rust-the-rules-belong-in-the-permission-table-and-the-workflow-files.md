---
id: p-qijamv2ek6
title: Head verbs hardcode persona names in Rust; the rules belong in the permission table and the workflow files
status: wontfix
statusC: dropped
area: session-host
workType: task
mergedInto: p-ccrjnfiha7
created: 2026-12-28
createdBy: shaper:fgos-qjmh@fg-server2
---

# Why

The host decides several process rules by comparing persona names in Rust: packages/run-supervisor/rust/src/head_relay.rs (land, widen, run, workflow routes), apps/fgos/src/wiring/head_relay.rs (task and discussion lookup, session finish) and apps/fgos/src/wiring/head_session/start.rs (claims and task kinds). A new persona or a changed process needs a code change. The rule process-outside-code asks for process in workflows and data, with code as the generic guard.

# Done when

Each persona comparison in those files is listed and judged: a process rule moves to the permission table or the workflow file that owns it and is enforced by generic code; a comparison that stays has a stated reason. No agent in a sandbox gains a way to widen its own permission.

# Notes

Found while shaping ds-67wbywrx4h (row p-oeoxkrbqg6). That discussion owns two of these places: the land scope of a shaper and the owner-approval rule (needs_owner in backlog_host.rs, used by item_discovery.rs). This row holds the rest.
