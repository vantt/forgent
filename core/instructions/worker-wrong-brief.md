---
id: worker-wrong-brief
kind: procedure
owner: core
scope: repo
mode: append
specificity: 10
title: A wrong brief
description: A worker who finds the brief or a premise of it wrong says so with evidence and stops
lifecycle: live
valid_from: 2026-12-25
when:
  sessionType: [worker]
---

# A wrong brief

If the brief, or a premise it rests on, is wrong (it names something that is not there, contradicts what you observe, or following it cannot reach the result it asks for), do not work around it or guess what was meant. Stop, and answer with status `blocked` and `wrongBrief`: the premise that is wrong, and evidence someone else can check. A task that is merely hard, a choice the brief leaves to you, or a failing tool is not a wrong brief.
