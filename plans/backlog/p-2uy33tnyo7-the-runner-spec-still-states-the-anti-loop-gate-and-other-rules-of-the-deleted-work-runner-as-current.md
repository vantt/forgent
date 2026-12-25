---
id: p-2uy33tnyo7
title: The runner spec still states the anti-loop gate and other rules of the deleted Work runner as current
status: proposed
area: runner
workType: task
created: 2026-12-24
createdBy: supervisor:fgos-6xj5@fg-server
---

# Why

The old Work runner was deleted (the last commit on src/runner/anti-loop.mjs is c59e306753, 2026-12-16), but the runner spec and its subcomponent spec still describe its anti-loop gate as current behaviour. An agent that reads the spec before the code designs against a gate that does not exist, and row p-99592f2a asked to repair it.

# Done when

Every rule in docs/platform/runner/spec.md and docs/platform/runner/subcomponents/h-6979005beaf7/spec.md that describes only the deleted Work runner is removed or clearly marked as retired, starting with the anti-loop gate and its visit budget. Rules that still describe running code stay. The documentation checks pass.

# Notes

Found by the shaper of discussion ds-3nk7xtpaof, whose own backlog add timed out twice. Seen on 2026-12-24 at docs/platform/runner/subcomponents/h-6979005beaf7/spec.md:56 and docs/platform/runner/spec.md:93 and :158-159. The limit that runs today is the keeper's round cap (packages/supervision/rust/src/keeper.rs), which does not infer human intervention. Related: p-99592f2a.
