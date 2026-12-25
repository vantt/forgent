---
id: p-xhe5lfdzjh
title: Claude's current expired-login line is not recognised as a dead login
status: proposed
area: supervision
workType: task
created: 2026-12-24
createdBy: shaper:fgos-oxcm@fg-server
---

# Why

Claude Code now shows 'Login expired · Sign in again to continue' when a login dies. No entry of LOGIN_PHRASES (packages/agent-protocol/rust/src/direct/mod.rs) matches it: they expect 'not logged in' and similar at the start of the line. Real heads showed this line on 2026-12-23 21:34Z and 2026-12-24 11:32Z (seen in supervisor-forgent-115/116 and secretary-miu-5/9 transcripts), and session read answered activity 'unknown' while the sign-in menu was open. A head stuck on it can then count as live and not be replaced.

# Done when

The recorded real screen of a Claude head whose login expired classifies as a dead login on an idle pane, and quoted text about logins still does not, with one proof.

# Notes

Found while shaping p-2otwq4fuc5 (discussion:ds-6hqx43udew), which covers agy only. Not checked: herdr's state for this screen while idle, before a person types /login; capture it first. The line starts with a glyph, so a start-of-line match must allow for it.
