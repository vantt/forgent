---
id: p-yzhxzqf33m
title: "Automated CHANGELOG capture wired into fgOS's compound-learn/retrospective pipeline: when a done"
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Automated CHANGELOG capture wired into fgOS's compound-learn/retrospective pipeline: when a done item has a user-visible change (new CLI flag, new command, breaking change, behavior change), capture a changelog entry (Keep-a-Changelog categories: Added/Changed/Fixed/Removed) at the same retrospective stage fgos-compounding already runs at, reusing the existing additive-fold merge-by-docPath mechanism (findAllSourceCaptureIds in src/report/enduser-index.mjs) so many items can append to one shared CHANGELOG.md. Do NOT force this into the existing Diataxis docType enum (DIATAXIS_DOC_TYPES in src/state/store.mjs:846, QUADRANT_META in enduser-index.mjs) -- changelog entries are not tutorial/how-to/reference/explanation, that would be a category error. Needs its own sibling schema field/event (e.g. outcome.changelogEntry: {version, category, text}), separate from docType/docPath, touching src/state/store.mjs (schema), bin/fgos.mjs (new capture flag), a new sibling module next to enduser-index.mjs, and the fgos-compounding skill's classification instructions. Context: raised during an install/setup/config/doctor audit (2026-08-07) that found no CHANGELOG.md exists despite package.json sitting frozen at version 0.1.0 across dozens of merged features -- real gap for external consumers of npm install -g github:vantt/forgent, but no reported friction yet, so this is deliberately NOT urgent. Immediate interim fix decided separately: bootstrap a manual CHANGELOG.md (Keep a Changelog format) updated by hand at merge time; this automated version is the follow-up to build once/if manual upkeep becomes real pain, not before.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-12m
old status: todo
kind: bug
deps: tsk-469, tsk-3ip
refs: none
