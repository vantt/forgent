# Phase 3: The host verbs that read: catalog and impact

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
4. Before coding step 3, time the ways to read recorded plan status in the host process and pick one that fits the target; through the relay of a caged head it took 5 to 22 s under load. Write it down.
5. `fgos doc impact [--change <dir>] [--diff <base>] [--json]`. Without `--change`, the change is the one whose files under `plans/<dir>/` the branch changed; the first part of the branch name only
   breaks a tie; still none or several is a refusal that asks for `--change`. Exit 1 when a promised page is unchanged or nothing is declared. A plan created before the date of phase 7 gets a notice and
   exit 0. When a source is unreadable or times out, print it and exit 0.
6. Move the decision index (`knowledge_views.rs`) from its own call of `fgos coding authority model` to the pack field, so that one route to the model stays.
7. Routes, manifest, help. Both verbs are reads that run in a head's own cage and from a linked worktree with no `.fgos/`.
8. Time `fgos doc catalog` ten times on this repository, recorded status included, and write the numbers to `reports/catalog-time.md`. Target: median 3 s.

## Verification

`cargo test -p fgos --test all doc_catalog`, `cargo test -p fgos --test all doc_impact`, the decision index tests, the manifest drift tests, then `fgos coding test run --base <branch point>`.

## Rollback

Revert the phase commit; the verbs disappear with their routes.
