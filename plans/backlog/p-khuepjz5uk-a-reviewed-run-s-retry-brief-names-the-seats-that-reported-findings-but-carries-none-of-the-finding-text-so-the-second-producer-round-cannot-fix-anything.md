---
id: p-khuepjz5uk
title: A reviewed run's retry brief names the seats that reported findings but carries none of the finding text, so the second producer round cannot fix anything
status: proposed
area: runner
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-zltk@fg-server2
---

# Why

In unit-run-1797984165268-45cae8b4 (plan 261223-0017-reboot-keeps-repository-identity, phase 1, 2026-12-23) the reviewer and red-team seats each wrote a report with real findings. The brief of producer round 2 said only 'Seat reviewer reported findings' and 'Seat red-team reported findings'. The producer changed no file and settled blocked after about 15 minutes, which used up the last of its two rounds; the lead must now paste the findings into a new run by hand. Every reviewed run whose checkers answer in a report can lose its rework round the same way.

# Done when

The brief of a rework round carries the text of each finding from the checker seats of the previous round, or a path to their reports that the producer seat can read. A test drives a reviewed unit whose checker reports a finding and proves the next producer brief contains that finding.

# Notes

Evidence: producer/2/assignment.json against reviewer/1 and red-team/1 runs/01/worker-output/outbox/report-1.md under .fgos/assignments/unit-run-1797984165268-45cae8b4/. Friction class: rework-findings-without-text. Not checked: whether the checkers left a structured findings field empty or the runner dropped it.
