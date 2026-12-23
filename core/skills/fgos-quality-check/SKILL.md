---
name: fgos-quality-check
user-invocable: false
description: >-
  Judge one finished product against its task-spec, with evidence for every
  criterion, and answer with a finding table. Use when a piece of work is
  checked by a session that did not make it: a diff, a plan, a discussion, a
  report, a workflow file, a task-spec, a skill or a persona.
---

# fgos-quality-check

Takes a product and the task-spec it was made under, and says whether the product meets it.

## Hard rules

- The checker did not make the product. If you made it, or wrote the reasoning behind it, do not judge it: ask the
  caller for another reader.
- Judge only. Change nothing in the product, design no replacement, and do not reopen a decision already locked: cite it.
- Every verdict on a criterion has a concrete artifact behind it: a file read (with the line), a command run (with its
  output), an existing test result, or an official document. "Should work", "likely" and "looks fine" are not evidence.
- What you could not check is reported as not checked, never as passed.
- A failure is not softened because the work already took time or must keep moving.

## Flow

1. **Criteria.** Read the task-spec: what it says under Output, Gates and Verify-template is what the product is judged
   by, together with what the request itself asked for and any contract the task-spec hands off to. With no task-spec
   (a standing file), take what the product and its request promise. Say what you judged by, and against which commit
   when the product is partly carried out already.
2. **Read** the whole product, and the sources it leans on. Take no claim on faith.
3. **Count first.** Let the machine check what can be counted: the verify commands, the product's own format checker,
   sizes, whether each named file, command and id exists. Do not judge by eye what a command answers. A command that
   cannot run, or a product with no checker, is recorded as not checked, with why.
4. **Judge** each criterion: met, not met or not checked, each with its evidence.
5. **Answer**: what you judged by, what you ran, each criterion with its verdict, then the finding table (the rows of
   `domains/coding/task-specs/review-item.md`), the overall verdict (`findings` when a `P0` or `P1` is open, else
   `pass`) and what you did not check. Write it where the caller says, else return it. A caller that asks for another
   verdict form (a validate verdict, a result claim) gets that form; the evidence rules stay.

## Severity and route

| Severity | The defect |
|---|---|
| `P0` | acting on the product does damage, or nobody can act on it at all |
| `P1` | a criterion is not met in substance, or a reader is led to do the wrong thing |
| `P2` | a real defect that misleads nobody, a miss of form included |
| `P3` | a matter of polish |

Route: `patch` when the fix is evident; `decision-needed` when someone with the authority must choose first; `defer`
when it is real but does not belong to this change.

## A workflow file, task-spec, skill or persona

Its criteria are also:

- the six questions of [Where each sentence of the file
  belongs](../fgos-workflow/references/quality-standard.md#where-each-sentence-of-the-file-belongs): a sentence in the
  wrong place, or said twice, is a finding;
- for a workflow file, the rest of [the quality standard](../fgos-workflow/references/quality-standard.md);
- for a skill: `SKILL.md` stays about 10 KB or less, or says why it cannot; each file under `references/` has a line
  in `SKILL.md` that says when to open it; prohibitions and boundaries are in `SKILL.md` itself.
