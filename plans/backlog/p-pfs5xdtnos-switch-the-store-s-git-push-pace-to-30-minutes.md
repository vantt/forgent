---
id: p-pfs5xdtnos
title: Switch the Store's git push pace to 30 minutes
status: proposed
area: store
workType: task
created: 2026-12-28
createdBy: agent:claude-xcsv@fg-server2
---

# Why

The pace is built and switched off; until it is on, the number of pushes stays as before. Pre-approved in plans/261226-1756-store-fast-front (q-6argmhbyzc).

# Done when

After p-67622caw26 is closed, the project configuration turns the pace on (store.sync.paceByCopies), and a day of use shows at most 48 event pushes per machine or names the callers that push outside the pace.

# Notes

The sends in apps/fgos/src/wiring/message_bus/send.rs push outside the pace and are not in the criterion 5 test.
