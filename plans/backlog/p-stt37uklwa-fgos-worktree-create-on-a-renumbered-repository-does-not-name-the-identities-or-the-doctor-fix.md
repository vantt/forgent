---
id: p-stt37uklwa
title: fgos worktree create on a renumbered repository does not name the identities or the doctor fix
status: proposed
area: worktree
workType: bug
created: 2026-12-23
createdBy: supervisor:fgos-tzo5@fg-server2
---

# Why

`fgos worktree create` answers only the cause `repository-identity-changed`. `Error::git` in packages/execution/checkout/src/error.rs keeps `error.cause` and drops the diagnostic, so the reader sees neither the recorded and found identities nor the doctor fix that repairs it.

# Done when

The refusal of `fgos worktree create` on a repository whose identity changed names both identities and the doctor fix, as the Git port's own diagnostic does.

# Notes

Found while closing plan 261223-0017. Source: plans/261223-0017-reboot-keeps-repository-identity/reports/lead-261223-2013-reboot-identity-closing.md
