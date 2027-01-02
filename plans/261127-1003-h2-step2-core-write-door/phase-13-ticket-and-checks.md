---
phase: 13
title: "The ticket, and the checks before writing"
status: draft
dependencies: [8, 11, 12]
---

# Phase 13: the ticket and the checks before writing

WD-D3, WD-D4; decisions D16, D18, D19. The commit side is phase 16.

## Inputs

- Discussion ds-lorujvg22u section 6; `reports/planner-261227-1650-door-trials.md` section 2.
- The locate normalizer of `packages/documentation/rust/src/knowledge/` (D2, D9), the scan (`scan.rs`), the ladder and section of phase 12.

## Footprint

The row of phase 13 in `plan.md`.

## Steps

1. **Ticket** (`packages/documentation/rust/src/writer_door/`): `{v, id, claim, decision, intended, target {path, section}, from?, request?, alsoEdits,
   locate}`. `locate` is exactly the locate file that attest and handoff take, read by the same normalizer; there is no second shape. `decision` is
   `grow`, `move`, `ask`, `create` or `no-place`. `ask` and `no-place` allow no new text.
2. **The place meant before the search** (D19). `fgos doc locate --intend <path>[#<section>]` (or `--intend none`) puts the writer's first idea in the
   answer and in the locate record, and the ticket copies it from the answer. Criterion 23 compares it with `target`. A ticket whose answer has
   none, or says `none`, is accepted and counted apart, never as a changed place.
3. **`fgos doc ticket --input <file> --answer <locate answer>`** runs the moment `write` and saves the ticket when it passes, in `.fgos-doc/tickets/` at the
   checkout root. The directory gets its `.gitignore` (`*`) before anything else. Tickets older than 14 days are pruned by the next call.
4. **The four checks of `write`**, each with one case that passes and one that does not:
   - `search-complete`: the answer was `ready` and not partial. A failure is only written on the ticket, with `staleDocuments`.
   - `candidates-reviewed`: the first 3 candidates of each part and every `missedBySearch` mention are in the ticket with a reason or a handling.
     The check cannot prove the answer was not edited (G4).
   - `target-writable`: the place is in force, not generated and not history.
   - `new-file-admitted`: the path passes Convention, and `request` names an open backlog row, or a running plan whose footprint names that exact file
     (D18). A message never suggests a new area, a split or another document kind.
5. **No request to name.** A writer that needs a new file and has neither saves the ticket with `decision: ask`, writes no file and reports it to its
   lead or head, who opens the row or answers no. The refusal says this.
6. **Removing a checkout.** `work_remove` keeps ignored files and git's door then refuses, so it would refuse every checkout with a ticket. It
   removes `.fgos-doc/` of that one checkout first: the directory is fgOS's own scratch, and the work is delivered by then. Any other ignored file
   still refuses. `fgos worktree remove` does the same before it judges ignored files (`packages/execution/checkout/src/remove.rs`). Test both.

## Verify

```bash
cargo test -p fgos-documentation
cargo test -p fgos --test all doc_ticket
cargo test -p fgos --test all doc_locate
cargo test -p fgos-checkout
node scripts/run-tests.mjs test/cli/fgos-manifest.test.mjs
fgos coding authority check --diff h2-step2-core-write-door/plan
fgos coding test run --base h2-step2-core-write-door/plan
```

One scene is a project that is not fgOS, with no Cargo and no `docs/platform/`.

## Rollback

Revert the commit. Tickets are ignored files and need no cleanup.
