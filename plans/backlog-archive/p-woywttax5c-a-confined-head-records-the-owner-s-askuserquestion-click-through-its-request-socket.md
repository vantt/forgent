---
id: p-woywttax5c
title: A confined head records the owner's AskUserQuestion click through its request socket
status: done
statusC: done
area: questions
workType: task
created: 2026-12-26
createdBy: agent:claude-5ifu@fg-server2
---

# Why

The questions post-tool-use hook writes the event store directly, which a confined head cannot, so the owner clicks and then has to type a terminal command (friction askuserquestion-answer-not-recorded, shaper-questions-answer-refused-answer-not-owner).

# Done when

A click in a confined head's own prompt answers its question, forwarded to the host with a distinct via; a test drives the hook through a request socket.

# Notes

Owner decision 2026-12-26: the confined session asks the host itself; a confined agent forging a click on its own question is accepted. Related: p-j4flc6ls6b, p-cyozl74xji.
