# Phase 3: The host verbs

Capability: `code:implement`. Decisions: KD-D5, D11, D14, D15, D16, D25. Criteria 1, 2, 4, 12, 13, 14.

## Inputs

- The crate module of phase 1 and the pack field of phase 2.
- The wiring set of the nearest earlier verb: commit `cc265a30eb` (`fgos doc ticket`). Copy its file set.
- `apps/fgos/src/wiring/doc_ticket.rs` (`plan_facts`), `doc_check.rs` (`WorkingTree`, `changed`, the branch point), `portfolio.rs` (recorded plan status), `apps/fgos/src/pack_exec.rs`.

## Files

The footprint of row 3. This phase owns the command manifest, so it also writes the help text of the ticket changes of phase 4.

## Steps

1. `fgos doc catalog [--area <id>] [--component <id>] [--json]`: read only. Without a filter: Areas, their components and counts, then findings. With one: pages, changes by state, views and marks.
2. The component list: call the pack verb named by `componentList`, bounded at 5 s. A failure or timeout is the `partial` reason.
3. Changes: files of `planModel`, status from the record; if the record cannot be read, the rendered status, and say so. The `source` discussion of a plan is shown beside it (KD-D12).
4. `fgos doc area add|remove|move`: preview by default, `--apply` writes in the checkout the caller stands in, each file by the durable write. `--approved-by` takes an answered question or a decision of a
   settled discussion; reuse the judgement behind `fgos coding authority declare` only through its door, and if the core may not call it, accept the id's shape and let the
   reviewer check it.
5. `fgos doc stamp <view>`: write the digests of `basedOn`; refuse a section that does not exist.
6. `fgos doc impact [--change <dir>] [--diff <base>] [--json]`: exit 1 when a row is missing or nothing is declared. Without `--change`, take the change whose directory ends with the first part of
   a `<slug>/plan` branch; none or several is a refusal that asks for `--change`. When a page cannot be judged because a source is unreadable, print it and exit 0.
7. Routes, manifest, help, and read or write effect of each. `catalog` and `impact` are reads that run in a head's own cage and from a linked worktree with no `.fgos/`.
8. Time `fgos doc catalog` ten times on this repository and write the numbers to `reports/catalog-time.md`. Target: median 3 s. Over it: read plan files in parallel before anything else.

## Verification

`cargo test -p fgos --test all doc_catalog`, `cargo test -p fgos --test all doc_impact`, the manifest drift tests, then `fgos coding test run --base <branch point>`.

## Rollback

Revert the phase commit; the verbs disappear with their routes.
