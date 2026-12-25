---
id: ds-3cjiyhtr45
title: "Discovery: Drop the legacy dispatch-decide-hook.mjs marker from the agent hook table"
status: paused
source:
  - p-vaf4iuuzlw
created: 2026-12-24
case: wf-run-1798154380715-ec8fa0b3
---

# Discovery: Drop the legacy dispatch-decide-hook.mjs marker from the agent hook table

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The code change is small and understood, but whether it may happen now depends on a support decision that was not found in the repository. Among the tags checked, only v0.1.0 wrote the old node-script entry; v0.2.0-rc.1, rc.5, rc.6 and rc.12 write the `fgos hook dispatch-decide` form and keep the marker to replace the old one.

**Open: the missing point**

> Are installs made by v0.1.0 (published 2026-09-18) still supported? The only approved window found is 30 days for the Node fallback escape hatch (earliest removal 2026-10-18, already past), which does not say it covers hook entries in installed projects. The owner needs to state that v0.1.0 installs are out of support, or give the condition that ends their support. Without the marker, `fgos doctor --fix` would no longer recognise and replace their old entry, which points at a deleted script. Whether any real project still carries that entry was not checked.

**Evidence**

> packages/distribution/rust/src/agent_hooks.rs:742 - the claude dispatch row carries .legacy(&["dispatch-decide-hook.mjs"])
> packages/distribution/rust/src/agent_hooks.rs:1119-1132 - a hook is owned if its command equals the row's, contains a legacy marker, or matches the owned form or kind; the marker is what matches the old node-script command
> v0.1.0:src/setup/claude-code-hooks.mjs:63 - v0.1.0 wrote `node "${CLAUDE_PROJECT_DIR}/scripts/dispatch-decide-hook.mjs"`
> v0.2.0-rc.1:src/setup/agent-hooks.mjs:88-89 - rc.1 already writes `fgos hook dispatch-decide` and lists the old name as a legacy marker
> CHANGELOG.md:763 - users are told an old-named entry is still recognised and replaced by `fgos doctor --fix`
> docs/platform/host-invocation-routing/spec.md:89 - the 30-day window is scoped to the Node fallback escape hatch
> docs/platform/host-invocation-routing/verification/source-preservation-audit.md:72 - records the legacy compatibility support window as not settled in the source docs
> packages/component-authority/model/doors/retired-node-s5-hook-script.yaml:12 - retiredBy waits until no install that wrote the old entry remains
> test/architecture.test.mjs:1718-1723 - a test looks up the door row by name and asserts the marker is allowed in agent_hooks.rs, so deleting the row retires or rewrites this test
> packages/distribution/rust/tests/goldens/agent-hooks-vectors.json:3510 - a golden vector holds the old node-script entry and would need updating

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Drop the legacy dispatch-decide-hook.mjs marker from the agent hook table
> 
> 
> # Why
> 
> The door row 'retired Node S5 hook script' (packages/component-authority/model/doors/retired-node-s5-hook-script.yaml) allows one legacy marker in packages/distribution/rust/src/agent_hooks.rs so an install can replace a hook entry an older install wrote. Its retiredBy named no owner; harden-next-round acceptance 10 requires an owner id or lasting.
> 
> # Done when
> 
> No supported install still carries the old dispatch hook entry (judged from the release support window), the legacy marker is removed from agent_hooks.rs, the door row is deleted or emptied, and test/architecture.test.mjs passes.
> 
> # Notes
> 
> Opened by the harden-next-round land point 2 integrator, 2026-12-16. Waits on the support window of releases that wrote the old entry.

**Open point**

> Are installs made by v0.1.0 (published 2026-09-18) still supported? The only approved window found is 30 days for the Node fallback escape hatch (earliest removal 2026-10-18, already past), which does not say it covers hook entries in installed projects. The owner needs to state that v0.1.0 installs are out of support, or give the condition that ends their support. Without the marker, `fgos doctor --fix` would no longer recognise and replace their old entry, which points at a deleted script. Whether any real project still carries that entry was not checked.

Source: p-vaf4iuuzlw
