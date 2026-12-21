---
id: p-uqxzga55vn
title: Head forwarder read_answer ignores data.refusals[].code, so a relay refusal loses its code
status: proposed
priority: P2
area: session-host
workType: task
goal: p-xhbbdcvpct
ceiling: execute
created: 2026-12-19
createdBy: agent:claude-ajue@fg-server2
---

# Why

The head relay's read_answer in forwarder.rs does not read data.refusals[].code from the host answer. A refusal that carries its reason only in that array reaches the lead without its code, so the lead cannot tell refusals apart. Found while a confined lead was stuck on workflow refusals; not yet reproduced through the relay.

# Done when

A refusal whose code sits only in data.refusals[].code reaches the caller with that code, proven by one test at the forwarder; first reproduce it through the relay and record the result.

# Notes

Related: p-a3pwwllx27 (propose refusal cut off). Check whether that row's cause is the same before treating them as one.
