---
id: domain-doctrine-read
kind: procedure
owner: core
scope: repo
mode: append
specificity: 10
title: Domain Doctrine Read
description: Read the doctrine of the domain in play, from the fgOS payload, before working in it
lifecycle: live
valid_from: 2026-11-26
when:
  sessionType:
    - head
    - hand-opened
---

# Domain Doctrine Read

Once the domain resolves, read its doctrine, the `AGENTS.md` in that domain's folder under `domains/` of the running fgOS payload (the `payload-present` row of `fgos doctor` prints the payload root), never a file under the project's working directory. Read it before the first round, and before handing off to driving or loading the resolved stage skill; it states what the domain treats as settled, its constraints and its exits. An unknown domain is settled by `fgos-clarifying` first (`core/skills/fgos-clarifying/SKILL.md`).
