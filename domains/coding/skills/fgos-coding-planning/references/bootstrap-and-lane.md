# Bootstrap and lane — full mechanics

The full detail behind SKILL.md's Step 1.

## Read CONTEXT.md

Find the item's feature directory `docs/history/<feature>/`, then read
that feature's `CONTEXT.md` — the locked decisions are the only source of
truth for what this plan can assume. If a critical-patterns or
prior-learnings doc exists for this product area, read it too; a
precedent already solved beats research.

When no feature directory exists yet — most commonly an item whose
discovery verdict was `clear`, which skips `exploring` and therefore
never gets a `CONTEXT.md` — create `docs/history/<item-id>/` and write
`plan.md` (and any `RESEARCH.md` from a `fgos-researching` call) there.
The item id as `<feature>` is what lets the next session find `plan.md`
without a pointer.

## Read the lane

Read the lane `fgos-routing`'s own Orient step already decided for this
item (tiny/small/standard/high-risk/spike, plus the flag count and which
flags applied) — carried into this session as prose, never re-derived
here. Record that same count, those same flags, and the lane into
`plan.md` itself using the literal `Mode: <lane>` label (e.g. `Mode:
tiny` or `mode = **standard**`) — **never rename this recorded label to
`Lane:`**, even though this skill's own prose calls the concept "lane"
now: the direct-entry fallback below and `fgos-coding-validating`'s mode
fit read this exact literal token from `plan.md`. Above
`small`, say plainly why a smaller lane would not honestly cover the
item. This is prose in `plan.md` — never a new field on the item, never a
value `stage` takes.

## Direct-entry fallback

`fgos-coding-exploring` and `fgos-coding-validating` can both hand off
straight into this skill without going through `fgos-routing` first,
which means a lane is not guaranteed to already be sitting in this
session's context. Check, in order:

1. Does `plan.md` already record a `Mode:` line from an earlier round (a
   hand-back from `fgos-coding-validating`, or this same item re-entering
   after a mid-planning CONTEXT.md gap) — if so, that recorded lane IS the
   answer, read it, never re-derive past it.
2. Did this session's own Orient step actually hand off a lane in prose —
   if so, use it, same as always.

Only when NEITHER of those holds — nobody has ever decided a lane for
this item — read and apply `fgos-routing`'s own Mode-gate subsection
directly (point at that source instead of restating its thresholds
inline — an earlier version of this fallback did that and silently
dropped the hard-gate flag enumeration and the tiny/small tie-breaker in
the retelling). This is not the "never re-derive" red flag firing — that
rule guards against overriding a lane already decided by either check
above; this is the one case where nobody decided one yet, and this skill
is genuinely the first to see the item.
