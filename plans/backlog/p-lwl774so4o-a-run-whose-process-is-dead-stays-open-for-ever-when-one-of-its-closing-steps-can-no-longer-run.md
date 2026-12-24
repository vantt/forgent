---
id: p-lwl774so4o
title: A run whose process is dead stays open for ever when one of its closing steps can no longer run
status: proposed
area: run-supervisor
workType: task
created: 2026-12-24
createdBy: shaper:fgos-f6et@fg-server2
---

# Why

Read from the attempt records of the main checkout on 2026-12-24: 18 attempts from before the last reboot have a receipt.json but no closed.json. For 12 of them the host binary named by the envelope (hostBin) no longer exists, and attempt steps run only from that path (docs/platform/run-supervisor/spec.md, adopt step 5), so adopt can never close them. For the other 6 the binary exists; one (head-secretary-miu-159) logged 'step release-slot left open: herdr status server reports no running socket', the cause of the other five was not looked into. Unit-run retention keeps any run with an unclosed attempt, so such directories are never pruned (97 MB in all today). The cause is the unfinished step, not the PID namespace.

# Done when

An attempt whose supervisor, gate and agent are proven dead reaches closed, with the step that could not run named in its record, when its release is gone or the terminal host it must release a slot in is gone; an attempt with a live process is never closed; and the owning test proves both.

# Notes

Found while shaping ds-ibiixcr5u4 (p-lu3paxjjci). Read from files inside a sandbox; no host-side adopt probe was run. The adopt probe already reports adoptable=false with the missing paths (commit bdda807006); prior art to read first.
