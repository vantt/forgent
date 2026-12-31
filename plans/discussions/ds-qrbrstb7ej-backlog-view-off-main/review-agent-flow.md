# Holistic review: the working agent's side

2026-12-31. Reviewer: a fresh Fable agent, read-only, on the owner's ask for less bureaucracy and a smooth flow. Summary and dispositions by the shaper.

## Verdict

Sound for what it targets, not enough for the owner's purpose alone. It removes the checkpoint step and the second writer. Most of the waiting sits elsewhere: other roles, owner approvals, the fast-lane grant, the request door.

| Journey | Today | New |
|---|---|---|
| Small job, fast lane | 12 calls, 2 role waits | 11 calls, 2 role waits |
| Shaped topic | about 35 calls, 6 to 10 lands, 4 role waits, 2 owner approvals | about 29 calls, 3 to 4 lands, 4 role waits, 2 owner approvals |
| One sentence of a row | a commit on main, under its lock | one store write |
| Bug found midway | the other machine waits for a render to read it | readable there in about 1 s; who picks it up is unchanged |

Of the 89 land refusals listed (2026-12-24 to 12-31, 254 attempts, 157 landed): 6 clearly removed, up to 39 possibly reduced.

## Dispositions

| Finding | Disposition |
|---|---|
| The plan check requires a `lead` line in a running plan (`domains/coding/rust/src/plan/rules.rs:503`), so step 0 alone would fail every running plan | accepted, rechecked: the check reads the store in step 0 |
| The planner has no worktree or branch, so "ask on the branch" does not exist for it | accepted, rechecked in the permission table: the planner keeps its draft land here; its own worktree is a separate item |
| The approval check does not look at the approved commit | accepted, rechecked: record approved and landed commit; a sync of main does not void the approval; a changed outcome or criterion still asks again |
| A discussion not yet landed is invisible to the other machine | accepted: status, source link and claim are recorded at creation |
| An atomic close refused over one row sends the lead away | accepted: the refusal names the row and the lead settles it in one call; `source` and `keepOpen` are read at origin's tip |
| Nobody notices a print that stopped | accepted: the existing doctor pointer row shows its age; no agent is asked to watch |
| A store write timed out | accepted: retry once with the same `--key`; appending a note takes no base |
| Closing report after `done` | accepted: it lands with the last delivery |
| Any head can rewrite any row's text | accepted: the event keeps the previous text; no new gate |
| Old and new writer of row text at once | accepted: `plans/backlog/*` leaves the write cages in the same change |
| The keeper alone should write the final status line | rejected: D4 has the author land it with the text; nothing decides from the file, so a failed store write after the land is only retried |

## Met by the shaper on the same day

A `session save` whose client was cut kept the head's only request slot; every later save answered `busy` with no detail. One verb at a time per head, no queue (`packages/run-supervisor/rust/src/head_request.rs:2068`).

## Separate items

A head starting the fast lane for its own row; a queue and a reason in the request door; `reply-too-large` (66 records) and the questions hook (55); a planner worktree; one owner approval instead of two; `plan-branch-push` inside `land`.
