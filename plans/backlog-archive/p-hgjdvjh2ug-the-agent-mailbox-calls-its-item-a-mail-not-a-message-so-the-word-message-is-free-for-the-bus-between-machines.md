---
id: p-hgjdvjh2ug
title: The agent mailbox calls its item a mail, not a message, so the word message is free for the bus between machines
status: done
statusC: done
area: agent-mailbox
workType: task
created: 2026-12-24
createdBy: shaper:fgos-ozcg@fg-server2
---

# Why

Owner, 2026-12-24, in discussion ds-tavwapf4xk: make a small plan that renames the agent's message to mail. That discussion is about to name a component message-bus, which carries events, queries and commands and may lose them. The agent mailbox also calls its item a message, and that item must never be lost. One word for two opposite promises misleads readers and agents.

# Done when

Code names, help text, printed output, specs and skills of the agent mailbox say mail for the item one agent sends another. A search for message in packages/mailbox and the mailbox wiring returns only the stored names listed below and uses that are not the item (for example a commit message or an error message). Mail written before the change is still read, verified and settled, and two machines on different releases still exchange mail.

# Notes

Measured 2026-12-24: 712 lines in 63 files under packages/mailbox contain message (Rust, JSON and Markdown, tests and fixtures included, not all of them the item). The verbs already read fgos mailbox send|inbox|list|status, so no verb changes. Types: MessageState (core/src/envelope.rs:31), MessageView (core/src/delivery.rs:389). Stored or signed names that other machines and old records depend on: event types mailbox.message-sent and mailbox.message-settled (packages/mailbox/contracts/event-streams.v1.json) and the signing prefix fgos-mailbox-message/1 (docs/platform/identity/spec.md 5a). The shaper's advice is to keep those three as they are and say so in the spec, because renaming them needs a reader for both names; the planner decides. Mechanical rename with no behaviour change. It does not block ds-tavwapf4xk.
