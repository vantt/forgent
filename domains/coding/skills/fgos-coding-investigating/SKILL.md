---
name: fgos-coding-investigating
user-invocable: false
description: >-
  Prove the cause of one bug before anything is planned or fixed: reproduce the
  failure, follow it to the point where a fix prevents it, tell a cause from a
  symptom, and know when to stop. Use when the investigate-cause task is
  dispatched, or a bug's cause must be proven. Examples: "why does this command
  fail", "find the root cause before we plan a fix".
---

# fgos-coding-investigating

The report and its verdicts are fixed by `domains/coding/task-specs/investigate-cause.md`. This is how to earn one.
You change no file of the repository; a reproduction that needs a file writes it outside the tree.

## Reproduce

- Run the smallest command or steps that show the failure the report describes, and keep the exact output. A similar
  error is not the same failure.
- Match what the reporter ran: which build or release, which configuration, which data. Code in the checkout is not
  always the code that is running.
- It does not reproduce: find what differs, and look for the trace the failure left (records, logs, state files). Do not
  conclude a cause from reading code alone.
- It fails only sometimes: count runs, and look for what differs between the runs that fail and those that pass.

## Follow it to the cause

- Walk backwards from the observed failure. Each link is something read or run: a file and line, a command and its
  output.
- Write down the competing explanations and rule each one out. Test a hypothesis by predicting what changes when one
  input changes, then change it.
- "It used to work": find the change that broke it (`git log -S'<symbol>'`, bisect).

## Cause or symptom

A cause is the point where one fix prevents the failure for every input of that kind. You are still on a symptom when
the fix you have in mind is a retry, a swallowed error or a special case for the reported value, or when you cannot say
why the bad value or state was possible at all. When you reach the cause, search for the same mistake in its siblings.

## When to stop

- `rooted`: no link from the reproduction to the cause is assumed, and you can predict what the command does once the
  cause is removed. Where several fixes are real, say what each trades away, and choose none.
- `refuted`: the behaviour is intended, or the fault is outside this repository, and the evidence says so.
- `inconclusive`: the next link needs something you do not have. Name it exactly; do not fill it with a likely story.
- Only `rooted` is a `done` claim. A `refuted` or `inconclusive` report is a `blocked` claim that still carries it.

The first plausible explanation is not a stop. Stop digging when the next "why" would not change the fix.

A fact about a library or an outside system that the repository cannot answer goes to `fgos-researching`.
