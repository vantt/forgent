// iron-law-gate.mjs — the one place that turns a work item into an Iron Law
// verdict, and the one place that words the refusal. It also builds the merge
// subject the human gate door decides merge consent on, from the same one diff
// read (`mergeConsent`).
//
// The verdict is read from facts only: the item's own changed files, matched
// by the human gate door (`fgos gate risk`) against the project's
// `riskPaths.classes`; the Iron Law is required when a changed path is in a
// class with `ironLaw: true`. Never from the item's words. Every caller
// needs the same preamble first: which branch to diff against, the item's own
// changed-file list, and the refusal text, so it lives here once (tsk-49i D1).
//
// Deliberately NOT part of the gate: whether the caller acknowledged the law
// (`--acknowledge-iron-law`), and whether the item is even runner-sourced.
// Both are the calling verb's own policy — this module only answers "does
// this item's own diff trip the law, and what does refusing it say".
import { changedDiff } from './merge.mjs';
import { branchNameFor, branchExists, inspectGit } from './worktree.mjs';
import { resolveRoot } from '../state/frontier.mjs';
import { gateRisk, gateMergeConsent } from '../native/human-gate-door.mjs';

/**
 * Resolve the `changedFiles` options that scope an item's diff to ITS OWN
 * work rather than its whole lineage (tsk-4voj-iron-law-leaf-scope D1).
 *
 * - `trunk` given explicitly — diff against that branch. `null`/omitted with
 *   no `view` means the caller has no nested target: diff against the repo
 *   trunk, `changedFiles`' own default.
 * - `view` given — walk the item's lineage to its resolved root and diff
 *   against `fgw/<root>` when that branch exists. A resolved root without
 *   its own branch (e.g. a milestone root still at stage `clarify`, never
 *   itself taken) has no ref to diff against, so fall back to the default
 *   rather than crashing on an unknown revision.
 */
function ironLawDiffOpts(repoRoot, item, { view, trunk }) {
  if (typeof trunk === 'string' && trunk !== '') return { trunk };
  if (!view) return {};
  const rootId = resolveRoot(view, item.id);
  if (rootId === item.id) return {};
  const rootBranch = branchNameFor(rootId);
  return branchExists(repoRoot, rootBranch) ? { trunk: rootBranch } : {};
}

/**
 * Classify one item's own diff against the Iron Law.
 *
 * @param {string} repoRoot
 * @param {{id: string}} item
 * @param {{view?: object|null, trunk?: string|null}} [opts] - exactly one of
 *   `view` (walk to the resolved root branch) or `trunk` (an already-resolved
 *   target branch) is normally supplied; see `ironLawDiffOpts`.
 * @returns {{filesChanged: string[], filesDeleted: string[], diff: {base: string|null, head: string|null},
 *   required: boolean, matchedClasses: string[], matchedPaths: string[]}}
 *   `matchedClasses` and `matchedPaths` name the `ironLaw: true` classes and
 *   the changed paths they matched. `filesChanged` (and of them `filesDeleted`)
 *   and the commits the diff spans are returned alongside the verdict so a
 *   caller that also needs the item's own diff (approve's clean-tree
 *   `ownFileSet`, the merge subject) reuses this one git read instead of
 *   recomputing it.
 */
export function ironLawForItem(repoRoot, item, { view = null, trunk = null } = {}) {
  const { paths: filesChanged, deleted: filesDeleted, base, head } = changedDiff(repoRoot, item, ironLawDiffOpts(repoRoot, item, { view, trunk }));
  const matched = filesChanged.length === 0 ? [] : gateRisk(filesChanged, { dir: repoRoot }).matched.filter((m) => m.ironLaw);
  const matchedClasses = [...new Set(matched.map((m) => m.class))];
  const matchedPaths = [...new Set(matched.map((m) => m.path))];
  return { filesChanged, filesDeleted, diff: { base, head }, required: matchedPaths.length > 0, matchedClasses, matchedPaths };
}

/**
 * The merge subject of an item's own diff (`ironLawForItem`'s answer): the paths it writes and deletes, its size in
 * changed lines, and its digest, `git patch-id --stable` of the diff from the merge base to the branch tip. A clean
 * rebase onto a moved trunk keeps the digest; any change to the content changes it. A diff with no content has the
 * digest `empty`. No Work item fact names a reach outside the worktree yet, so `outsideReach` stays empty.
 */
export function mergeSubject(repoRoot, item, { filesChanged, filesDeleted, diff }) {
  const { patchId, changedLines } = diff.base && diff.head
    ? inspectGit(repoRoot).patchId({ before: diff.base, after: diff.head })
    : { patchId: null, changedLines: 0 };
  const deleted = new Set(filesDeleted);
  return {
    kind: 'merge',
    ref: `work:${item.id}`,
    facts: { writes: filesChanged.filter((p) => !deleted.has(p)), deletes: filesDeleted, sizeLines: changedLines },
    digest: patchId ?? 'empty',
  };
}

/**
 * The human gate door's consent to merge the item's own diff (RUL37's one trunk boundary; the caller decides when it
 * stands there). Returns `{by: policy|grant|caller, ...}`; throws the door's refusal: `merge-consent-missing` when an
 * agent or the MCP channel runs a merge the policy asks about and no grant has its digest, naming the question the
 * door asked once. Call it before the Work state lock.
 */
export function mergeConsent(repoRoot, item, ironLaw) {
  return gateMergeConsent(mergeSubject(repoRoot, item, ironLaw), { dir: repoRoot }).consent;
}

/** What tripped the law, as every refusal, warning and record words it. */
export function ironLawMatches({ matchedClasses, matchedPaths }) {
  return `Matched classes: [${matchedClasses.join(', ') || 'none'}]; matched paths: [${matchedPaths.join(', ') || 'none'}].`;
}

/** The refusal a verb reports when `ironLawForItem` says required and the
 * caller did not acknowledge. `verb` is the reporting verb's own name so the
 * message names the command the user actually ran. */
export function ironLawRefusal(verb, id, ironLaw) {
  return (
    `${verb}: "${id}" trips the Iron Law — a failing test must precede this self-modifying diff before it can land. `
    + `${ironLawMatches(ironLaw)} `
    + `Re-run with --acknowledge-iron-law to confirm failing-test-first proof and proceed.`
  );
}
