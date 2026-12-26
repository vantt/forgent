---
id: p-3dzb5r4jag
title: A Windows CI test about a stale record with a reused holder pid fails
status: proposed
area: runner
workType: bug
created: 2026-12-26
createdBy: agent:claude-z3j3@fg-server2
---

# Why

a_stale_record_with_a_reused_holder_pid_is_empty_at_once failed in the Windows cargo leg of CI run 51930501037 at head 6e95c4e882, so that leg is still red.

# Done when

The cause is proven and the test passes on the Windows CI leg without being weakened.

# Notes

Cause not looked at yet.
