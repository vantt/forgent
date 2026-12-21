---
id: p-u7t6ws4ezy
title: "fgos session start fails with identity-unavailable because the Identity lookup takes 15-25 s against a fixed 20 s limit"
status: done
statusC: done
priority: P2
area: session-host
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-09
createdBy: claude:vantt@fg-server
---

# Why

On fg-server (2026-12-08/09) `fgos identity resolve <role>` takes 15-25 s (95 MB, about 8 s of CPU) and `src/session-host/head-start.mjs:160` gives the spawn a fixed 20_000 ms timeout, so `fgos session start` fails `identity-unavailable … ETIMEDOUT` about two attempts in three; starting two heads needed up to a dozen retries. The same timeout happens outside any cage, so it is not a confinement fault. The head also showed the call as fast (0.005 s) from inside the cage, so the slow path needs a cause (the 16 GB `.fgos`, a scan per call, or load).

# Done when

`fgos identity resolve` answers in well under the limit on this machine, or the limit follows the measured time, and `fgos session start` succeeds on the first try at load under 5.

# Notes

Evidence: plans/261208-1813-confinement-live-after-rc/reports/live-rows-supervisor.md. Do not raise the limit alone without finding why the lookup is slow.
