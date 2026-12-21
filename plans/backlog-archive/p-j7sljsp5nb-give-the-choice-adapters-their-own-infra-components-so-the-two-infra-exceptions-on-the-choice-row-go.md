---
id: p-j7sljsp5nb
title: Give the choice adapters their own infra components so the two infra exceptions on the choice row go
status: done
statusC: done
area: component-authority
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

The choice component (packages/choice/) holds a use-case core and two adapter crates, the Event Store log adapter (packages/choice/event-log/) and the Clef model adapter (packages/choice/clef/). The authority model has no way to give a crate under a component's path its own hexagon except a path exception, and a new component needs an owner answer, so phase 2 and 3 of plan 261220-2314-one-decision-component-choose recorded two infra exceptions on the choice row. The check wants every exception to name the row that removes it.

# Done when

Each adapter crate is owned by its own component row with hexagon infra, or the model offers a standing way to place an adapter crate beside its use case, and the two path exceptions on the choice row in packages/component-authority/model/components.yaml are gone, with `fgos coding authority check --diff origin/main` showing no new violation.

# Notes

Owner decision needed first: one new infra component for the two adapters, or two, or a model change. The component row must be declared with `fgos coding authority declare` and an answered owner question.
