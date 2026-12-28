---
id: p-elpp5kv3nx
title: "The keeper cannot start a planner or shaper for a discussion with a long directory name: the shortened head name does not resolve back"
status: done
statusC: done
area: session-host
workType: bug
created: 2026-12-23
createdBy: supervisor:fgos-da2i@fg-server2
---

# Why

The keeper names the head with `portfolio::head_name`, which cuts a long discussion directory to 32 characters and adds a hash tag (`forgent-ds-q6kga54hr6-disc-34cd0`). `resolve_discussion` in apps/fgos/src/wiring/head_relay.rs only matches by prefix, so it refuses `discussion-not-found`. `resolve_plan` in the same file already resolves the tagged form for plans. Every discussion written by discovery is named `ds-<id>-discover-p-<id>`, which is always too long, so none of them gets its planner or shaper until a supervisor starts it by hand.

# Done when

A planner or shaper named by `portfolio::head_name` for a long discussion directory resolves to exactly that discussion, by the same tag rule `resolve_plan` uses (one shared rule, no second copy). A tag that fits no directory still refuses `discussion-not-found`. An owning test uses a `ds-<id>-discover-p-<id>` directory for both personas.

# Notes

Seen 2026-12-24 on fg-server2: event e9ff75ea500edad7, `keeper-failed:discussion-not-found`, for ds-q6kga54hr6. Read in the source, not reproduced by a test. Workaround: `fgos session start planner|shaper --name ds-<id>`, which started both heads. p-ucnc6j52qk is a different cause of the same code: a topic with no directory at all.
