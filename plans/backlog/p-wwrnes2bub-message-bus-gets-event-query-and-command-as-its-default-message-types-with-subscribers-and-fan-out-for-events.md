---
id: p-wwrnes2bub
title: message-bus gets event, query and command as its default message types, with subscribers and fan-out for events
status: todo
statusC: in-flight
area: message-bus
workType: task
dependsOn:
  - p-jkyxkkojjl
created: 2026-12-28
createdBy: secretary:fgos-k35i@fg-server
---

# Why

Today a channel declares one receiver, so one event cannot reach the watcher and a dashboard without extra wiring, and nothing states what kind of exchange an item is. Owner, 2026-12-28: these three types and delivery belong to message-bus.

# Done when

message-bus declares the types event, query and command in its contract. Events share one channel, `broadcast`; an event carries a name declared by the module that sends it, a subscriber declares the names it wants (none means all), one subscriber's failure does not stop the others, and the newest of each machine, project and name is kept. A query and a command have exactly one receiver and one reply, a query's reply may be long and can be cancelled, on the channels `fleet-query` and `fleet-command`. A hung delivery does not block later ones. The `store-sync` and `mail` channels are unchanged; a machine on an older release is sent no event and loses nothing, because what an event says also travels by git, the Store and mail.

# Notes

Split from p-npjpgarwkb (fleet-coordination), which owns who may send, which operations may be asked from another machine and the record of received commands; none of that is here. message-bus knows the envelope (name, level, time, source, data), channels, delivery and the filter, and no name's meaning. Design: the decision table of discussion ds-j63lxb55ws. Built by plan 261229-0955-machine-link-and-message-types.
