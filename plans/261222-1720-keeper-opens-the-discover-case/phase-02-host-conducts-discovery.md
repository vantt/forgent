# Phase 2: The host conducts a discovery for an item

Parked: waits for plan 261222-1138-value-facts-intake-discover to be done, because phase 2 reads what it delivers; lifts: 261222-1138-value-facts-intake-discover

Capability: code:implement

## Inputs

- `plan.md`: the table of endings, O1, decisions 1 to 4 and 7, and the decisions it follows (`ds-jy5wi6oh3s` D2, D3, D6).
- `apps/fgos/src/wiring/workflow_start.rs`: `StartAsk`, `resolve_start`, `start`, `open_case`.
- `apps/fgos/src/wiring/workflow.rs`: `gate_case` (admit, run, settle in one process) and `close_case`.
- `domains/coding/task-specs/judge-ambiguity.md` and `core/skills/_shared/value-facts.md`, as plan `261222-1138` left them:
  they say what the judge returns.
- `packages/work-item/contracts/`: the `discussion.schema.v1` contract, for the discussion's frontmatter.
- `core/skills/fgos-shaping/SKILL.md`, "`DISCUSSION.md` shape": the short form is sections 1, 4 and the hand-off block.

## Files

`apps/fgos/src/wiring/workflow_start.rs`, `workflow.rs`, `item_discovery.rs` (new), `mod.rs`, `apps/fgos/src/main.rs`,
`apps/fgos/tests/workflow_verbs.rs`, `packages/host-runtime/contracts/command-manifest.json`,
`domains/coding/task-specs/judge-ambiguity.md`, `domains/coding/skills/fgos-coding-discovering/SKILL.md` and its generated copies
under `.agents/skills/` and `plugins/fgOS/skills/`.

## Steps

1. Add `--item <id>` to `workflow start`. It needs a guide whose runner is a `case` with input `item:init`; anything else
   is refused by name, as are an unknown item and `--item` with `--request` or `--units`. The request text is the row's
   title, Why and Done when, passed as one argument value and never through a shell.
2. Record the item on the case as the context reference `work:<id>`, so a reader can find an item's case from the ledger.
3. If a discussion already names the item in `source`, answer with it and open nothing. If an open discover case of the item
   exists: refuse with its id while a process still runs it, else continue that case. Open a new case only when none is
   open or the open one's frame is spent; close the spent one first, with the reason.
4. Run the guide's `should` activity through the existing in-process run door, read-only, inside the case. Keep the
   identity of the running process where this step and the keeper can read it; reuse the case's existing holder record, and
   add no new file unless none covers a conductor case. Say in the commit which one is used.
5. A failed run or a result with no verdict is an error: write nothing, leave the case open, exit non-zero with the reason.
6. With a verdict, look again for a discussion that names the item. If one appeared, write none and name it in the answer.
   Otherwise render the short-form `DISCUSSION.md` at the path the convention door answers, with the item in `source`: clear
   is `settled` with the decisions, the verify command and the evidence; unclear is `open` with the missing point and the
   evidence in the open list. The judge's text goes in as data. Land that one path through the land door, then set the
   status through the work-item door. For a clear verdict record effort and risk through the same fact path as
   `fgos backlog set`. Close the case.
7. In the skill, rewrite step 5 and the hard rule that points to it: an unclear verdict returns the missing point and its
   evidence to the caller, which moves the item to exploring; remove the `questions ask` and `awaiting-human` commands. Add
   that research which did not finish is returned as unfinished, with what is left, never as unclear. Say the same in the
   task spec's Output, build on the text plan `261222-1138` left, and rebuild the copies with `npm run build:skills`.
8. Describe `--item` in the command manifest. Tests, one behaviour each, with a fixture judge: clear; unclear, with no question
   asked and no park; a failure that the next start continues in the same case; a spent frame; an item that already has a
   discussion; a discussion that appears while the judge runs.

## Verify

`cargo test -p fgos --test all workflow_verbs` passes, then `fgos coding test run --base <the commit before this phase>`
shows no new red.

## Rollback

`git revert` of the phase commit.
