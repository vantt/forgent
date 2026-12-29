---
id: p-gc4lxrcpm2
title: "Live proof: one owner click in a confined head is recorded with via hook:claude-forwarded"
status: proposed
area: questions
workType: task
notBefore: 2026-12-29T01:53:45Z
waitingOn: owner:supervisor
created: 2026-12-28
createdBy: agent:claude-5ifu@fg-server2
---

# Why

The click route landed and is on the activated release, but nobody has seen it work on a live confined head.

# Done when

After a confined head has been restarted on the active release, one owner click in its AskUserQuestion prompt shows via hook:claude-forwarded in the output of fgos questions show.

# Notes

Named follow-up of plans/261226-2245-click-in-asking-session, criterion 4 (live-proof, owner: supervisor). Heads started before the release are refused verb-not-granted until restarted.
Live proof seen, checked 2026-12-29 by head:supervisor-forgent on fg-server: `fgos questions show q-tqv36xfjie` shows via hook:claude-forwarded, option Approve, answered 2026-12-28T06:30:27Z in the session of head:shaper-ds-v34ufhmqlk on fg-server2, whose discussion opened 04:30Z, after that machine activated the release at 01:53Z. Three more records show the same via: q-yfevwdafb2, q-qbz6gixpgl, q-weapzqqv35. Done when is met; the row only needs a done plan that cites it to close.
