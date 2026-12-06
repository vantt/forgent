# Phase 2: The planner claim writes a backlog row

Capability: `code:implement`.

## Inputs

- `plans/261205-2203-planner-binds-to-backlog-row/plan.md` (criterion 3, the phase 1/2 interface)
- `apps/fgos/src/wiring/supervision.rs` `claim_planner` (argv parse, `publish_edit` call, refusal mapping)
- `apps/fgos/src/main.rs` (the `internal claim-planner` dispatch and its comment)
- `packages/supervision/rust/src/portfolio.rs` `PlannerClaim`, `planner_claim`, `claimed_discussion_text`
- `packages/supervision/rust/tests/portfolio.rs`, `apps/fgos/tests/supervision_verbs.rs` (owning proofs)
- `packages/portfolio/contracts/backlog-item.schema.v1.json` (row statuses; extra keys allowed)

## Files it may write

`packages/supervision/rust/src/portfolio.rs`, `packages/supervision/rust/tests/portfolio.rs`,
`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/src/main.rs`, `apps/fgos/tests/supervision_verbs.rs`.

## Steps

1. In `portfolio.rs`, declare the planner's inputs once, as data: `PLANNER_INPUTS`, one entry per artifact with its
   ready status and any section it needs (discussion: `settled`, refusal `discussion-not-settled`; backlog row:
   `proposed` plus a `Done when` heading (any level; real rows use `# Done when`), refusal `row-not-ready`). Make the claimed-text writer take the entry
   instead of hard-coding `status: settled`: one writer `claimed_planner_text(text, planner, machine, input)` for both
   artifacts. No other function checks a planner input's readiness; the table is what plan 261205-1429 later moves
   into a `workflowFor` route row, so keep it a plain table, not per-artifact code paths. `planner_claim` reads only `host` and `planner`, so it serves both as is; rename its private
   frontmatter reader to an item-neutral name and its refusal `discussion-frontmatter-missing` stays for a discussion
   and reads `row-frontmatter-missing` for a row. Move every caller (`claimed_discussion_text` callers in
   `packages/supervision/rust/tests/discussion_source.rs` included, read-only for this phase: if it calls the old name,
   keep `claimed_discussion_text` as the discussion-kind call of the one writer rather than editing that file).
2. In `claim_planner`, accept exactly one of `--discussion <dir>` and `--row <id>`; `--row` must match
   `^p-[a-z2-7]{10}$` (else `claim-usage`) and resolves to the one `plans/backlog/<id>-*.md` in the main checkout
   (none `row-not-found`, more than one `claim-usage`). The `publish_edit` call, lock budget and lost-race reading are
   shared; only the path and the ready status differ.
3. Update the `main.rs` comment for the new argv form.
4. Tests (extend the owning files): a proposed row is claimed with every other byte kept; `in-flight`, `done`,
   `parked`, `dropped` rows and a `proposed` row without a `Done when` heading are refused `row-not-ready`; a held row answers `held-other-machine:<host>` /
   `held-claimed:<planner>` / `ours` as a discussion does; the CLI case in `supervision_verbs.rs` drives
   `internal claim-planner --row` against a fixture repo the way the existing `--discussion` case does.

## Verify

`cargo test -p fgos-supervision --test portfolio` and `cargo test -p fgos --test supervision_verbs` pass (crate names as
`Cargo.toml` spells them; read them first), and `cargo test -p fgos-supervision` stays green.

## Rollback

Revert this phase's commit; the `--discussion` form is unchanged throughout.
