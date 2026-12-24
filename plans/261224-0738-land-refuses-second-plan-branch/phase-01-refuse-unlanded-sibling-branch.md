# Phase 1: Refuse a land with an unlanded sibling branch

Run frame: approved by the owner in `q-wg2qynlslh` (one case of 8 dispatches, 3 of them writing; a second case of the
same size only when the first is used up and a fix is still needed, or a change on main must be merged in).

Path moved after this plan was written: `core/skills/fgos-lead/SKILL.md` no longer exists. Its land refusal table is
`domains/coding/skills/fgos-coding-delivering/references/land-refusals.md` (footprint widened for criterion 4). The row
for `land-sibling-unlanded` goes there and its generated copies are rebuilt; `fgos-lead` is not recreated.

Capability: `code:implement`. Row: `p-z6zpggduby`. Acceptance criteria 1 to 5.

## Inputs

- `plan.md` of this directory, section Design: the settled choices.
- `packages/land/rust/src/land.rs`: `LandPorts`, `branch_attempt` (its `races` argument is 0 on the first attempt),
  `refuse_early`, `trunk_consent`, and `fetch_and_fast_forward` for how a fetch receipt is read.
- `packages/git/rust/src/remote.rs`: `advertised` (exact names only), `inspect_remote`, `fetch_refs` (it installs a
  tracking ref by compare-and-swap, so a rebased branch is taken too).
- `packages/git/rust/src/inspect.rs`: `unmatched_commit_count`, and `worktree_work` in
  `apps/fgos/src/wiring/head_relay.rs` for the same "delivered" judgement.
- `apps/fgos/src/wiring/land.rs`: `land_plan`, `running_plans`, `run_land`.
- `docs/platform/land/spec.md` sections 1 to 6.

## Footprint

- `packages/git/rust/src/remote.rs`, `packages/git/rust/tests/refs_remote.rs`, `packages/git/rust/src/inspect.rs`,
  `packages/git/rust/tests/inspect.rs`,
  `packages/git/contracts/mutation-census.v1.json` (generated)
- `packages/land/rust/src/land.rs`, `packages/land/rust/tests/land.rs`
- `apps/fgos/src/wiring/land.rs`, `apps/fgos/src/wiring/land/refusal.rs`,
  `apps/fgos/src/wiring/session_write_publish.rs`, `apps/fgos/tests/backlog_checkpoint.rs`,
  `apps/fgos/tests/supervision_verbs.rs`
- `packages/host-runtime/contracts/command-manifest.json`, `domains/coding/AGENTS.md`
- `docs/platform/land/spec.md`, `docs/platform/git/spec.md`, `core/skills/fgos-lead/SKILL.md` and its generated copies
- `changelog.d/261224-0738-land-refuses-second-plan-branch.md`

## Steps

1. Git port: add a read that lists the remote's `refs/heads/` with their tips, beside `inspect_remote`. Share the
   `ls-remote` call and line parsing with `advertised`; do not copy them. Skip a name `RefName` cannot
   parse. Also make `unmatched_commit_count` the length of a new list of the unmatched commits, with one Git call
   behind both.
2. Land crate: add one optional port to `LandPorts` that takes a branch name without `refs/heads/` and answers whether
   it serves the same work as the landing branch. Pass `None` at every other constructor: the catch-up in
   `apps/fgos/src/wiring/land.rs`, the two in `session_write_publish.rs`, and the tests.
3. Land crate: in `branch_attempt`, after `refuse_early` and before `trunk_consent`, only with the port and only when
   `races` is 0: list the remote's branches, drop the target, keep the siblings and the landing branch's own name, and
   stop when none is left. Fetch the siblings' tips into `refs/remotes/<remote>/<name>`, never the landing branch's own
   name: its tracking ref is the lease of `fgos plan-branch-push`. An own-name tip this checkout does not hold is
   unlanded, its count unknown. Any other tip: the missing commits are those unmatched against the target tip and also
   unmatched against the landing tip.
4. Refuse `land-sibling-unlanded` for the rest. The detail names each branch, its tip and its count, then the way out:
   refresh the landing branch against the target, merge the named branch into it (keep the landing branch's content
   where the other work is superseded), verify, land again. For the landing branch's own name: push it
   if the tip is an older one of its own, else fetch and take the other writer's commits in. Name no plan and no lead command in the crate.
5. Host: fill the port in `run_land` when `land_plan` answers for a branch land: a name is a sibling when `land_plan`
   gives the same plan for it. Read the running plans once. Add the code to the `conflict` category in `refusal.rs`.
6. Tests: the two crate tests and the one wiring test named in the acceptance criteria, and one case in
   `refs_remote.rs` that the listing returns every branch and its tip and no tag. Why no existing test proves them: the
   `claim-lost` tests cover the holder of the claim, never another branch.
7. Documents: `land/spec.md` (section 1 where it names what a land reads, the branch-land flow, the refusal table, two
   history entries: this check, and the removed growth guard as acceptance criterion 5 words it; section 5, which says
   what the door writes); the `land` description in `command-manifest.json`; the Remote row of
   `git/spec.md`; one row for the code in the refusal table of `core/skills/fgos-lead/SKILL.md` (merge it with
   `fgos run --sync origin/<branch>` in the plan-branch worktree after the last refresh, never rebase after that merge,
   verify, land again; after two refusals raise `coordination-help`); one sentence
   in the pre-land part of `domains/coding/AGENTS.md`: after such a merge, take the target by merge, not by rebase; the
   changelog fragment (`- Added:`).
8. Run `verify.regenerate.run` from `.fgos/config.yaml` and keep what it changed.

## Verify

While editing: `cargo check -p fgos-git -p fgos-land -p fgos --all-targets`. Then:

- `cargo test -p fgos-git refs_remote` and `cargo test -p fgos-git inspect_checkout_diffs_counts`
- `cargo test -p fgos-land`
- `cargo test -p fgos a_plan_branch_land_names_the_other_origin_branch_of_its_plan`
- `fgos coding authority check --diff <base>`
- `fgos coding test run --base <branch point>`

Pass: every command exits 0 and runs at least one test, and the first crate test fails when the check in
`branch_attempt` is taken out. The wiring test skips itself under the fgOS gate like its neighbours, so the lead runs
it on the host in the closing gate.

## Rollback

Revert the commit.
