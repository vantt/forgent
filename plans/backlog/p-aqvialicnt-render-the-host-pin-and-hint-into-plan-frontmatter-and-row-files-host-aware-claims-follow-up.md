---
id: p-aqvialicnt
title: Render the host pin and hint into plan frontmatter and row files (host-aware claims follow-up)
status: proposed
area: work-item
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

Phase 04 of plan 261221-1051-host-aware-claims keeps host (pin) and preferHost (hint) as record-only facts by owner decision: backlog show and admission read them, but plan frontmatter host and row files do not carry them, so a reader of the files alone cannot see a pin. Phase 07 wording 'frontmatter host becomes its render' is read accordingly until this lands.

# Done when

The checkpoint renders host and preferHost into plan frontmatter and row files, the import diff classifies them, and a round trip through render and import changes nothing.

# Notes

Touches packages/work-item/rust/src/render (diff.rs touched list, row and plan render) and apps/fgos/src/wiring/backlog_checkpoint.rs. Events: work-item.facts-set host/preferHost and work-item.artifact-host-set.
