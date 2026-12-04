# Phase 10 result: the T8 specs say what the code is

Status: DONE_WITH_CONCERNS

## Changed (docs and one comment)

- `docs/platform/supervision/spec.md`, read against `wake.rs`, `watcher.rs`, `keeper.rs`, `queue.rs`, `land.rs`, `pending.rs` and `wiring/supervision.rs`:
  - Hold codes: added `lead-role-unavailable` (`wake.rs` near 577), and the detailed `publish-failed:<code> item=... source=[...] rule=<code>` record (the per-item `item= rule=` pairs when the door names items). The origin-month order (`supervisor.originFloor`, `config-invalid:supervisor.originFloor`) is described.
  - Dropped the stale `(planned)` marks on definitions, pace rows, `plan-vocabulary.v1.json`, the `supervision` consumer and `observe-kinds.json`. All five exist.
  - Verbs table: `supervisor queue` is bounded (`REPLY_BUDGET_BYTES` 40 000, `more`), new `supervisor footprint` row, `widen` row reworded.
  - Widen section 4.2: rewritten for the pending-widen mechanism (store under `.fgos/runtime/pending-widens/`, effective footprint, run door and land door both reading `supervisor footprint`, settled with the phase's land, `widensSettled`/`widensDropped`, new refusals, the per-machine limit as settled). Storage model and the "Footprint widened" flow updated.
  - Landing: `keepOpen` on a plan close (`land-plan-keep-open-invalid`), merged-branch deletion and its `branchDeleted`/`branchKept` answer.
  - Watcher: the unhandled-event fallback wakes only for `wake-supervisor` kinds; idle ticks run full after a status commit (`status_changed_since` is a real query in the wiring now). Keeper wake delivery and its skip reasons.
- `docs/platform/work-state/spec.md`: the Implementation line says the store is frozen as history, citing D-ADR0082 §6.
- `docs/platform/documentation/subcomponents/document-identity/spec.md`: header says the retrospective writer is built; pkm `v0.7.1` everywhere it states the current pin (history entries that say `v0.7.0` for past dates kept).
- `docs/platform/documentation/subcomponents/write-door/spec.md`: header and section 12: the pointer line exists (`core/instructions/documentation-door.md`); the dedicated skill and live templates stay planned.
- `docs/platform/distillery/spec.md`: the pointers name `core/skills/distill/` as the source and the `.agents/` copy as its projection. Ownership of the skill is unchanged (owner pick).
- `src/state/frontier.mjs`: comment no longer names `entropy.mjs`.

## Verification

- `node --test test/scripts/doc-health.test.mjs`: 12 pass, 0 fail.
- `rg -n entropy.mjs src/state/frontier.mjs`: no match.

## Concerns

- `fgos doc locate` could not be run (the sandbox needed approval for `npm run fgos:dev`). Every edit grew a unit that already carried the claim, and none created a document, but the locate step was done by reading the named specs, not by the verb.
- `core/skills/fgos-supervisor/SKILL.md` line 68 still says `publish-failed:<code>`. It is the prefix and stays true, but it omits the item and rule detail. That file is phase 6's and outside this scope, so the gap is named here.
- Phase 7's reports say the keeper-skip decision record (`:skipped:`) is proven by reading only; I described it from the code, not from a test.
- Phase 1's report says it did not prove the `a_row_routed_to_notify...` failure was pre-existing; I did not re-run it.

## Review fixes

- Admission order reads floor, priority, created, dir (`portfolio::order`).
- Widen settling: a recorded widen applies without re-checks; dropped only when its phase row is gone or the frontmatter is unreadable.
- Parked phases: admission compares with `without_parked`; `admission-plan-stale` only for a real `plan.md` edit.
- Tick fallback skips non-wake kinds; `fgos-supervisor` SKILL.md matches the publish-failed record.
