---
id: p-66dwu3t67z
title: An idle Claude Code 2.1.358 head with an empty composer is refused unknown-composer, so neither session type nor a mailbox wake reaches it
status: proposed
area: session-host
workType: task
created: 2027-01-01
createdBy: supervisor:fgos-bqjk@fg-server2
---

# Why

On 2027-01-01 the lead of plan 261226-1826-allocator-ledger-and-board sat idle with an empty prompt line on Claude Code 2.1.358. `fgos session type` refused `unknown-composer` and `fgos mailbox send --wake` answered `local-next-tool-call` for the same reason, so the supervisor could not wake it. The friction class `unknown-composer` already had two records before this one (last 2026-12-30). An idle head that cannot be reached stays idle until a person types or the head is stopped and restarted.

# Done when

The cause of the refusal on that screen is proven. An idle Claude Code head with an empty composer on the installed version is recognised as empty, so session type and a mailbox wake both reach it. A captured screen of that version is in the terminal fixtures and its test proves it. A composer that really cannot be read is still refused.

# Notes

The refusal is `ComposerState::Unknown` in packages/session-host/rust/src/pane_io.rs. The newest idle fixture under packages/agent-protocol/contracts/fixtures/terminal/claude is for 2.1.357. The cause was not investigated in the supervisor wake. Related, other cause: p-zudfbjlg6h, p-6qvsfzhuj4.
