---
id: p-5s233pymwg
title: "Every watcher tick verifies the whole signed presence history again: about 1,600 ssh-keygen processes"
status: proposed
area: identity
workType: bug
created: 2026-12-28
createdBy: agent:claude-62xe@fg-server2
---

# Why

An strace of one tick showed 1,602 ssh-keygen -Y verify calls in the claims step, which took 2 to 10 seconds. The count grows with the history.

# Done when

A tick verifies only what it has not verified before, or a bounded amount, without weakening the signature check.

# Notes

Security-sensitive: any cache of a verification needs its trust argument. Found while fixing p-zyxnj3m3u6.
