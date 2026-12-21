---
id: p-vj7naljiqw
title: Mailbox record root joins the invocation-root door
status: proposed
priority: P3
area: git
workType: task
goal: p-3mb6wnhusd
ceiling: execute
created: 2026-12-16
createdBy: agent:claude-aiwa@fg-server
---

# Why

apps/fgos/src/wiring/mailbox_root.rs picks the mailbox record root apart from fgos-git invocation root; the door row resolve-invocation-root carries it as debt, retired by the mailbox-verb move. Opened at the close of plans/261124-1026-harden-next-round.

# Done when

mailbox_root.rs decides through the invocation-root door (or the row records why the hook path keeps its own) and the debt entry leaves resolve-invocation-root.yaml.

# Notes

Named debt of harden-next-round phase 5r.
