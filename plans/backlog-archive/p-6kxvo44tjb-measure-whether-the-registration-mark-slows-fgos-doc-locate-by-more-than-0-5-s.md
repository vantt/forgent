---
id: p-6kxvo44tjb
title: Measure whether the registration mark slows fgos doc locate by more than 0.5 s
status: done
statusC: done
area: documentation
workType: task
discoveredFrom: p-nqu7y7rr3j
notBefore: 2027-01-01T06:00:00Z
waitingOn: owner:lead
created: 2026-12-30
createdBy: lead:fgos-l2dr@fg-server
---

# Why

Criterion 5 (debt-ok) of plans/261230-1740-locate-marks-registered-units was not proven: the worker's sandbox refused to run the two builds and the scout-block hook keeps a lead from the build directories (p-67eeysqi6h). Only the side without the change is measured.

# Done when

The median of ten fgos doc locate calls with the change is recorded in plans/261230-1740-locate-marks-registered-units/reports/locate-timing.md beside the median without it, with the load of both, and the growth is at most 0.5 s or a row names what to do about it.

# Notes

Without the change: installed fgos 0.2.0 on fg-server, 2026-12-30 20:36, load about 3, median 1.68 s of ten calls after one warm-up. The draft and the procedure are in that report. The easiest route is the same ten calls on the installed release once it carries c67b870fee; alternating both builds in one sitting is the stronger proof.
