---
name: fgos-authoring
user-invocable: false
description: >-
  Author or change a piece of fgOS work: a workflow, task-spec, skill or persona, in any domain. Use when
  someone asks for a new kind of work, a new step, check or role, or when one of these files is rewritten.
  Examples: "add a workflow for releases", "this team needs its own review step", "where does this rule go".
---

# fgos-authoring

The rules are not here. They are in
[`quality-standard.md`](../fgos-workflow/references/quality-standard.md) (what a good file does, where each sentence
belongs) and [`definition-syntax.md`](../fgos-workflow/references/definition-syntax.md) (keys and refusals). This is
the order of questions that keeps a new piece small. Answer them with the person asking, from a real case of the work.

1. **What does this work fear?** Name the failures that would hurt, worst first. A step, seat or fence that answers
   none of them is not added.
2. **What is the evidence?** For each fear, what a stranger could look at to see it did not happen. That is a
   milestone's evidence or a task-spec's output; "was done" is not evidence.
3. **Which fence is really needed?** A `must` row only where a check exists and the harm cannot be undone. Everything
   else is a `should` route with its reason, or nothing.
4. **Where does each sentence go?** Ask the standard's questions from the top and stop at the first yes. A sentence
   already said elsewhere is pointed to, never repeated.
5. **Can something that exists carry it?** An activity, task-spec, skill or persona to extend or reuse comes before a
   new one. A new file needs a user: nothing is written ahead of the workflow that names it.
6. **Prove it.** `fgos workflow compile --check` accepts every name and reaches every closure milestone, then
   `fgos workflow show <id>` reads as a stranger would need it. Then run it once on a real piece of work.
