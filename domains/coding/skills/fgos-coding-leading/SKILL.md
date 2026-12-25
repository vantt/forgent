---
name: fgos-coding-leading
user-invocable: false
description: >-
  What differs when leading coding work, on top of fgos-leading. For anyone
  leading a stage of coding: shaper, planner, lead.
---

# Leading coding work

Only what differs from leading work in general.

## What to fear

In order: data lost for good; a broken trunk that stops everyone; a contract changed while callers still use it the old
way; a second mechanism growing beside the existing one. Ugly code comes after all four.

## Smell the risk

Work that is small in lines is still heavy if it touches: locks, lock order, git and refs, a stored or signed format,
contracts and schemas, permissions and sandbox, file deletion, a process dying halfway. For these ask: **if it dies
between two steps, what is left, and who cleans it up?**

## Split into pieces

- Settle the contract first, then let its two sides work in parallel.
- Cut by ownership (component, file), not by kind of work. "One writes the code, one writes the tests for the same
  function" is two people guessing at one thing.
- Unsure of the direction: build one thin slice all the way through first, then widen.
- Replacing a mechanism: moving the callers and deleting the old path sit in the same piece, or have a clear owner.

## Evidence

- Tests must run on the very tree about to land. Green on a piece says nothing about the assembled tree.
- Bug: see it red before fixing it. Until it is reproduced you do not know you fixed it.
- Compare red with the branch point. Red that was already there is not yours, but someone must own it.
- The same test red across unrelated changes is a flaky test, not this change's fault.
- Green got by loosening a test, adding a skip flag or a test-only branch is not green.
- A strange result on a shared build: suspect a stale build before the code.
- Large test runs share seats on a machine and queue behind one another. Count the seats before adding a worker: a
  piece runs its own narrow tests, and the large suite runs once on the merged tree.

## People

- Writing to a clear plan: a cheap model. Finding its own way, concurrency, locks, recovery after failure: a strong one.
- A reviewer is sent **to find how to break it**, not to confirm it is fine. For the risk group above, add a red team
  from another provider.
- Ask a reviewer three things: which caller was missed, which error is swallowed, which test stays green with the fix
  deleted.

## Familiar traps

- The work has long been on main while its backlog row is still open. Check before doing it.
- The backlog row names one place while the same fault sits in three others.
- Fixing the symptom where it surfaces instead of where it starts.
- Renaming something already written to disk or sent to another machine: the old form must still be readable.
- Adding scope while you are there. Record it as other work.

## When to stop and escalate

When the right fix needs a new contract or component, touches something locked, or the plan turns out to rest on a wrong
belief about the code. Escalating early with evidence is far cheaper than patching to get by.
