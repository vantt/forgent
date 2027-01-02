---
id: p-yricb6sf7d
title: A confined head can read the machine key that signs mail between machines
status: proposed
area: identity
workType: bug
created: 2026-12-25
createdBy: agent:claude-z3j3@fg-server2
---

# Why

<state root>/identity/machine-key is not covered by any confinement mask, so a confined head of the same user can read it and sign mail or identity records as this machine. Found while closing the message-bus key check on 2026-12-25.

# Done when

A confined head cannot read the machine key, proven by a probe from inside the cage, and every confined command that signs today still works through a host door.

# Notes

First list which confined commands sign with the key. Related gap: a head launched before ~/.fgos/private first existed does not get that mask either.
