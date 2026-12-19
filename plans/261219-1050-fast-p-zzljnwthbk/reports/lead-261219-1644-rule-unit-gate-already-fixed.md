# Closing report: the rule-unit gate refusal of p-zzljnwthbk was already fixed

Row `p-zzljnwthbk` needs no code change. Later work on main fixed both refusals before this plan started, so the plan
closes with this evidence and lands no code.

## What the row reported (2026-12-13)

Help event 39fa84bf8daca641: `fgos internal context-engine check`, called by `.githooks/pre-commit`
(`contextEngineRefusal`), answered `rule-search-unavailable` and `rule-unit-invalid` on main (the pkm wiring of that
time, "pkm 36 of 37"). In a linked worktree it answered `rule-owner-unknown` (sibling row `p-yncm5wec4t`). The gate
blocked the commit of phase 1 of plan `261213-0816-fast-lane-and-unblocking`.

## Evidence that it is fixed

1. **The search stack behind both refusals was replaced.** On 2026-12-15, `8cfcf371ee` ("rules and rows ask their
   search spaces"), `c5b776332d`, `8202520b19` and `d0326074d5` replaced the rule store's direct pkm wiring with the
   shared `fgos-semantic-search` search spaces. On 2026-12-17, `b9d448b247` changed the context engine so that a rule
   unit's owner is core, or a `components/` or `domains/` directory. That change ends the `rule-owner-unknown` half.
2. **Commits that stage rule units go through the gate and pass.** Unit commits run the repository's hooks
   (`packages/git/rust/src/driver.rs`, `Policy::HookContext` sets `core.hooksPath` to the repository's hooks; only
   pushes pass `--no-verify`). Non-merge commits on main that stage `core/instructions/*.md` since then include
   `51adfdc8fa` (2026-12-14: the very edit of `ready-plan-runs-unattended.md` that the row says was blocked; its plan
   closed `done` on 2026-12-16), `edfba37746`, `11c672ea6f`, `06ff277803`, `a28880fe14`, `c04c73dfdf`, `87120858ee`,
   `b5362f0939`, `53a4d0e31c` and `e0ed3bfa5d` (2026-12-19 14:44). No commit staging a rule unit has been reported
   refused since.
3. **The same search-space stack works in the main checkout today.** The main checkout's
   `.fgos/runtime/search-spaces/rows` and `authority` spaces were built and updated by the host on 2026-12-19 (16:33
   and 14:25). They use the same crate and model as the rules space.
4. **The gate has a named owner component.** It is `agent-context-engine`. `docs/platform/agent-context-engine/spec.md`
   is canonical for write-time checks, and section 6.2 names `.githooks/pre-commit` as the caller of its door
   (`apps/fgos/src/wiring/context_engine.rs`). The owning proof of the missing-model refusal is
   `check_with_paths_searches_those_units_and_is_refused_by_name_without_the_embedding_model` in
   `apps/fgos/tests/context_engine.rs`.

## What could not be run here

A live `fgos internal context-engine check` from this lead, and from a read-only unit
(`unit-run-1797673360368-32ba3059`), answers `rule-unit-invalid: Read-only file system (os error 30)` on
`.fgos/runtime/search-spaces/rules`. That answer comes from the confinement of both callers: neither may write that
store. It is not the bug. A real commit's hook runs unconfined and creates the store. No commit has been made in the
main checkout itself since the fix, because main only takes landed commits (fast-forward pulls). The main-checkout
case therefore rests on items 1 and 3, not on a commit made there.

## Criteria

| Criterion | Result |
|---|---|
| 1 [core] commit staging core/instructions/*.md passes on main and in a linked worktree; named owner | Met by evidence 2 to 4. No code change. |
| 2 [core] pre-land verification passes before land | No code changed. The branch carries this report only, so there is nothing for the coding test run to select. |
