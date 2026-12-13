---
id: p-txuy7x6csz
title: Confined workers may reach Claude Code session sockets (/run/user/<uid>/cc-socks) and inject into…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Measured 2026-10-24 by lane MAIL V7f probe W7 (Claude Code 2.1.309): a raw same-user write to a session's socket at $XDG_RUNTIME_DIR/cc-socks/<pid>.sock, with no from_mode, into a prompting-mode session with no crossSessionInbound setting, is accepted with no dialog and starts a turn in ~1.25 s, delivered as a user-role message inside Claude's 'treat it as a teammate's request' frame. Bypass-mode sessions hold it (W2, W2b). BLIND_HIDDEN_ROOTS in src/runner/dispatch/confinement/resources.mjs on main does not list cc-socks or /run/user; whether bwrap launches expose it is unverified. If exposed, any confined runner worker could steer the owner's open Claude sessions. Needs: verify exposure with a real-bwrap test, then mask the Claude socket dir (or all of /run/user as MAIL's V7 harness does). Owner lane: runner confinement. Also relevant to the K1 rule in docs/platform/agent-mailbox/spec.md §7.2.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2gsbfe4lqh
old status: todo
kind: bug
deps: none
refs: none
