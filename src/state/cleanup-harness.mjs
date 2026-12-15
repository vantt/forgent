// cleanup-harness.mjs — whether a delivered item's merge still resolves on its target, and which blocked items
// would now pass that check. PURE reads only: this module never writes an event and never changes git state.
//
// The check is ANCESTRY (`git merge-base --is-ancestor`): it catches a force-push or history rewrite that dropped
// the commit, and does NOT catch a plain `git revert`, which leaves the original commit a provable ancestor.

import { createGitInspect, gitPortOptions } from '../git/inspect.mjs';
import path from 'node:path';
import { getDomain } from './domain-registry.mjs';
import { isCanceledStatus, resolveRoot } from './frontier.mjs';

// Shared with blockedItemsNowResolvable below (tsk-597z): the one detail
// string that means "this item never claimed a git-verifiable merge in the
// first place", not "its ancestry check now passes" -- comparing against
// the SAME constant both places write/read keeps the two in sync without
// duplicating the literal.
const NOTHING_TO_CHECK_DETAIL = 'no recorded commit to verify — nothing to check';

// The Git facts the merge checks read, through one Inspect port opened on
// first use; every unreadable fact answers "no".
function trunkGitFacts(repoRoot) {
  let port;
  const inspect = () => (port ??= createGitInspect(gitPortOptions(repoRoot)));
  const commit = (name) => {
    try {
      const oid = inspect().resolveCommit({ name });
      return typeof oid === 'string' ? oid : null;
    } catch {
      return null;
    }
  };
  return {
    commit,
    isAncestor(sha, ref) {
      const [ancestor, descendant] = [commit(sha), commit(ref)];
      if (!ancestor || !descendant) return false;
      try { return inspect().ancestry({ ancestor, descendant }).answer === 'yes'; } catch { return false; }
    },
    unmatchedCount(ref, sha) {
      const [upstream, head] = [commit(ref), commit(sha)];
      if (!upstream || !head) return null;
      try { return inspect().unmatchedCommitCount({ upstream, head }); } catch { return null; }
    },
  };
}

/**
 * Does the commit this item's merge/return landed still resolve as an
 * ancestor of the correct target ref? Prefers `branchHeadAtReturn`
 * (branch-source items), then `headAtReturn` (pull-door items), falling
 * back to the `*AtTake` pair only if return-time tracking is absent
 * (an item that was never returned through the normal path). No recorded
 * commit at all is treated as "nothing to verify" (ok: true) rather than a
 * failure — an item this module has no git provenance for was never
 * claiming a git-verifiable merge in the first place.
 *
 * ROOT-AWARE REF (tsk-1p9): a LEAF item's branch is merged into its ROOT's
 * branch (`fgw/<rootId>`), never directly into `main` — the root may still
 * be sitting unmerged for days after the leaf itself is `delivered`.
 * Checking a leaf's commit against literal `HEAD` (always `main` from
 * `repoRoot`, the main checkout) would falsely report a healthy, genuinely
 * merged leaf as "no longer reachable" — indistinguishable from an actual
 * force-push loss. When `view`/`id` are supplied and `resolveRoot(view,
 * id)` differs from `id` (a leaf), the target ref becomes `fgw/<rootId>`
 * instead — a named ref, no checkout required. A root/standalone item
 * (`view`/`id` omitted, or `resolveRoot` returns `id` itself) keeps
 * checking against `HEAD`, unchanged.
 *
 * MISSING-REF FALLBACK (tsk-577): a leaf's own root branch can be pruned
 * (startupReap's zero-ahead prune, loop.mjs) while the leaf is still
 * sitting in `cleanup`, waiting on its own gate. `git merge-base
 * --is-ancestor` against a deleted ref throws "unknown revision" the same
 * way it throws for a genuinely unreachable commit -- indistinguishable
 * without checking ref existence first. But a `fgw/<id>` branch, in this
 * codebase, is ONLY ever force-deleted in two guarded places: loop.mjs's
 * zero-ahead prune (which by definition means the branch tip was already a
 * real ancestor of `main` -- a squash merge would leave the original
 * commits permanently "ahead", never pruned), and merge.mjs's
 * cleanupMergedBranch (which deletes an item's own branch only AFTER that
 * item's own checkMergeStillResolves already passed). So a missing NAMED
 * ref is always safe to re-check against `HEAD` directly instead of
 * failing closed -- `HEAD` itself is never pruned, so this fallback only
 * ever applies to the leaf case (targetRef !== 'HEAD').
 *
 * DIAGNOSTIC HINT (tsk-3ft, tsk-2jz): when `targetRef` DOES exist but direct
 * ancestry fails, checkAncestry tries two fallbacks before reporting failure:
 * (1) checking if the commit reached HEAD directly (blind spot 2: rescue merge
 * bypassing targetRef), and (2) checking if content is equivalent via git
 * cherry-pick patch-ids (blind spot 1: clean rebase-rehash). If both fallbacks
 * fail, ancestry/content checks cannot prove the commit's work reached targetRef
 * (e.g. a rebase that also changed content via conflict resolution, or a genuine
 * force-push loss) -- this stays an intentional limitation. The `ok:false` detail
 * points at `git reflog show <targetRef>` as the next diagnostic step.
 *
 * DECOMPOSED-PARENT FALLBACK (tsk-psb): an item that went through
 * decompose-into-children never itself merges `fgw/<id>` into anything --
 * its children's own branches merge directly into the same resolved root
 * ref instead, and `work.branchHeadAtReturn` for a decomposed item only
 * ever records a sync-back merge (main into `fgw/<id>`), the wrong
 * direction for this ancestry check. So a decomposed item's own recorded
 * sha is structurally never a valid signal once it has real children --
 * unlike the ref-missing case above (sometimes right, sometimes not,
 * depending on prune timing), there is no case where trusting it first is
 * correct. When `view`/`id` are supplied and `id` has at least one item in
 * `view.work` with `parent === id`, this function never reads `id`'s own
 * sha at all -- it recurses into each child's own check instead (each
 * child resolves the SAME target ref via `resolveRoot`'s own multi-level
 * walk, so a grandchild -- a child that was itself decomposed further --
 * composes correctly with zero extra logic). `ok:true` only when every
 * child passes; the first failing child's own detail is surfaced by id, so
 * a genuine loss still names a real, checkable reason instead of an
 * inferred content match.
 */
