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

message-bus declares the three types in its contract; an event reaches every subscriber on a machine and one subscriber's failure does not stop the others; a query and a command have exactly one receiver on a machine and one reply; the store and mail items are unchanged; an older machine falls back with nothing lost.

# Notes

Split from p-npjpgarwkb (fleet-coordination), which owns content, level, who may send, permission rules and the record of who asked; none of that is here. message-bus still does not know what a receiver does with an item. Open: whether long, cancellable replies (needed to see logs on another machine) are part of this row. `call` exists for one reply; no query or command channel exists yet.
