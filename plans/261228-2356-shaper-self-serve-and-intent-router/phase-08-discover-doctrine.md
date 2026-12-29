# Phase 8: Discover knows when it is sure enough

Capability: `code:implement`. Decisions: D16, D17. Criterion: 9, discover's part.

## Inputs
- §6.5. `domains/coding/skills/fgos-coding-discovering/SKILL.md`, `domains/coding/task-specs/judge-ambiguity.md`.
- `docs/knowledge/vi-t-verify-cho-m-t-item-thay-i-skill-prose/write-verify-for-a-skill-prose-change.md`.

## Files
As the phase table. The result shape does not change: the host's reader (`item_discovery.rs`) is not touched.

## Steps
1. Step 4 of the skill, before the verdict, in this order: write down outcome, done-criteria and approach, and count every guessed part as
   a doubt; judge difficulty and risk; argue against the own conclusion and look up what can be looked up; a choice only the owner can make
   is `unclear` even with full technical evidence.
2. High risk is no doubt by itself. It asks for more proof: a safe way and a way back that was checked, with its evidence. Without them it is
   a doubt.
3. `unclear` names the exact question to ask, so the shaper can ask it at once: in `missing`.
4. Move the risk judgment before the verdict; today it comes after. `size`, `rigor`, `kind` are still judged only for `clear`.
5. The same in the task-spec: a `clear` with high `rigor` has the safe way and the way back in `evidence`.
6. Say it once: replace sentences, do not add a second list. `npm run build:skills`.

## Verify
`npm run build:skills` leaves nothing to commit on a second run; `node --test test/skills/`; `cargo test -p fgos item_discovery`. A reviewer who did not
write it answers from the skill alone: a high-risk item with a proven way back (clear), the same without (unclear), an owner's choice with
full evidence (unclear), an easy item with one guess (unclear).

## Rollback
Revert and rebuild the skills.
