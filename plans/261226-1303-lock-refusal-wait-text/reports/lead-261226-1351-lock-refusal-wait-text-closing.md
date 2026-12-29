# Closing report: the lock-refusal text says which tickets send mail

Status: done. Landed on main as `80bc6cc41b` on 2026-12-28 (ticket `c-39840-1798427598994`), from commit `6b446f55d2`.

## What changed

"Lock refusals" in `core/skills/_shared/head-doors.md` and its two rendered copies now says that a `land` ticket mails the head
when it settles, so the head may end its turn, and that a busy `session write` or `questions answer` ticket sends no mail, so
the head keeps `fgos ticket wait <id>` running on it.

The plan was written for `fgos request result <id> --wait 110`. While it was parked, `c269173cd8` removed that command and added
`fgos ticket wait`. The owner asked on 2026-12-28 for a redo in which the new code wins, so the first draft was dropped.

## Evidence

| Criterion | State | Evidence |
|---|---|---|
| 1 [core] | met in intent; its literal command no longer exists | main's text already gives `fgos ticket wait <id>`; `git grep -e "--wait 50" -- core domains` prints nothing |
| 2 [core] | met | `run_ticket` (`head_relay.rs`) mails; `wait_busy` (`head_request.rs`) does not; checked by the lead and the reviewer |
| 3 [core] | copies met; verification met by another command | `npm run build:skills` in a scratch clone changed only the two copies; see below |

Review: `unit-run-1798425313346-30a97d14`, model `gpt-6.1-sol`, pass, no finding, still a fast job.

Verification on `6b446f55d2`: `fgos release check` (ticket `c-36165-1798425378072`, 36m48s) answered `green` and `noNewRed`, both
true, for the Node tests, the Rust tests, authority and format. The plan, authority, format and citation checks of the `land`
moment also passed one by one in the scratch clone.

## Deviations

- `fgos coding verify`, the prescribed command, never ran its checks. It refuses the plan worktree (`verify-tree-dirty`, the
  `.fgos/installation` link) and a fresh worktree (no `.fgos`). Row `p-uz6qr4c36r`.
- The affected tests could not run in the sandbox (`queue-unavailable`); the release check ran the full suites on the host.
- Main moved during the check. It touched no path of this branch, so the branch was not synced again. The landed merge itself was
  not tested as one tree.
- `fgos plan-branch-push` refuses a head that runs from the main checkout, so the plan branch was never pushed. The land made that moot.
- The sentences were checked against the code, not against a real busy lock.

## Left open

- `docs/platform/run-supervisor/spec.md` says `questions answer` is not retried on a busy lock; the code and
  `head-request.v1.json` say it is. Outside this footprint, not edited.
- fg-server runs a release built from `6001416818`, not the rc.54 the owner's answers named, and it includes the Store. Reported
  to the owner in chat; not this plan's to fix.

## Lesson

Text that names a command goes stale while its plan is parked. Read the command in the code again before landing.