export function checkMergeStillResolves(repoRoot, work, { view, id } = {}) {
  return mergeStillResolves(trunkGitFacts(repoRoot), work, { view, id });
}

function mergeStillResolves(git, work, { view, id } = {}) {
  if (view && id) {
    // tsk-4bh: a canceled/wontfix child never had content to merge in the
    // first place (wontfix-terminal-status-filter-consistency D1, the same
    // settled rule claim-port.mjs's own dep-readiness guard already applies
    // via isResolvedStatus) -- its recorded sha, if any, was never going to
    // become an ancestor of anything, so waiting on it here is not a real
    // check, just a permanent false failure. Filtered out BEFORE the
    // children.length===0 check below, not inside checkChildrenResolve
    // itself: a root whose non-canceled children have all been filtered
    // away this way falls through to the SAME leaf-shaped ancestry check on
    // its own recorded sha that a genuinely childless decomposed item
    // already gets below (an existing, separate limitation this item does
    // not change either way -- see the DECOMPOSED-PARENT FALLBACK doc
    // above), rather than a new code path of its own.
    const children = Object.entries(view.work ?? {}).filter(([, item]) => item.parent === id && !isCanceledStatus(item));
    if (children.length > 0) {
      const childrenResult = checkChildrenResolve(git, view, children);
      if (!childrenResult.ok) return childrenResult;
      // tsk-5j0: children resolving into THIS item's branch says nothing
      // about whether THIS item's own branch ever reached main -- only
      // matters for the true root, since a non-root decomposed node's own
      // branch is never itself merged forward (tsk-psb).
      return resolveRoot(view, id) === id
        ? checkRootBranchResolves(git, id, childrenResult, work)
        : childrenResult;
    }
  }
  // tsk-40m (docs/platform/proposals/doing-coordination-redesign.md): these top-level
  // sticky fields are only ever set by a durable work.move payload, which
  // claim time no longer writes -- the real values now live on the settle's
  // own work.attempt, folded into work.lastAttempt. Checked as a fallback,
  // never instead of, so a genuinely legacy pre-migration record (top-level
  // field set, no lastAttempt) still resolves exactly as before.
  const sha = work?.branchHeadAtReturn ?? work?.headAtReturn ?? work?.branchHeadAtTake ?? work?.headAtTake
    ?? work?.lastAttempt?.branchHeadAtReturn ?? work?.lastAttempt?.headAtReturn
    ?? work?.lastAttempt?.branchHeadAtTake ?? work?.lastAttempt?.headAtTake;
  if (!sha) {
    return { ok: true, detail: NOTHING_TO_CHECK_DETAIL };
  }
  const rootId = view && id ? resolveRoot(view, id) : id;
  const namedRef = rootId && rootId !== id ? `fgw/${rootId}` : null;

  if (namedRef && !git.commit(namedRef)) {
    return checkAncestry(git, sha, 'HEAD', `${namedRef} no longer exists (pruned)`);
  }
  return checkAncestry(git, sha, namedRef ?? 'HEAD');
}

