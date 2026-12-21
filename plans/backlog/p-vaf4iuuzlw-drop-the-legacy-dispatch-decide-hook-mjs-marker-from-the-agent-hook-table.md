---
id: p-vaf4iuuzlw
title: Drop the legacy dispatch-decide-hook.mjs marker from the agent hook table
status: proposed
priority: P3
area: packaging-distribution
workType: task
goal: p-fu4fk62u5v
ceiling: execute
created: 2026-12-16
createdBy: agent:claude-aiwa@fg-server
---

# Why

The door row 'retired Node S5 hook script' (packages/component-authority/model/doors/retired-node-s5-hook-script.yaml) allows one legacy marker in packages/distribution/rust/src/agent_hooks.rs so an install can replace a hook entry an older install wrote. Its retiredBy named no owner; harden-next-round acceptance 10 requires an owner id or lasting.

# Done when

No supported install still carries the old dispatch hook entry (judged from the release support window), the legacy marker is removed from agent_hooks.rs, the door row is deleted or emptied, and test/architecture.test.mjs passes.

# Notes

Opened by the harden-next-round land point 2 integrator, 2026-12-16. Waits on the support window of releases that wrote the old entry.
