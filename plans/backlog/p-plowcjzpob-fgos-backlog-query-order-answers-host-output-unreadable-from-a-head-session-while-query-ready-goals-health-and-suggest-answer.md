---
id: p-plowcjzpob
title: fgos backlog query order answers host-output-unreadable from a head session while query ready, goals, health and suggest answer
status: proposed
area: session-host
workType: task
created: 2026-12-22
createdBy: supervisor:fgos-bu24@fg-server
---

# Why

On 2026-12-22 on fg-server, `fgos backlog query order` run by the shaper of ds-wp7ibx6xtx (help event 09fcba6a3339346c) and again by the supervisor exits 1 with `host-output-unreadable: the host verb printed no JSON document`. In the same minute `query ready`, `query goals`, `query health` and `query suggest` answered. The supervisor skill names `query order` as one of the three views a wake reads instead of the whole backlog index, so a wake cannot read the pull order. The cause is not confirmed: the message comes from the relay, which found no JSON object in the output of a verb that exited 0, and a reply that is only too large has its own code, `reply-too-large`.

# Done when

`fgos backlog query order` run from a head session answers the order, or a named refusal that says why, on a store with more than 500 open rows; the test that owns the relay's reading of a host answer covers the case that failed.

# Notes

Same code, possibly the same cause: p-kcgp2x4cc4 (questions list --all, still failing on 2026-12-22), p-huxlfxjbmv and p-xwdn7jbma3 (workflow propose). Check them together. The message is produced in packages/session-host/rust/src/forwarder.rs (read_answer) and apps/fgos/src/wiring/head_relay.rs (host_call).
Seen again 2026-12-25 on fg-server, now with a named code: `query order --json` printed 720100 bytes and was refused reply-too-large, over the 262144 the relay reads (a shaper: 721587 bytes). Duplicate row p-nk4j4qwoyb was closed into this one.