function checkChildrenResolve(git, view, children) {
  for (const [childId, childWork] of children) {
    const result = mergeStillResolves(git, childWork, { view, id: childId });
    if (!result.ok) {
      return {
        ok: false,
        detail: `decomposed parent: child "${childId}" failed its own merge check — ${result.detail}`,
      };
    }
  }
  return {
    ok: true,
    detail: `decomposed parent: all ${children.length} child item(s) (${children.map(([childId]) => childId).join(', ')}) resolve as ancestors of their own target ref`,
  };
}

/**
 * A decomposed ROOT's own branch (`fgw/<id>`) never merges into anything
 * via the children-recursion above -- children merge directly into it, but
 * nothing checks whether `fgw/<id>` itself ever merged into `main`. Combined
 * with `childrenResult` via AND (tsk-5j0 D2): `ok:true` only when children
 * resolve AND the root's own branch also reached `main`. Diagnostic-only,
 * same posture as every other check in this file -- never auto-recovers,
 * just stops silently reporting ok when it isn't.
 *
 * MISSING-REF FALLBACK: same reasoning `checkMergeStillResolves`'s own
 * leaf-path fallback already documents above (tsk-577) -- `fgw/<id>` is
 * only ever force-deleted in the two guarded places named there, both of
 * which only run AFTER that branch's own merge already resolved. A missing
 * root ref is therefore just as safe to re-check via the item's own
 * recorded sha against HEAD as a missing leaf ref already is; before this
 * fallback existed, a root whose branch was pruned post-merge (e.g. by the
 * same zero-ahead prune that already spares leaves) reported `ok:false`
 * with no way to ever recover, even though its own recorded sha was a
 * genuine ancestor of HEAD the whole time.
 */
function checkRootBranchResolves(git, id, childrenResult, work) {
  const namedRef = `fgw/${id}`;
  const tipSha = git.commit(namedRef);
  if (!tipSha) {
    const sha = work?.branchHeadAtReturn ?? work?.headAtReturn ?? work?.branchHeadAtTake ?? work?.headAtTake
      ?? work?.lastAttempt?.branchHeadAtReturn ?? work?.lastAttempt?.headAtReturn
      ?? work?.lastAttempt?.branchHeadAtTake ?? work?.lastAttempt?.headAtTake;
    if (!sha) {
      return {
        ok: false,
        detail: `${childrenResult.detail} — but this root's own branch ${namedRef} no longer exists, so whether it ever reached HEAD cannot be confirmed`,
      };
    }
    const rootAncestry = checkAncestry(git, sha, 'HEAD', `${namedRef} no longer exists (pruned)`);
    if (!rootAncestry.ok) {
      return {
        ok: false,
        detail: `${childrenResult.detail} — but this root's own branch ${namedRef} no longer exists, and its recorded sha ${sha} is not an ancestor of HEAD either — the merge may have been force-pushed away or history rewritten`,
      };
    }
    return {
      ok: true,
      detail: `${childrenResult.detail}; root's own branch ${namedRef} no longer exists, but its recorded sha is still an ancestor of HEAD`,
    };
  }
  const rootAncestry = checkAncestry(git, tipSha, 'HEAD');
  if (!rootAncestry.ok) {
    return {
      ok: false,
      detail: `${childrenResult.detail} — but this root's own branch ${namedRef} was never merged into HEAD: ${rootAncestry.detail}`,
    };
  }
  return {
    ok: true,
    detail: `${childrenResult.detail}; root's own branch ${namedRef} is also an ancestor of HEAD`,
  };
}

