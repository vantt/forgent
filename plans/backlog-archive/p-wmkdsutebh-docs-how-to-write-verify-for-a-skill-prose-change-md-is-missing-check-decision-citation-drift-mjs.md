---
id: p-wmkdsutebh
title: docs/how-to/write-verify-for-a-skill-prose-change.md is missing check-decision-citation-drift.mjs…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

docs/how-to/write-verify-for-a-skill-prose-change.md is missing check-decision-citation-drift.mjs as a known trap for skill-prose verify commands. The how-to lists five traps for writing verify commands on skill-prose changes (rename ~200 files, tsk-f38) but never mentions scripts/check-decision-citation-drift.mjs, which flags bare D<n> citations (e.g. "D5") outside their own CONTEXT.md (message cites "decision 0017 -- inline the content, delete the id"). Live repro from tsk-4lh (2026-08-27): followed this how-to exactly to write verify for editing fgos-coding-validating/SKILL.md and fgos-coding-implement/references/worker-contract-and-orient.md, wrote text citing "(tsk-40m D5)", passed the local grep/npm-test checks the how-to prescribed, but fgos return's own full-suite npm test (4180 tests, only run at return/catchup time, ~2.5min) caught test/scripts/check-decision-citation-drift.test.mjs failing on exactly this pattern in all 4 real mirror copies (.agents/skills/**, plugins/fgOS/skills/**). Cost one full blocked -> take -> fix -> return cycle to recover. Fix scope: add this check as a sixth documented trap in docs/how-to/write-verify-for-a-skill-prose-change.md (pattern: never cite a bare D<digits> token outside a CONTEXT.md file in skill prose; either drop the id and inline the content, or run `node scripts/check-decision-citation-drift.mjs --skills-dir .agents/skills --skills-dir plugins/fgOS/skills` locally before relying on npm test's slower full-suite catch). Low risk, docs-only.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5jl2
old status: todo
kind: bug
deps: none
refs: none
