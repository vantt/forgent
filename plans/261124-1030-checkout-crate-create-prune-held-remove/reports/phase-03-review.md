# Phase 3 review and result

Landed on main at `a7562c69be` (branch `checkout-crate-create-prune-held-remove/p03`; commits `4c10e3ec22` caller
move and deletions, `298e09fbad` review fix, `464293a89b` changelog fragment). Land gates passed with
`test/architecture.test.mjs`, `test/setup/git-mutation-census.test.mjs`, `test/workflow/unit-handoff.test.mjs`,
`test/runner/merge.test.mjs`, `test/runner/merge-land.test.mjs`, `test/scripts/run-tests.test.mjs`,
`test/runner/worktree-admin-multiprocess.test.mjs`, `test/runner/repo-locks-multiprocess.test.mjs` and
`test/runner/worktree.test.mjs`.

Deleted: `createWorktreeCheckoutSync`, `addWorktreeSync`, `addWorktree`, `withWorktreeAdmin` (`src/runner/repo-locks.mjs`)
and `pruneMissingCheckouts` (`scripts/lib/git-ports.mjs`); the door row carries no `debt` or `retiredBy`, and the job
left `NAMED_DOOR_DEBT`. Two tests retired as facts §5 lists; the three multi-process proofs moved onto `createCheckout`.
Net 15 files, +47/−167 for the move.

## Review findings and dispositions

| # | finding | disposition |
|---|---|---|
| 1 | criterion 2's literal `rg` still finds `export function createGitWorktree(` at `src/git/worktree.mjs:7`, now an uncalled wrapper (census class `uncalled-wrapper`) | rejected for this plan: the door row's own pattern `(?<!function )\bcreateGitWorktree\(` excludes the definition by design and the door guard (criterion 1) is the authority; facts §4 recorded this reading before implementation. Whether the Node binding of the Git worktree port (with its re-export `src/git/index.mjs:23` and test fixture `test/git/worktree-fixture.mjs`) should be deleted is out of scope and is carried as a follow-up in the close report |
| 2 | Land's catch-up create now waits up to 30 s for worktree-admin (was 5 s), refusal `lock-held` | accepted as the door's default (same decision as phase 2 finding 2); covered by `changelog.d/261129-1024-worktree-create-admin-wait.md` |
| 3 | stale comment in `src/runner/worktree.mjs` naming repo-locks.mjs as the lock owner | accepted; fixed in `298e09fbad` |
| 4 | addon `createCheckout` set `cwd` to the trusted main, so a Node no-base create for a linked checkout based on main HEAD | accepted; fixed in `298e09fbad`: optional `cwd` in the entry, Node passes the caller's `repoRoot` |

The lead rechecked fixes 3 and 4 in `298e09fbad` and the fragment text in `464293a89b`.
