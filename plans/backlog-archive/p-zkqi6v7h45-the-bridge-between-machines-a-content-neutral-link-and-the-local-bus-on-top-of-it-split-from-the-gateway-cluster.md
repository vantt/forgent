---
id: p-zkqi6v7h45
title: "The bridge between machines: a content-neutral link and the local bus on top of it, split from the gateway cluster"
status: done
statusC: done
area: connector
workType: task
source:
  - discussion:ds-tavwapf4xk
created: 2026-12-24
createdBy: shaper:fgos-bpbk@fg-server2
---

# Why

Owner, 2026-12-24 (ds-dewrrfsb7k): the bridge is a different thing from the gateway, so it gets its own item. The gateway is the door for callers from outside (REST, MCP, the web dashboard it hosts); the bridge carries information between the owner's own machines. Until now both sit in p-i33nf2avje and its discussion ds-64l3h22msc, where the connector was designed to carry Event Store events only and to be a client of the bus. The owner wants a bridge that is agnostic of domain, data, record, format and schema, on which kinds of information can be added and removed later, not only events.

# Done when

A discussion of its own is settled on: (1) the envelope, the channels, and how long streams run beside short messages without blocking them; (2) the three kinds event, command and query over two ways of carrying (one way, and ask with an answer), with rules for a repeated, late or unanswered command; (3) pairing and the addresses machines dial, reusing the pins of Identity; (4) the list of commands a paired machine may send, as machine config; (5) how the local bus uses the bridge; (6) the library, picked from a trial with measurements (Zenoh and iroh at least, with a long stream running beside short messages, over Tailscale and a LAN, a peer that drops and returns, memory and dependency weight); and its plan is done.

# Notes

Decided inputs are in plans/discussions/ds-dewrrfsb7k-fgosd-machine-process/DISCUSSION.md, section 3 'Nối máy thành cluster' and the decision table: the neutral bridge below the bus, the three kinds and two ways, pairing means 'this machine is mine' with one level of trust, the command list in ~/.fgos/config.yaml (agreed for now), five rules against bureaucracy, origin stays the arbiter of claims. Older inputs in ds-64l3h22msc: pairing without a discovery step, the bus as a transient channel beside the durable Event Store, wake coalescing, once-per-project actions, the unrun library trial. p-i33nf2avje and ds-64l3h22msc keep the gateway only. The bridge and the bus run as parts under fgosd (p-feeimsknln); shaping and the library trial need not wait for it, building does. Fast claims between machines belong to p-visehu5hoy.
