---
id: p-73gjgsa63q
title: A claude run that fails credential-provisioning is bound to the same account again
status: proposed
priority: P2
area: runner
workType: task
discoveredFrom: p-e5mc27lmev
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-16
createdBy: lead:fgos-p77u@fg-server2
---

# Why

On 2026-12-16 two runs in a row failed after 2 s on an account whose login had expired and whose refresh was in cooldown, although other accounts of the pool worked the same morning. The lead had to pick another executor by hand.

# Done when

A run refused login-expires-before-seat-timeout goes to the next account of its pool before any seat starts, with a test, and the refusal appears only when no account of the pool is usable.

# Notes

Tickets c-410435-1797388957113 and c-411283-1797388990388; friction class credential-provisioning-no-account-failover.
