# Phase 2: The host conducts a discovery for an item

Capability: code:implement

## Inputs

- `plan.md`, Decisions 1, 2, 7 and 8; the current state's note on who writes the facts.
- `apps/fgos/src/wiring/workflow_start.rs`: `StartAsk`, `resolve_start`, `start`, `open_case`.
- `apps/fgos/src/wiring/workflow.rs`: `gate_case` (admit, run, settle in one process) and `close_case`.
- `domains/coding/task-specs/judge-ambiguity.md` and `core/skills/_shared/value-facts.md`, as plan `261222-1138` left them:
  they say what the judge returns.
- `packages/work-item/contracts/`: the `discussion.schema.v1` contract, for the discussion's frontmatter.
- `core/skills/fgos-shaping/SKILL.md`, "`DISCUSSION.md` shape": the short form is sections 1, 4 and the hand-off block.

## Files

`apps/fgos/src/wiring/workflow_start.rs`, `workflow.rs`, `item_discovery.rs` (new), `mod.rs`, `apps/fgos/src/main.rs`,
`apps/fgos/tests/workflow_verbs.rs`, `packages/host-runtime/contracts/command-manifest.json`,
`domains/coding/task-specs/judge-ambiguity.md`.

## Steps

1. Add `--item <id>` to `workflow start`. It needs a guide whose runner is a `case` with input `item:init`; anything else
   is refused by name, as are an unknown item and `--item` with `--request` or `--units`. The request text is the row's
   title, Why and Done when, passed as one argument value and never through a shell.
2. Record the item on the case as the context reference `work:<id>`, so a reader can find an item's case from the ledger.
3. If a discussion already names the item in `source`, answer with it and open nothing. If an open discover case of the
   item exists, refuse with its id while its process lives; when the process is proven dead, close that case and go on.
4. Run the guide's `should` activity through the existing in-process run door, read-only, inside the case. Keep the
   process identity where step 3 and the keeper can read it; reuse the case's existing holder record, and add no new file
   unless none covers a conductor case. Say in the commit which one is used.
5. Read the verdict from the settled result. With no verdict or a failed run: close the case with the reason, write
   nothing, exit non-zero.
6. Look again, right before writing, for a discussion that names the item. If one appeared, write none, name it in the
   answer, and go to step 7. Otherwise render the short-form `DISCUSSION.md` at the path the convention door answers for kind `discussion`, with the item in
   `source`. Clear: `settled`, the decisions, the verify command and the evidence. Unclear: `open`, with the judge's
   question and evidence in the open list, for the shaper; ask no owner question and do not park the item. The judge's text goes in as data. Land that one path through the existing land door, then
   set the discussion's status through the work-item door; never set it before the file is on the trunk.
7. For a clear verdict, record effort and risk with their evidence through the same fact path as `fgos backlog set`. Then
   close the case.
8. Describe `--item` in the command manifest and correct the task spec's Output section: in
   an item's case the host writes the outcome, and an unclear verdict goes to the shaper with no question asked. Tests, one behaviour each, with a
   fixture judge: clear, unclear, no verdict, a second run for the same item, a discussion that
   appears while the judge runs, a dead process's open case.

## Verify

`cargo test -p fgos --test all workflow_verbs` passes, then `fgos coding test run --base <the commit before this phase>`
shows no new red.

## Rollback

`git revert` of the phase commit.
