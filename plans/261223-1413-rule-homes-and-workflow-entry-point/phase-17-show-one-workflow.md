# Phase 17: An agent reads one workflow with one command

Capability: code:implement

## Inputs

- Decision 9 of `plan.md`; the compiled form of phase 16.
- `apps/fgos/src/routing.rs` (`route_of`: a verb with no row stays local); the command manifest and routes in `packages/host-runtime/contracts/`.
- Texts that send a reader to a YAML path: `fgos-advise` (SKILL and `request-kinds-and-routes.md`), `fgos-group-thinking`, `fgos-routing`,
  `fgos-workflow`.

## Files it may write

The footprint of phase 17 in `plan.md`.

## Steps

1. `fgos workflow show <id> [--json]`, read-only: the one workflow in force, never the others. Text is compact and complete: purpose, input and output,
   each activity with its role, skills, task-spec, entry, produces, effects and proof, the decisions with their reasons, the musts, closure, and the route rows
   that lead to it and leave it. It says whether the definition is the project's or the release's, and warns when its source was edited and not compiled.
   An unknown id is refused with the known ids.
2. No permission row, for `show` or `compile`. A verb without a row runs in the head's own sandbox and prints its text; a row would send the call through
   the run supervisor, which always adds `--json`. Prove it from a head session. A head cannot write the main checkout's file; a unit compiles in its
   worktree and the result lands like any file.
3. Check from inside a confined unit seat whether `show` answers, and whether `compile --loosened-by` can read the question store. If it does not, the brief of a unit that is told to follow a workflow carries the output of
   `show`; write which one holds in the commit body and in `fgos-workflow`.
4. Texts: whoever **follows** a workflow runs `fgos workflow show <id>`; whoever **changes** one edits the YAML and compiles it. No skill, persona or opening
   sends a follower to a YAML path or to `compiled.json`. A comment in a shipped YAML that a follower needs moves into a field (`purpose` or `reason`).
5. Tests: one command test over the use case; one that the text of a sample workflow holds every activity, decision and reason.
   Put the byte size of `show coding/deliver` and of its YAML in the commit body; the text form is not larger than the YAML.

## Verify

`cargo test -p fgos-workflow`, `cargo test -p fgos --test all workflow_verbs`,
`node --test test/cli/fgos-manifest.test.mjs test/skills/*.test.mjs`, then `fgos coding test run --base <commit before this phase>`. Green except
rendered copies. `git grep -nE 'compiled\.json|domains/[^ ]*workflows/[^ ]*yaml' -- core/skills core/agents core/instructions domains/*/skills` finds only the
text for people who change a workflow.

## Rollback

Revert the phase commit.
