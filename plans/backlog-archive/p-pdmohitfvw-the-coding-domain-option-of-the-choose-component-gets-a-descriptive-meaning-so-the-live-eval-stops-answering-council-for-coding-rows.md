---
id: p-pdmohitfvw
title: The coding domain option of the choose component gets a descriptive meaning, so the live eval stops answering council for coding rows
status: done
statusC: done
area: choice
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

Plan 261220-2314 live eval (40 rows, threshold 0.6): 26 right, 11 wrong, 3 silent. All 11 wrong answers were council for rows whose fact is coding; the coding option's meaning is the bare word coding. Data, not code.

# Done when

The coding option's meaning is rewritten in the domain choice data; the live eval is re-run once through the secrets seam and reports counts only; wrong answers fall measurably (target: under 4 of 40) with the silent rate unchanged or lower.

# Notes

Found by plan 261220-2314 (one decision component); see its reports directory.
