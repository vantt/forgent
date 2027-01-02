---
phase: 16
title: "The checks of the place at commit"
status: draft
dependencies: [13]
---

# Phase 16: the checks of the place at commit

WD-D3, WD-D6, WD-D7; decisions D20 and D21.

## Inputs

- Phase 13's ticket; `doc_checks/` from phase 11; discussion ds-lorujvg22u section 6.
- `scoped_commit` in `packages/git/rust/src/scoped_commit.rs` and the hook call in `driver.rs`: both agent routes commit through them.
- `commit_unit_work_pinned` in `packages/execution/engine/src/unit_run/git_port.rs` (the runner); `save_commit` in
  `packages/run-supervisor/rust/src/head_request.rs` and `apps/fgos/src/wiring/session_write_publish.rs` (`session save`).
- `packages/identity/rust/src/resolve.rs`: Identity answers a session from the environment, else a process id; it has no answer "person".

## Footprint

The row of phase 16 in `plan.md`.

## Steps

1. **What a change is.** Compare the staged tree, the working tree or a range with its base. A new file. A new section: a heading added and
   not merely reworded. A grown place: one hunk whose added words exceed its removed words by `newTextWords`. Only documents of the locate
   corpus count, without generated files.
2. **Which ticket judges which change.** A ticket names one new file or one new heading.
   - A new file needs the ticket whose `target.path` is that file. From its first commit until it is on the default branch, its further sections
     need no ticket: another phase adds them in another worktree, where the ticket is not.
   - A new section in a file of the default branch needs a ticket for that file and heading, which also covers new headings below it. Once the
     heading is in `HEAD` it is no longer new, so a ticket is used up by itself and nothing marks it.
   - A ticket whose target is not in the commit is not looked at.
3. **`target-matches` and `promised-edits`** join `links` as the first group of the moment `commit`. A promised edit counts when it is staged or
   already on the branch since it left the default branch. Otherwise the refusal says: commit that edit first, or together.
4. **Move** (WD-D7): the new section stands at `target`, and the old place holds a link to it. A whole file moved, or a move to another area, is
   refused with the command that opens the request, unless a running plan's footprint names both the old and the new path (D18).
5. **Merges.** With `MERGE_HEAD`, the link and header rules still run, as today; the checks that need a ticket do not.
6. **Whose commit it is** (D20). The Git driver is told the name of the agent it commits for (`GitDriver`, beside its other settings, so no
   signature of the commit door changes) and passes it to the hook as `FGOS_COMMIT_FOR`, also when `checkout_commit_failure` runs a refused hook
   again: without it the second run would pass and the worker would lose its repair round. The
   runner gives the unit run, `session save` the writer id it already gets. The check treats a commit as an agent's when that name is set, or when Identity
   answers a session from the environment. Everything else is a person's: the checks that need a
   ticket or search are recorded, not refused, and the link and header rules refuse a person too, as today. Test the second run of the hook, and four routes: the runner started from a
   shell with no session id, `session save`, `git commit` inside an agent session, and `git commit` by a person.
7. **The message stands alone**: at most 20 lines and 2,000 characters, with the exact `fgos doc locate`, `fgos doc ticket` and `fgos doc check`
   lines. An agent in an older branch has not read the new procedure, and the runner returns only that much to a worker.

## Verify

```bash
cargo test -p fgos-documentation
cargo test -p fgos --test all doc_check
cargo test -p fgos-git
cargo test -p fgos-run-supervisor
cargo test -p fgos-execution-engine --test unit_run
fgos coding authority check --diff h2-step2-core-write-door/plan
fgos coding test run --base h2-step2-core-write-door/plan
```

Every check has one case that passes and one that does not, and each rule of step 2 has its own case.

## Rollback

Revert the commit. No hook calls the checks before phase 14.
