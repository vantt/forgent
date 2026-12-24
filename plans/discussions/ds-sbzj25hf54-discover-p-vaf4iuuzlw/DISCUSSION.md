---
id: ds-sbzj25hf54
title: "Discovery: Drop the legacy dispatch-decide-hook.mjs marker from the agent hook table"
status: open
source:
  - p-vaf4iuuzlw
created: 2026-12-24
case: wf-run-1798154030649-2805ef09
---

# Discovery: Drop the legacy dispatch-decide-hook.mjs marker from the agent hook table

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The footprint is small and known: one legacy marker, its door row, and the tests and golden vectors that carry the old script name. What cannot be concluded is whether the marker may go now. The item judges that from a release support window, and the searches found none that covers agent-hook entries.

**Open: the missing point**

> The rule for when an install that wrote the old 'scripts/dispatch-decide-hook.mjs' entry stops being supported (for example a number of days or releases after v0.2.0-rc.13 of 2026-11-28, or the lowest release an upgrade may start from), and what happens to an entry nobody rewrote by then. The 30-day window found is for the Node fallback after a preview release and does not speak about hook entries. Whether installs in other projects or on other machines still carry the entry was not observed.

**Evidence**

> plans/backlog/p-vaf4iuuzlw-drop-the-legacy-dispatch-decide-hook-mjs-marker-from-the-agent-hook-table.md:20 - done is judged from the release support window; line 24 - the item waits on that window
> CHANGELOG.md:763 (section v0.2.0-rc.13, 2026-11-28, heading at line 636) - the script is gone and an old entry is still recognised and replaced by 'fgos doctor --fix'; the newest release section is v0.2.0-rc.53, 2026-12-24 (line 10)
> docs/platform/host-invocation-routing/roadmap.md:62 and :137 - the approved 30-calendar-day window is for the Node fallback after preview release publication, not for hook entries
> docs/platform/host-invocation-routing/verification/source-preservation-audit.md:72 - a legacy compatibility support window is listed as a product/support decision not settled in the source docs
> packages/distribution/rust/src/agent_hooks.rs:742 - .legacy(&["dispatch-decide-hook.mjs"]) on the Claude PreToolUse dispatch row; lines 1119-1132 - ownership is the exact command, a legacy marker, an owned form or a shim call of the same kind
> packages/component-authority/model/doors/retired-node-s5-hook-script.yaml - one allowed match in agent_hooks.rs; retiredBy names p-vaf4iuuzlw, when no install that wrote the old entry remains
> test/architecture.test.mjs:1718-1722 - the door test looks up this row by name and asserts the marker passes in agent_hooks.rs
> packages/distribution/rust/tests/goldens/agent-hooks-vectors.json:3510 - a vector installs over the old node dispatch-decide-hook.mjs entry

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

> The rule for when an install that wrote the old 'scripts/dispatch-decide-hook.mjs' entry stops being supported (for example a number of days or releases after v0.2.0-rc.13 of 2026-11-28, or the lowest release an upgrade may start from), and what happens to an entry nobody rewrote by then. The 30-day window found is for the Node fallback after a preview release and does not speak about hook entries. Whether installs in other projects or on other machines still carry the entry was not observed.

Source: p-vaf4iuuzlw
