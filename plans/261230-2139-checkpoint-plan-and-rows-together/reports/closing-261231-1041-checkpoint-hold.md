# Closing report: a checkpoint lands a done plan and its rows together

Delivered: when the load skips a file of a finished plan, `fgos backlog checkpoint` holds that plan and the rows it closes back together, names them in the
warnings, and lands the rest. It landed on main as `6d7af8e574` on 2026-12-31. The installed release does not carry it yet.

## Criteria

| # | mark | result | evidence |
|---|---|---|---|
| 1 | core | met | [red-before-fix.md](red-before-fix.md) and `red-run.log`: 14 new tests red on the unchanged code, both triggers with the recorded refusal; green after the change |
| 2 | core | met | the same 14 tests in `apps/fgos/tests/backlog_checkpoint.rs`, each scene with the generator's index and with the store's index |
| 3 | core | met | `git diff b5b76c8c7c -- apps/fgos/src/wiring/portfolio.rs` is empty; `portfolio_check` 20 passed |
| 4 | core, live-proof: supervisor | follow-up | `p-umv766do55`, due 2027-01-08 12:00 +07 |

The due instant assumes the release is activated by about 2027-01-01; if it is later, it moves to 7 days after the activation.

## Proof before the land

`fgos coding verify --base main` passed on commit `23ed7d9dcf` (tree `a03a466a8e`): plan-contract, authority, fmt, citations and tests, no red, in 26 minutes.
Main had moved since by plan, discussion and backlog files only.

## Findings

| finding | disposition |
|---|---|
| Reviewer F1: the spec paragraph was edited without the documentation door, which the worker's sandbox refused | accepted: the lead ran `fgos doc locate` and `fgos doc check` (exit 0). An edit inside an existing section needs no ticket. The check recorded one advisory, that a search for the new text returns other specs first; the text stays, because that paragraph already states the hold |

The red-team reader and both plan checks reported no finding.

## What the reproduction added

With the index rendered from the store there was no refusal at all: the row landed `done` under a plan that still read `running`, and no warning said so. The
hold covers that path too.

## How it differed from the plan

- A plan held for a row that does not resolve cannot be built with the generator's index, which refuses such a checkout. That variant uses a `blocked` row.
- Main was merged into the plan branch after the phase, not before, so the long test run was made once, on the tree that landed.
- The separate gate of the phase case was skipped: the verify of the plan branch ran the same command on the same content.
- The plan branch was not pushed before the land: `fgos plan-branch-push` reads the directory the session was started in, here the main checkout.

## Not checked

Code-graph impact: GitNexus is registered, but its tool was in none of the sessions. References were traced by text search.

Known and accepted by the owner (`q-zk33bir4g5`): on the recorded trigger the finished plan and its rows stay unrendered, with a warning at each checkpoint, until
the machine that rendered the plan last runs a checkpoint.
