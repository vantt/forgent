# Closing report: discovery keeps a clear verdict, and its worker gets its instructions

A discovery run no longer throws away a clear verdict because the worker restated its judgement differently, and the
worker now receives the text of its task spec and skill.

## Cause

- The worker judges `size` and `rigor`, then repeats them as effort and risk in a `value-facts:` line. The host already
  derived effort and risk from `size` and `rigor`, but refused the whole verdict when the line said otherwise.
- The prompt named the task spec and the skill by their paths in the installed release. A confined Claude worker may read
  its working directory and its own run directory only. All six runs of the two cases in the plan reported the refusal.

## Change

- The host takes effort and risk from `size` and `rigor`. The line gives only the level and the evidence, and both are
  still required. A footprint on a high-risk path still raises the risk to `high`.
- The prompt carries the text of the task spec and the skill. No read permission was widened. `coding/investigate` uses
  the same prompt, so it gains the same.
- The workflow spec and the task spec `judge-ambiguity` say so.

## Evidence

| Criterion | Evidence |
|---|---|
| 1, a clear verdict is recorded on its first run | `item_discovery` unit test `size_and_rigor_become_effort_and_risk_and_an_unclear_verdict_has_neither`, with a line that disagrees |
| 1, the worker can read its task spec and skill | `workflow_verbs` test `a_clear_verdict_lands_a_settled_discussion_records_effort_and_risk_and_closes_the_case`: its worker answers only when the prompt holds both texts |
| 2, pre-land verification | runs on the tree that carries this report, so its result cannot be written here; the evidence file is under `.fgos/runtime/coding/verify/<tree>/` of the main checkout, and the branch lands only on a pass |

No live discovery with a real Claude worker was run on the new code. The proof uses the fixture worker.

## Two red verifications, caused by trunk

Tickets `c-44937-1798888875326` (tree `422ab7d5ee`) and `c-65612-1798892604872` (head `9cdabd45ad`) ended red with no
failing test: all 2918 and all 3162 reported tests passed, and the leak guard of the Node runner reported
`.fgos/instructions/effective/rules.json` as deleted.

The cause is trunk commit `4562265662`, not this change. In a linked worktree that has no such file, inspecting the
instruction projections writes it and removes it again, and the guard sees only the removal. One test under the guard's
own recorder gives the same answer on trunk without this change, and no finding when the file is there. It is row
`p-imblotffal`.

## Review

One review by a GPT model, run `unit-run-1798888897095-c1f7e4f6`. Its recheck of the fixes,
`unit-run-1798892606722-1cd408e3`, passed with no finding.

- Blocking, accepted: the prompt told the worker to go on without a linked file it could not open, which is a new rule.
  The sentence is removed.
- Not blocking, accepted: the task spec said that any unknown word makes the run unfinished, which is no longer true of
  the line's effort and risk. It now says so.

## Deviations

- The plan was widened twice instead of once: the second time for the task spec the review named. The change is five
  files, inside the limit of six.
- The files the skill links to are still paths in the release, which a confined Claude worker cannot open.
