---
phase: 13
title: "The ticket, and the checks of the place"
status: draft
dependencies: [8, 11, 12]
---

# Phase 13: the ticket and the checks of the place

WD-D3, WD-D4, WD-D6, WD-D7; decisions D16 and D18.

## Inputs

- Discussion ds-lorujvg22u section 6; `reports/planner-261227-1650-door-trials.md` section 2.
- The locate normalizer of `packages/documentation/rust/src/knowledge/` (D2, D9), the scan (`scan.rs`), `doc_checks/` from phase 11, the ladder and
  section of phase 12.
- `protectedConfigPaths` in `packages/session-host/contracts/head-permissions.v1.json`.

## Footprint

The row of phase 13 in `plan.md`.

## Steps

1. **Ticket** (`packages/documentation/rust/src/writer_door/`): `{v, id, claim, decision, target {path, section}, from?, request?, alsoEdits, locate}`. `locate`
   is exactly the locate file that attest and handoff take, read by the same normalizer; there is no second shape. `decision` is `grow`, `move`,
   `ask`, `create` or `no-place`. `ask` and `no-place` allow no new text.
2. **`fgos doc ticket --input <file> --answer <locate answer>`** runs the moment `write` and saves the ticket when it passes, in `.fgos-doc/tickets/` at the
   checkout root. The directory gets its `.gitignore` (`*`) before anything else. The answer is the raw `fgos doc locate --json` output: the
   first 3 candidates of each part and every `missedBySearch` mention must appear in the ticket with a reason or a handling. The check cannot
   prove the answer was not edited (G4). Tickets older than 14 days are pruned by the next call.
3. **What a change is.** Compare the staged tree, the working tree or a range with its base. A new file. A new section: a heading added and
   not merely reworded. A grown place: one hunk whose added words exceed its removed words by `newTextWords`. Only documents of the locate
   corpus count, without generated files. A commit with `MERGE_HEAD` is not judged: its parts were, in their own commits.
4. **`target-matches` and `promised-edits`** join `links` (phase 11) in `fgos doc check`, as the first group of the moment `commit`.
5. **Move** (WD-D7): the new section stands at `target`, and the old place holds a link to it. A whole file moved, or a move to another
   area, is refused with the command that opens the request.
6. **New file**: `target-writable` and `new-file-admitted`. The path passes Convention, and `request` names an open backlog row, or a running plan whose
   footprint names that exact file (D18). A message never suggests a new area, a split or another document kind.
7. **Who commits.** Refusals hold for an agent session as Identity resolves it, the runner's commit for a worker included. A person's commit is
   recorded only. Test both.
8. Add `docWriterDoor` to `protectedConfigPaths`, and test that a checkout holding tickets can still be removed by both removal doors.

## Verify

```bash
cargo test -p fgos-documentation
cargo test -p fgos --test all doc_check
cargo test -p fgos-session-host
cargo test -p fgos-checkout
node scripts/run-tests.mjs test/cli/fgos-manifest.test.mjs
fgos coding authority check --diff h2-step2-core-write-door/plan
fgos coding test run --base h2-step2-core-write-door/plan
```

Every check has one case that passes and one that does not. One scene is a project that is not fgOS, with no Cargo and no `docs/platform/`.

## Rollback

Revert the commit. Tickets are ignored files and need no cleanup.
