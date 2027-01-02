---
id: p-dra7cdpg2c
title: "Live proof: a confined unit runs land.regenerate.run in its seat with no refusal and a clean tree"
status: proposed
priority: P2
area: agent-confinement
workType: task
dependsOn:
  - p-aho4qjp3fl
  - p-vgwtkzgdbn
discoveredFrom: p-yncm5wec4t
goal: p-xhbbdcvpct
ceiling: execute
notBefore: 2027-01-05T02:00:00Z
waitingOn: owner:supervisor
created: 2026-12-16
createdBy: lead:fgos-hxkd@fg-server2
---

# Why

Criterion 13 of plans/261213-0816-fast-lane-and-unblocking is live-proof and owned by the supervisor. On 2026-12-16 a worker ran only the npm run build:skills part in its seat, and its tree was not clean afterwards because AGENTS.md lost a section.

# Done when

On the activated release, with runner.confinement.regenerateChain and planFootprintWrites on, one real unit runs the whole land.regenerate.run command in its seat with no refusal and git status is clean afterwards; the unit run id is recorded here.

# Notes

Owner: supervisor. Needs the row about the Outside tools section fixed first.
2026-12-28, head:supervisor-forgent on fg-server2: not measured. p-aho4qjp3fl is done, and regenerateChain and planFootprintWrites are true in .fgos/config.yaml. The proof needs a linked worktree, which the supervisor's grant does not allow it to create, so it was asked of lead:SUPERVISOR on fg-server2 (mail 60bbc43d607b34e8); no result yet.
2026-12-30 09:05 +07, head:supervisor-forgent on fg-server2: not measured. The mails to lead:SUPERVISOR are not read (p-llnyu7m4o7; the pane now answers as another session, p-dt57cqoozc). Asked instead of the lead of plan 261226-1826-allocator-ledger-and-board (mail ebe0171fee7fea5b): run the chain in one confined unit when it next brings main into its branch, and note the run id.
2027-01-02 09:10 +07, head:supervisor-forgent on fg-server: not proven, and now blocked. On the active release d68831b4 (source ed778dc9ce) the confined worker of unit-run-1798852083016-d5c47a45 (producer round 1) ran the chain in its seat: npm run build:skills ended with exit 1 at the projection ledger, because .fgos/installation is a symbolic link in that worktree. That is p-vgwtkzgdbn; take this proof again once its fix is in the activated release.

2027-01-02 15:50 +07, head:supervisor-forgent on fg-server: owner answered q-cqokzvti32 with option A (fix the error first). p-vgwtkzgdbn now has goal p-xhbbdcvpct and ceiling execute; this proof runs again once its fix is in the activated release.