function checkAncestry(git, sha, targetRef, fallbackNote) {
  if (git.isAncestor(sha, targetRef)) {
    return {
      ok: true,
      detail: fallbackNote
        ? `${fallbackNote} — fell back to HEAD, commit ${sha} is still an ancestor of HEAD`
        : `commit ${sha} is still an ancestor of ${targetRef}`,
    };
  }

  // Fallback 1: Main-ancestry fallback (resolves blind spot 2)
  if (targetRef !== 'HEAD' && git.isAncestor(sha, 'HEAD')) {
    return {
      ok: true,
      detail: fallbackNote
        ? `${fallbackNote} — fell back to HEAD, commit ${sha} resolved as an ancestor of HEAD (main-ancestry fallback)`
        : `commit ${sha} is not an ancestor of ${targetRef}, but resolved as an ancestor of HEAD (main-ancestry fallback)`,
    };
  }

  // Fallback 2: Content-equivalence fallback (resolves a CLEAN rebase-rehash):
  // no non-merge commit of `sha` lacks a patch-equivalent on the ref.
  const refsToTry = [targetRef];
  if (targetRef !== 'HEAD') {
    refsToTry.push('HEAD');
  }

  for (const ref of refsToTry) {
    if (git.unmatchedCount(ref, sha) === 0) {
      return {
        ok: true,
        detail: `commit ${sha} is not an ancestor of ${targetRef}, but its content is present on ${ref} under a different commit (content-equivalence fallback)`,
      };
    }
  }

  return {
    ok: false,
    detail: fallbackNote
      ? `${fallbackNote} — fell back to HEAD, but commit ${sha} is not an ancestor of HEAD either — the merge may have been force-pushed away or history rewritten`
      : `commit ${sha} is no longer reachable from ${targetRef} — the merge may have been force-pushed away or history rewritten. ` +
        `${targetRef} still exists — if this is unexpected, run "git reflog show ${targetRef}" to check for a manual reset that discarded this commit (tsk-3ft)`,
  };
}

/**
 * tsk-597z: report-only sweep across every currently `status: blocked`
 * item -- re-runs `checkMergeStillResolves` LIVE against each one instead
 * of trusting its stored `reason`/`detail` text: the `cleanup -> blocked` park
 * path stores the FULL human-readable diagnostic in `reason` itself
 * (possibly joined with an unrelated failure), so it can never be trusted
 * to match by content. Re-running the check is what proves whether the
 * item's own park-causing ancestry check would now pass -- an item stuck
 * `blocked` from before an unrelated fix (e.g. tsk-5j0/tsk-577) landed is
 * exactly the case this surfaces.
 *
 * Domain-conditional: a domain with no real git worktree/merge concept is not held
 * to a check that assumes one. `resolvable` excludes any item for which
 * `checkMergeStillResolves` returned the `NOTHING_TO_CHECK_DETAIL`
 * degenerate case -- that item never claimed a git-verifiable merge in the
 * first place, so reporting it as "would now unblock" would be
 * misleading; it is reported separately under `notApplicable` instead.
 *
 * Never calls `moveWork`/`recordFriction`/`addDecision` -- read-only, same as
 * `checkMergeStillResolves` itself. Never auto-transitions anything; the
 * item's own scope note (and the named risks in its description --
 * fragile trigger key, flap loop, check-then-transition TOCTOU, no
 * persistent watch daemon) rule that out for now.
 */
export function blockedItemsNowResolvable({ view, repoRoot }) {
  const resolvable = [];
  const stillBlocked = [];
  const notApplicable = [];

  for (const [id, item] of Object.entries(view.work ?? {})) {
    if (item.status !== 'blocked') continue;

    if (!getDomain(item.domain).worktreeBacked) {
      notApplicable.push({ id, reason: 'domain-not-worktree-backed' });
      continue;
    }

    const result = checkMergeStillResolves(repoRoot, item, { view, id });
    if (result.detail === NOTHING_TO_CHECK_DETAIL) {
      notApplicable.push({ id, reason: 'no-recorded-commit', detail: result.detail });
    } else if (result.ok) {
      resolvable.push({ id, detail: result.detail });
    } else {
      stillBlocked.push({ id, detail: result.detail });
    }
  }

  return { resolvable, stillBlocked, notApplicable };
}
