---
id: p-kmglxyqjuw
title: The secretary skill and the confinement spec describe the peers grant wrongly
status: proposed
area: agent-confinement
workType: task
created: 2026-12-29
createdBy: shaper:fgos-hceb@fg-server
---

# Why

The owner kept the peers grant on 2026-12-29 (q-auhe37r4wg), so its description must be right. The secretary skill says peers cannot SendMessage back and that the sockets are read-only; measured 2026-12-29 on fg-server, SendMessage works both ways between secretary and supervisor and the socket directory is bound read-write. Spec 9.1 says only the secretary has the grant; the permission table gives it to the supervisor too. Spec 9.1 also points to p-oqs75qwyco as the coming tighter design, which is now closed wontfix.

# Done when

core/skills/fgos-secretary/SKILL.md says peers can message the secretary back and no longer calls the sockets read-only; docs/platform/agent-confinement/spec.md section 9.1 names both secretary and supervisor and records that the owner accepted the risk instead of pointing to p-oqs75qwyco as open work.

# Notes

Text only, no code. Evidence: plans/discussions/ds-4aq4mke22c-discover-p-oqs75qwyco/DISCUSSION.md section 3 lines 1-5, and its settled decision that the owner keeps the peers grant of the secretary and the supervisor and accepts the risk.
