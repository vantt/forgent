---
id: p-zqqshnht4z
title: The generated doctor how-to names the identity fix for rows that have their own cause
status: proposed
area: packaging-distribution
workType: bug
created: 2026-12-23
createdBy: supervisor:fgos-tzo5@fg-server2
---

# Why

scripts/render-doctor-howto-tables.mjs shows for each row the first registered fix that lists it. The rows git-operation-journal and git-repository-config are now also listed by the identity fix, so the table points the reader at that fix whatever the cause is.

# Done when

The generated table names every registered fix that repairs a row, or the one that fits its cause, and the hand-written note in the how-to is no longer needed.

# Notes

The how-to docs/how-to/install-fgos-in-a-project-and-use-doctor.md carries a note until then. Source: plans/261223-0017-reboot-keeps-repository-identity/reports/lead-261223-2013-reboot-identity-closing.md
