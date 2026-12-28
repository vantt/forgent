---
id: p-bbmrrxrww2
title: The coding planning skill tells planners to write rigorFloor=light, which the approval frame refuses
status: wontfix
statusC: dropped
area: coding-domain
workType: bug
created: 2026-12-26
createdBy: secretary:fgos-jvr6@fg-server2
---

# Why

domains/coding/skills/fgos-coding-planning/SKILL.md line 93 lists light|standard|high|critical; the frame accepts only low, standard, high, critical. On 2026-12-26 three owner approval questions carried light (q-tz3lijf7hh had to be asked again; q-phjlmneuzj and q-io4f2jsjo4 are waiting to be). Friction: approval-frame-rigor-word-refused.

# Done when

The planning skill names only the rigor words the frame accepts, and the generated skill copies are rebuilt.

# Notes

One-line wording fix plus npm run build:skills.
