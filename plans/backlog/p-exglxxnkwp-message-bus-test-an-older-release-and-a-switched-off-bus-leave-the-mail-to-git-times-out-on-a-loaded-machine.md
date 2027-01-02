---
id: p-exglxxnkwp
title: Message bus test an_older_release_and_a_switched_off_bus_leave_the_mail_to_git times out on a loaded machine
status: proposed
area: message-bus
workType: task
discoveredFrom: p-xfmgdaml2u
created: 2027-01-02
createdBy: lead:fgos-o652@fg-server2
---

# Why

The test waits a fixed time for the other machine's release to be asked. On a busy machine it runs out ("waited too long for the release to be asked", apps/fgos/tests/message_bus_world/mod.rs:79), so the pre-land verify of plans that touch no message code goes red and each lead has to explain it again.

# Done when

The test passes repeatedly while a second full test run shares the machine, and still asserts the same behaviour: mail stays with Git when the other release knows no mail channel, has no delivery door, or either bus is switched off.

# Notes

Seen 2026-12-28 by the lead of 261228-2356 (host verify c-74982) and 2027-01-02 in the verify of documentation-register-and-spec-pages/plan at 9f125eee16 (ticket c-133044): red in the run (132 s) and in its rerun (83 s) with another suite beside it; on the same tree alone it passed in 35.5 s. Kept worlds on fg-server2: /var/tmp/fgos-v-1000/36151993/mb-old-1268595-0 and mb-old-2939900-0. Related: p-o6u7xskhvc, p-yatdzdawjl.
