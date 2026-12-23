---
id: p-zsfhrpi7y4
title: Finish the value classification pass for tier and effort/risk and sample answer quality
status: done
statusC: done
area: work-item
workType: task
ceiling: execute
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

The 2026-12-21 pass reached mission on about 82% of open rows but tier only about 46% and effort/risk about 2%, because many calls ended lock-busy while other sessions wrote the record. A judged criterion under 80% stays off in the order, so tier, effort and risk do not yet steer it.

# Done when

Re-running the classify pass leaves tier, effort and risk each on at least 80% of open rows (shares computed over open rows), and a hand sample of written answers is recorded in the plan's classification report.

# Notes

Report: plans/261220-2125-one-value-order/reports/classification-pass.md. The verb's coverage divides by all rows including closed; fix or document the denominator. Raise the lock wait or retry rows that end lock-busy. Owner chose not to re-run on 2026-12-21 for now.
