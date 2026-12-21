---
id: p-24hbfnvlnd
title: fgos can-i outside a head is refused by admission instead of answering locally
status: done
statusC: done
priority: P3
area: host-surface
parent: p-hfcsr32zyt
goal: p-xhbbdcvpct
ceiling: execute
created: 2026-12-09
createdBy: supervisor:fgos-sxwm@fg-server2
---

# Why

Outside a head, fgos can-i <verb> answers 'admission refused: caller admission denied: operation can-i.decide not found in catalog', although its help says it runs locally and answers for FGOS_HEAD_PERSONA.

# Done when

The verb answers locally, or says that no head persona applies, as the help promises.

# Notes

Found by the secretary while landing on fg-server2, 2026-12-09 (handoff 9b4c5bfda99733ab).
