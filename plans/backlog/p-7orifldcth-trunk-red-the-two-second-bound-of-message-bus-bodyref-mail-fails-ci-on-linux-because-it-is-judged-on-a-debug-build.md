---
id: p-7orifldcth
title: "Trunk red: the two-second bound of message-bus bodyRef mail fails CI on Linux because it is judged on a debug build"
status: proposed
area: message-bus
workType: bug
created: 2026-12-27
createdBy: agent:claude-onxd@fg-server2
---

# Why

cargo (workspace) is the only Linux job failing on main at a422a4b60c (run 52142224918) and on branch fix/lead-watch-findings (run 52135865893): apps/fgos/tests/message_bus.rs mails_with_bodies_kept_by_reference_are_answered_within_two_seconds_of_the_hand_off, p99 2427 ms against 2000. The sibling speed test is ignored on debug builds ('speed bound: judged on a release build', commit 74d51af697); this one is not. A failed run also keeps its /tmp/mb-* world. Separately, main's macos job fails 18 store conversion and way-back tests, and main's windows jobs do not compile (missing windows_private_dir).

# Done when

cargo (workspace) on main is green over repeated runs without weakening what the bound proves.

# Notes

Related: p-5cjrus36wg (send with a body kept in git takes about 5 s).
