---
id: p-a34vwxpjom
title: "Windows CI leg green and required: every crate and the whole npm suite on windows-latest, and the release gate counts a red Windows job as red"
status: done
statusC: done
area: ci
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

The Windows CI leg is not green and is not required, so a red Windows job does not stop a release. The full scope and evidence are in plan `plans/261220-1626-windows-ci-green/plan.md`. This file was rebuilt on 2026-12-21: the row's own file never reached main (the pending-files queue lost it, the known gap of p-sdob6gbxdj), so `fgos backlog checkpoint` refused the plan that cites it with `unknown-source`. The facts of the row live in the event store.

# Done when

Plan `261220-1626-windows-ci-green` is done: every crate and the whole npm suite pass on windows-latest, and the release gate counts a red Windows job as red.

# Notes

Plan: `plans/261220-1626-windows-ci-green/plan.md`. Rebuilt 2026-12-21 because the row's own file never reached main (the pending-files gap tracked by p-sdob6gbxdj); the facts of the row are in the event store.
