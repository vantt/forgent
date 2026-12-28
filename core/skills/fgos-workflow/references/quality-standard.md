# Quality standard of a workflow file

Open for [`fgos-workflow`](../SKILL.md) when writing, changing or judging a workflow file; authoring one starts
from [`fgos-authoring`](../../fgos-authoring/SKILL.md). The loader proves the shape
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

## Where each sentence belongs

Holds for every instruction, not only for a workflow file. Each kind answers one question and has one place.

| Kind | Answers | Read by | Reaches the reader | Lives in |
|---|---|---|---|---|
| general rule (instruction unit) | what everyone must follow | every session | rendered into `AGENTS.md` | `core/instructions`, `domains/<d>/instructions` |
| worker conduct (instruction unit) | how one behaves as a worker: what to decide, what to send back | workers | the start-context composer places the units whose `when:` match into the brief | the same instruction units |
| workflow | which paths exist, which fences | the lead, the engine | the lead loads it; the engine enforces it | `workflows/` |
| task-spec | what this kind of task takes, produces and the standard it meets | the worker who does and the one who judges | the engine points to it | `task-specs/` |
| persona | where one stands, what one may decide | workers | the start-context composer places it in the brief | `agents/` |
| craft skill | how to do the work well | workers | the workflow names it; the engine points to it | `skills/` |
| lead skill | how to lead the work well | whoever leads | the leader loads it at the start | `skills/` |
| objective | what is particular to this once, and what may be written | the worker | part of the unit | the unit |
| project knowledge | facts of one project | whoever needs them | read when the work touches them; never shipped in a domain pack | the project |

For the engine: a name that does not resolve is refused. It renders the data of an assignment and points to long or
on-demand text; the start-context composer builds the brief from that block, the rules and the persona
(`docs/platform/agent-start-context/spec.md`, section 3.3). The engine adds no sentence of conduct.

To place a new sentence, ask from the top and stop at the first yes. A sentence in the wrong place is deleted and
replaced by a pointer.

1. A boundary that must never be wrong (permission, an irreversible act, deterministic correctness, data safety)?
   Code or a test; a workflow file carries only a `must` row naming the check. That a machine could check or drive a
   step is no reason to put the step in code. Before a process step goes into code, ask who will want to change it, and
   how:
   - changing it changes the product (a payment flow): code;
   - the organisation tunes its values, order or moment (which checks a verify runs, and when): a deterministic tool in
     code that reads the choice from configuration;
   - what comes next depends on the situation (marketing work, coordination, closing a piece of work): prose, in the
     places below, and the agent decides; code gives the tool and the facts in time.
2. True only of this project? Project knowledge.
3. True only this once? The objective.
4. An input or an output? The task-spec.
5. A stance or a right to decide? The persona.
6. Judgment about doing or leading well? A craft skill or a lead skill.
7. Required conduct of a worker? A worker conduct unit; of everyone, a general rule.
8. The flow (order, steps, loops, branches)? The workflow.

There is no ranking between files. Of two sentences in the same place, the later decision wins.

## Check before you finish

The engine reads only the compiled form, so an edit is in force once `fgos workflow compile` passes: it loads every
workflow and route table and writes nothing when one fails, naming each bad file (`--check` judges without writing). A
change that loosens needs the owner's `Approve`, named with `--loosened-by`. In this repository the written
`compiled.json` is committed with its source, and `node --test test/setup/packaged-definitions.test.mjs` checks that it
is in step and that the task-specs and agents it names exist.
