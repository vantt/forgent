---
id: p-5tgrsqevy3
title: After an account re-logs in, its provider-capacity quarantine is not cleared by itself (seat binding, priority high; lead:SUPERVISOR 2026-12-04)
status: done
priority: P1
area: seat-binding
created: 2026-12-04
createdBy: secretary:fgos-q2kg@fg-server2
---

# Why

On 2026-12-04 two accounts stayed quarantined after they logged in again until someone cleared the quarantine by hand. A fresh login proves the account works, yet the quarantine record stays, so seats and decide keep refusing a healthy account.

# Done when

A successful re-login (or a passing account probe) of a quarantined account clears its provider-capacity quarantine through the account door with no hand step; a test covers re-login clearing it and a still-failing probe keeping it.

# Notes

Related, different cause: p-aotskcx4ys (quarantine ignores the provider reset time), p-njgws5wsex (seat ranking leases a quarantined account), p-ufgicxjfij (agy probe leg so quarantine can be lifted). Owner agreed 2026-12-04 11:32 via lead:SUPERVISOR; placement goes to the planner of ds-mqxkeqf44j.

Done by plan 261204-1134-tiers-0-8-late-rows phase 13, landed at 6ff3140f17 (2026-12-04). A provider-capacity quarantine (`quota-limit` or `auth-token`) now leaves on its own when any file under the account's login store is newer than `quarantinedAt`: lockless reads and `inspect_provider_capacity` stop reporting it, and `acquire_named_account_lease` clears it under the state lock with the same `clear-quarantine` audit line a hand clear writes, while a passing probe clears it as before and a still-failing probe keeps it. Proof `a_new_login_clears_a_quota_limit_quarantine_in_the_read_and_the_inspection`.
