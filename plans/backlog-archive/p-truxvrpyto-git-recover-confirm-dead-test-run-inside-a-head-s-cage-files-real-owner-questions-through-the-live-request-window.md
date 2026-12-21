---
id: p-truxvrpyto
title: git_recover_confirm_dead test run inside a head's cage files real owner questions through the live request window
status: done
statusC: done
priority: P2
area: session-host
workType: task
parent: p-hfcsr32zyt
goal: p-xhbbdcvpct
ceiling: execute
created: 2026-12-16
createdBy: supervisor:fgos-fpzm@fg-server2
---

# Why

On 2026-12-16 the lead of 261210-1810-semantic-search-space ran the fgos crate tests in its cage. The fixture as_own_writer in apps/fgos/tests/git_recover_confirm_dead.rs clears FGOS_CONFINED but not FGOS_HEAD_REQUEST_SOCKET, so its `fgos git recover [--confirm-writer-dead forgotten-session|owner-session]` calls were forwarded to the real host window. Each run filed 3-4 owner questions (q-f3dlsr4d7w, q-57oc5jazcr, q-twrvl64pza, q-rm5inhkyzw, q-66h6gujcx2, q-yevozaaibw, q-sf6h3uj2ux). The owner's attention is spent on test data, and an answer to run one would run it against the real repository.

# Done when

Running the fgos crate tests with FGOS_HEAD_REQUEST_SOCKET set to a live window sends no request to it: the fixture environment for spawned fgos processes removes the variable, for every test file that spawns the binary as a non-head caller. The existing confirm-dead tests pass inside and outside a head's cage.

# Notes

Seen at 05:17 and 05:25 UTC. Other files under apps/fgos/tests that strip the confinement variables should be checked for the same gap. Workaround: run the tests with env -u FGOS_HEAD_REQUEST_SOCKET.
