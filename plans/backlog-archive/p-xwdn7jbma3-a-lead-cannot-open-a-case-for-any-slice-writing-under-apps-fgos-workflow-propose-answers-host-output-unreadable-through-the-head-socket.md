---
id: p-xwdn7jbma3
title: "A lead cannot open a case for any slice writing under apps/fgos: workflow propose answers host-output-unreadable through the head socket"
status: done
statusC: done
priority: P1
area: workflow
workType: task
discoveredFrom: p-ttkcd62qbb
parent: p-7qit2fi37z
created: 2026-12-20
createdBy: lead:fgos-ebxw@fg-server
---

# Why

On 2026-12-20 the lead of plans/261220-1745-fast-p-ttkcd62qbb ran 'fgos workflow propose --slices <file> --json </dev/null' through its request socket. A one-slice list writing apps/fgos/src/wiring/questions_hook.rs (verify 'true') answers host-output-unreadable; the same slice writing docs/reading-map.md answers ok:true in 0.4 s, and the --request form with the apps/fgos path answers too. Likely the case proposal's test expansions for the fgos crate exceed what the socket relays. Row p-a3pwwllx27 (done) fixed a related truncation. Every plan touching the fgos crate is blocked at case opening. Friction rnd:02c4227751a31d62d0cbdecbd41174c8.

# Done when

A confined lead's workflow propose for a slice writing a file under apps/fgos answers the whole proposal (or a named refusal) through its socket, proven by a test of the relay with a proposal of that size.

# Notes

Repro slice: {"slices":[{"id":"a","objective":"x","writes":["apps/fgos/src/wiring/questions_hook.rs"],"verify":"true"}]}. Blocks plan 261220-1745-fast-p-ttkcd62qbb phase 1.
