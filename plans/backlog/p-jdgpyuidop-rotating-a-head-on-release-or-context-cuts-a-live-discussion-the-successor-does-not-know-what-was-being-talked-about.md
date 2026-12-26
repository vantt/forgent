---
id: p-jdgpyuidop
title: "Rotating a head on release or context cuts a live discussion: the successor does not know what was being talked about"
status: proposed
area: session-host
workType: bug
created: 2026-12-26
createdBy: agent:claude-5ifu@fg-server2
---

# Why

Owner, 2026-12-26: shaper, secretary and planner rotate while the owner is still chatting, before anything is recorded, and the chat is lost on return. Measured on this machine 12-22..12-26: 58 of 66 rotations of these three personas had reason release; 20 of 22 for shapers. A release rotation ignores whether a conversation is open, and no shaper handoff in that window carries the last message or a pending question: it names only the files to reread.

# Done when

A head in conversation with the owner is not replaced while a round is open: release and soft rotation wait; when rotation cannot wait, the session first records what was being discussed and what is still open. A round with nothing open and everything recorded rotates by itself. Every handoff of a conversation head carries the last exchange without relying on the model writing it, and the successor's first reply says where the discussion stood. Owning tests for each.

# Notes

Code first: the keeper decides from facts and copies the last exchange mechanically; prose covers only what to record and how to reopen.
