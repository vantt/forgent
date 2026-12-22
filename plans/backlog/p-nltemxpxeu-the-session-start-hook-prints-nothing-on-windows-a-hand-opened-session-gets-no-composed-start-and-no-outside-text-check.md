---
id: p-nltemxpxeu
title: "The session-start hook prints nothing on Windows: a hand-opened session gets no composed start and no outside-text check"
status: proposed
priority: P3
area: session-host
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

apps/fgos/src/wiring/session_rotation_hook_unsupported.rs answers every non-Unix call with exit 0 and no output, because the module is built on the head request socket client. The hand-opened session start (start-context composer plus the read-only outside-text check) needs no socket, so a Windows user loses it. Only the stop and rotate events need the socket.

# Done when

On Windows `fgos hook session-rotation --event session-start` prints the same additionalContext as on Unix for a session with no head identity, and the outside_text session start test runs on Windows.

# Notes

Named gap of the Windows CI plan (phase 7): apps/fgos/tests/outside_text.rs a_session_start_lists_the_changed_and_unheld_outside_units. Split the socket-free start path out of session_rotation_hook.rs rather than extending the stub.
