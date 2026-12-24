---
id: p-4swypuwxoz
title: A finished Git transfer whose remote outcome is unknown stays in the journal forever, and no verb settles it
status: proposed
area: git
workType: bug
discoveredFrom: p-fkbm6ao62y
created: 2026-12-24
createdBy: planner:fgos-sknx@fg-server2
---

# Why

fgos git recover settles an interrupted fetch or push by recording Transfer{unknown:true} (recover_transfer_with_admin, packages/git/rust/src/remote.rs). That outcome is terminal, so list_pending no longer lists the chain, a second recover never reaches it, and drains_by_housekeeping keeps it on purpose. Nothing bounds these chains, and every Git admission reads each retained one. The volume is not measured; it is expected to be low.

# Done when

A transfer with a recorded unknown outcome either leaves the journal under a stated rule or is settled by a verb that asks the remote, docs/platform/git/spec.md states which, and the owning test in packages/git/rust/tests/incidents.rs proves it.

# Notes

Found by the reality check of plan 261224-0717-git-journal-drains-finished-transfers, from reading the code. That plan corrects the wrong sentence in the spec and in wal.rs but keeps the chains.
