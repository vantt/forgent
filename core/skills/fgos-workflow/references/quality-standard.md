# Quality standard of a workflow file

Open for [`fgos-workflow`](../SKILL.md) when writing, changing or judging a workflow file. The loader proves the shape
([`definition-syntax.md`](definition-syntax.md)); this is what it cannot prove.

## What a good file does

- From the file alone a stranger reaches, for every activity: the task-spec, the skill, the role, what goes in and what
  comes out. Each name resolves to a file, and it is the one the session really uses.
- `input`, `output` and `runner` state what really happens, and the route table agrees with them.
- Each milestone names its subject, its evidence and who accepts it. Each activity can be entered and produces what the
  next one needs. `closure` is reachable.
- Each `should` route carries the reason a session would need to deviate from it well.
- A `must` row names a check that exists and says why. A wish with no check is under `unenforced`.
- The workflow names its own expertise skill with `skill`, a key of a step (at the top level it is ignored). A workflow
  that only runs commands leaves out `skill` and says so in a comment.
- It states what is allowed, not one fixed order: no step list disguised as milestones.
- It is small: an activity, role or milestone nothing uses is removed.

## Where each sentence of the file belongs

Ask from the top and stop at the first yes. A sentence in the wrong place is deleted and replaced by a pointer.

| The sentence is about | Its place | In a workflow file |
|---|---|---|
| a boundary that must never be wrong: permission, an irreversible act, deterministic correctness, data safety | code | only a `must` row naming the check |
| something true for many kinds of work | general rule | remove it; do not restate it |
| the flow: order, steps, loops, branches | workflow | keep |
| what one task must produce and the standard it meets | task-spec | name the task-spec |
| how to do it well: method, experience, knowledge, judgment | skill | name the skill |
| voice and attitude | persona | name the runner or role |

There is no ranking between files. Of two sentences in the same place, the later decision wins.

## Check before you finish

Load the file without opening a case (`fgos workflow start` would start a real run): a project's own with `fgos doctor`,
whose Workflow rows name the files the loader rejects; a definition shipped by this repository with
`cargo test -p fgos-workflow`, which loads the YAML of the working tree. In this repository a domain's `compiled.json` is
then rebuilt with `node scripts/build-domain-registry.mjs`, and `node --test test/setup/packaged-definitions.test.mjs`
checks that the task-specs and agents it names exist; that test reads only `compiled.json`.
