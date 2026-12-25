---
id: ds-xv3yks3w6f
title: "Discovery: fgOS and `ak` coexist without duplicate hooks or instruction blocks: `ak update` stops re-adding hooks and an install-order test proves both orders"
status: open
source:
  - p-432hghaagj
created: 2026-12-25
case: wf-run-1798163441542-4c6c07ad
---

# Discovery: fgOS and `ak` coexist without duplicate hooks or instruction blocks: `ak update` stops re-adding hooks and an install-order test proves both orders

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The fgOS hook side has landed and two ak-owned duplicate hooks are still in the tracked settings. What this item must deliver for the ak side, and whether later outside-text work already meets the instruction-block criterion, is not decided.

**Open: the missing point**

> (1) How 'after ak update each hook is registered once per event' is to be met: a fix in ak (who asks the maintainers), an fgOS change that makes its guarded command form acceptable to ak, fgOS de-duplicating ak entries (contradicts the current ownership rule), or narrowing the criterion. (2) Whether the install-order test runs the real ak or a fixture imitating its writes; with ak unfixed, a test of real behaviour would find duplicates that fgOS may not remove. (3) Whether the existing outside-instruction-text row (reports units not held) satisfies 'doctor reports instruction blocks loaded twice', including copies in global or ancestor folders that are only listed as unselectable. The installed ak version and whether a newer ak recognises the guarded form were not checked (ak --version needed approval); this does not settle points 1-3.

**Evidence**

> .claude/settings.json:309 - secret-output-guardrail.cjs under UserPromptSubmit, registered again at line 322; the same pair is in HEAD
> .claude/settings.json:313 - simplify-gate.cjs under UserPromptSubmit, registered again at line 330
> plans/backlog-archive/p-bssnrehp7e-ak-update-for-claude-code-re-adds-every.md - ak 3.0.0 does not recognise the guarded command form and appends its own unguarded entry
> commit 0368849083 - the guarded form was introduced so worktrees without .claude/hooks do not fail
> docs/platform/coexistence/spec.md, section on duplicate hooks and ownership - fgOS fixes only its own hook entries; other tools' entries are only reported
> docs/platform/packaging-distribution/spec.md:284 - outside-text scan and capture moves other tools' instruction blocks out of read-whole files (b8628b5f64, 2026-12-10, after the row was written)
> docs/platform/packaging-distribution/spec.md:328 - ancestor and global outside bytes are reported as unselectable
> packages/distribution/contracts/doctor-registry.v1.json:467 - outside-instruction-text is a warn-only pointer for units not held
> packages/distribution/rust/tests and test/ - a search for 'install order', 'either order' and 'ak install/update' found no match

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> fgOS and `ak` coexist without duplicate hooks or instruction blocks: `ak update` stops re-adding hooks and an install-order test proves both orders
> 
> 
> # Why
> 
> fgOS's side landed: doctor row `agent-hooks-not-duplicated` finds duplicate hook entries and its fix removes only fgOS's own copies; the ownership rule is in `docs/platform/coexistence/spec.md` (7c07c30ccc, b2931f3c34). Still open: `ak update --target claude-code` re-appends its hooks (two ak-owned duplicates sit in tracked `.claude/settings.json`: `secret-output-guardrail.cjs` and `simplify-gate.cjs` under UserPromptSubmit), instruction blocks are loaded twice, and no test installs fgOS and `ak` in either order.
> 
> # Done when
> 
> After `ak update` each hook is registered once per event; `fgos doctor` also reports instruction blocks loaded twice; one test installs fgOS then `ak` and `ak` then fgOS and finds no duplicate and no overwritten entry. The `ak` side is outside this repository and needs the owner or the ak maintainers.
> 
> # Notes
> 
> Plan 261205-1709-stabilize-install-and-other-projects closed on 2026-12-09 (main ba98ffe526, gate c-23790-1796780005420 green); the land door set every row in the plan's source to done, so this row carries the part of p-bssnrehp7e and p-7eb9e65b that is still open.

**Open point**

> (1) How 'after ak update each hook is registered once per event' is to be met: a fix in ak (who asks the maintainers), an fgOS change that makes its guarded command form acceptable to ak, fgOS de-duplicating ak entries (contradicts the current ownership rule), or narrowing the criterion. (2) Whether the install-order test runs the real ak or a fixture imitating its writes; with ak unfixed, a test of real behaviour would find duplicates that fgOS may not remove. (3) Whether the existing outside-instruction-text row (reports units not held) satisfies 'doctor reports instruction blocks loaded twice', including copies in global or ancestor folders that are only listed as unselectable. The installed ak version and whether a newer ak recognises the guarded form were not checked (ak --version needed approval); this does not settle points 1-3.

Source: p-432hghaagj
