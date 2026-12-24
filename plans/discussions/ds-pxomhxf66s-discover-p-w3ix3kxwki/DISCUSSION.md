---
id: ds-pxomhxf66s
title: "Discovery: Small leftovers of the land and ticket work: old wait text in two skills, three untested refusals, one trim test gap"
status: open
source:
  - p-w3ix3kxwki
created: 2026-12-24
case: wf-run-1798079393894-cd471b17
---

# Discovery: Small leftovers of the land and ticket work: old wait text in two skills, three untested refusals, one trim test gap

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item predates the removal of gates, regeneration and the target slot pool from fgos land, so its scope needs to be narrowed or the item closed.

**Open: the missing point**

> The item's Done-when no longer matches the code, so its scope must be re-decided. Three of its four points (land-target-busy and slot release, the trim test taking slot 0 through the land's lock, refusal of regeneration edits outside declared files) concern land mechanisms that were removed. The first point is moot in the two named skill files, but the old --wait 50 text remains in core/skills/_shared/head-doors.md:17. Options: (a, recommended and default) narrow the item to updating head-doors.md to --wait 110 plus the settle mail, a one-line text change; (b) drop the whole item as superseded, leaving that line as it is.

**Evidence**

> CHANGELOG.md:283 - fgos land is a trunk transaction only: it runs no gate and no regenerate step.
> CHANGELOG.md:284 - land.gates and the config section land are removed; land.regenerate moved to verify.regenerate.
> apps/fgos/src/wiring/land.rs:8 - land runs no command; commit ed522e57c1 (2026-12-16) deleted the legacy land door.
> packages/holder-lock/contracts/lock-registry.v1.json:1 - no land-target slot row remains, and git grep finds no land-target-busy in any *.rs, *.json or core file.
> packages/distribution/rust/tests/targets.rs:108 - the pool directories are now only leftovers of the retired gate pool, listed and reaped.
> apps/fgos/src/wiring/worktree.rs:383 - the land target trim runs under the trunk merge slot, not under a target slot lock.
> core/skills/fgos-supervisor/SKILL.md:62 - no --wait text remains here, nor anywhere in core/skills/fgos-shaping/SKILL.md.
> core/skills/_shared/head-doors.md:17 - still says `fgos request result <id> --wait 50` and names no settle mail; core/skills/fgos-shaping/SKILL.md:66 sends a lock refusal to this file.
> core/skills/fgos-workflow/references/leading-a-plan.md:67 - already says at most 110 and that the runner mails when the ticket settles.

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Small leftovers of the land and ticket work: old wait text in two skills, three untested refusals, one trim test gap
> 
> 
> # Why
> 
> Deferred findings of the 2026-12-16 reviews of plan 261213-0816-land-and-run-fail-early-visible; none blocks.
> 
> # Done when
> 
> fgos-supervisor and fgos-shaping skills say --wait 110 and name the settle wake; land-target-busy and slot release after a failed attempt have a test; the trim test takes slot 0 through the land's own lock and checks release; an edit the regeneration makes outside its declared files is refused naming the regeneration.
> 
> # Notes
> 
> core/skills/fgos-supervisor/SKILL.md:62, core/skills/fgos-shaping/SKILL.md:64; dispositions in reports/lead-261216-0930-late-phase-reviews.md of that plan.

**Open point**

> The item's Done-when no longer matches the code, so its scope must be re-decided. Three of its four points (land-target-busy and slot release, the trim test taking slot 0 through the land's lock, refusal of regeneration edits outside declared files) concern land mechanisms that were removed. The first point is moot in the two named skill files, but the old --wait 50 text remains in core/skills/_shared/head-doors.md:17. Options: (a, recommended and default) narrow the item to updating head-doors.md to --wait 110 plus the settle mail, a one-line text change; (b) drop the whole item as superseded, leaving that line as it is.

Source: p-w3ix3kxwki
