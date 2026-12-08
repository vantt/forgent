# Phase 2: Shaper: reproduce the real refusals

Rows p-a6uqmeqbvs, p-6ock5utzfd (first step of both). Criterion 2. Read-only: the only file written is the report.

## Inputs

- `packages/session-host/contracts/head-permissions.v1.json` (personas `head`, `shaper`, `secretary`, `supervisor`).
- `packages/run-supervisor/rust/src/head_request.rs` and `tests/head_request.rs`; `packages/session-host/rust/tests/forwarder.rs`
  (`a_planner_or_shaper_raises_only_a_help_event`); `apps/fgos/tests/questions_head.rs`; `src/session-host/head-plan.mjs`.
- `plans/261130-0840-confined-heads-use-write-doors/reports/` (closing and live-check reports) and its plan: what is
  already delivered for a shaper. Backlog rows p-nnaksnxtwu (done), p-a6uqmeqbvs, p-6ock5utzfd, p-7voq66pfrn,
  p-5nma4otpmf. `docs/platform/session-host/spec.md` (shaper worktree, mail rows), `docs/platform/questions/spec.md`
  (head-socket verbs).
- Prior art: `git log -S'shaper' -- src/session-host/head-grants.mjs packages/session-host` and the executor ids the
  persona had before renames.

## Footprint

`plans/261208-1813-no-waiting-on-people/reports/shaper-refusals.md` only. No source, test or other plan is edited.

## Steps

1. For each of the four acts, run the real call as a confined shaper over its request socket, using the existing
   test harness of `head_request.rs` (no live session: the load on this machine is high and no supervisor is needed
   for the table-level proof): (a) `questions ask` in the five-part form for the shaper's own `ds-` ref, (b) a
   `session write`/`session save` of a file under `plans/discussions/<dir>/`, (c) `land --branch discussion/<dir>`
   from a worktree that carries an untracked `.fgos/installation` and again with a discussion that exists only on its
   branch, (d) `mailbox send` to `head:secretary-*` and to `head:supervisor-*`. Also `questions answer` for a
   question of its own discussion.
2. Record, per act, the argv, the frame the table routes it to, the exact refusal code and text, and whether the
   refusal names the missing grant. Quote only the answer, never splice item text into a command.
3. Subtract: list what `261130-0840` and `p-nnaksnxtwu` delivered that now passes, with the test that proves it, so
   phase 3 builds only what is missing.
4. Name the missing pieces in order and the files each needs (feeds a `fgos supervisor widen` for phase 3 if any is
   outside its footprint). If every act already passes, say so; phase 3 then only adds the one confined-shaper test
   and the visible-incident behaviour.

## Verify

The report exists, lists the four acts plus the answer act with their real answers and a "delivered / missing"
verdict each. `node scripts/plan-contract-check.mjs --plan plans/261208-1813-no-waiting-on-people` stays green.

## Rollback

Delete the report; nothing else changed.
