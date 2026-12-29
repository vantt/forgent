---
id: p-t3fma6r6y2
title: Rename the mailbox's `rust/store` crate folder to `rust/adapters`, with modules named by what they touch (record, cli, hook)
status: todo
statusC: in-flight
area: agent-mailbox
workType: task
created: 2026-12-28
createdBy: secretary:fgos-k35i@fg-server
---

# Why

`packages/mailbox/rust/store` reads as the `store` component but is the mailbox's own adapter crate around its pure core: hooks, per-CLI adapters, the local mail record, head finders and verbs. Owner, 2026-12-28: rename it, in the shape `adapters/{record, cli, hook, ...}`.

# Done when

The folder is `packages/mailbox/rust/adapters`; the per-CLI module `adapters` is named `cli`; workspace manifests, the component authority model, specs and every path reference name the new paths; behaviour is unchanged.

# Notes

Keep the crate name `fgos-mailbox` and the data under `.fgos/runtime/mailbox`. The other modules keep their names.
