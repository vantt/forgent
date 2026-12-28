---
id: p-nlwfhlo3cw
title: A finished coding verify or coding test ticket wakes the head that asked for it
status: done
statusC: done
area: runner
workType: task
created: 2026-12-26
createdBy: agent:claude-onxd@fg-server2
---

# Why

Trial lead of plan 261226-1015: its host check (ticket c-248587-1798302123428, verb coding verify) settled green at 00:15 on 2026-12-27 and no mail was sent; the lead had ended its turn expecting one and stayed idle for over 40 minutes. A ticketed pack verb (ticketed_run in packages/run-supervisor/rust/src/head_request.rs) only writes the settled ticket; only the run/land ticket runner in apps/fgos/src/wiring/head_relay.rs sends a wake.

# Done when

Every head ticket that settles, done or failed, wakes its head through the same door, with a proof for a ticketed pack verb.

# Notes

Related: p-7u5fqv45y5 (a waiting lead shows nothing).
