---
id: p-jkyxkkojjl
title: Split the link out of message-bus into its own component `machine-link`
status: todo
statusC: in-flight
area: machine-link
workType: task
created: 2026-12-28
createdBy: secretary:fgos-k35i@fg-server
---

# Why

The link between machines (keys, connections, bytes) is only a crate inside message-bus, so a reader looking for a way to another machine finds only the bus. The authority model also lists `machine link` and `machine bridge` as other names of the whole bus, while the same words name its lower layer. Owner, 2026-12-28: make the link a component named `machine-link`; message-bus is the protocol on top.

# Done when

`machine-link` is a declared component with its own owns, mustNotOwn and spec; message-bus depends on it and never the reverse, checked by the authority check; the link's frame limits live in its own contract; `machine link` and `machine bridge` are no longer other names of message-bus; behaviour is unchanged and fgosd still keeps one process.

# Notes

Reuse beyond the bus is not built here: telling two protocols apart on one listener, and long, cancellable or resumable streams, wait for a second real user. The one process (today fgos-message-bus) assembles both and keeps its name. Do it before p-wwrnes2bub.
