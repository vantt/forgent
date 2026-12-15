// authoritative-match.mjs — duplicate `authoritative_for` claims over docs'
// own frontmatter (CONTEXT.md D8/D12): two docs that both declare themselves
// authoritative for the same subject. Pure: no fs, no imports — candidates are
// plain `{path, authoritativeFor}` records the caller already read off disk.
//
// The fold sits behind a named adapter so a future adapter can be selected by
// name. "Skeleton" is deliberately NOT semantic search (DISCUSSION.md D12): it
// normalizes case, diacritics and punctuation, then compares for an exact fold.

function normalizeSkeleton(text) {
  return String(text ?? '')
    .toLowerCase()
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .replace(/đ/g, 'd')
    .replace(/[^a-z0-9]+/g, ' ')
    .trim()
    .replace(/\s+/g, ' ');
}

export const SKELETON_ADAPTERS = {
  'skeleton-v1': { normalize: normalizeSkeleton },
};

const DEFAULT_ADAPTER = 'skeleton-v1';

/**
 * Harness backstop (D8: "check mechanical trong verify chain", never a
 * live gate on its own — this function only reports, it does not refuse
 * anything). Mirrors bee's own `duplicate_authoritative_for` bundle-wide
 * check: group `candidates` by skeleton-normalized `authoritativeFor` and
 * return every group with more than one member — two docs that both
 * claim the same subject.
 * Returns `[]` when every claimed subject has exactly one owner.
 */
export function findDuplicateAuthoritativeClaims(candidates, { adapter = DEFAULT_ADAPTER } = {}) {
  const impl = SKELETON_ADAPTERS[adapter];
  if (!impl) {
    throw new Error(`authoritative-match: unknown adapter "${adapter}" (known: ${Object.keys(SKELETON_ADAPTERS).join(', ')})`);
  }
  const groups = new Map();
  for (const candidate of candidates ?? []) {
    if (typeof candidate?.authoritativeFor !== 'string' || !candidate.authoritativeFor.trim()) continue;
    const skeleton = impl.normalize(candidate.authoritativeFor);
    if (!groups.has(skeleton)) groups.set(skeleton, []);
    groups.get(skeleton).push(candidate);
  }
  const duplicates = [];
  for (const group of groups.values()) {
    if (group.length > 1) duplicates.push(group);
  }
  return duplicates;
}
