// test/report/authoritative-match.test.mjs — the duplicate authoritative_for scan over docs' own frontmatter and the
// skeleton fold it groups by.

import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SKELETON_ADAPTERS, findDuplicateAuthoritativeClaims } from '../../src/report/authoritative-match.mjs';

test('SKELETON_ADAPTERS: the default "skeleton-v1" adapter folds case, diacritics, Vietnamese "đ" and punctuation', () => {
  const { normalize } = SKELETON_ADAPTERS['skeleton-v1'];
  assert.equal(normalize('Quy trình pick, để sau'), normalize('quy trinh PICK để SAU!!'));
  assert.equal(normalize('đối chiếu quyết định'), 'doi chieu quyet dinh');
  assert.notEqual(normalize('claiming a work item'), normalize('landing a work item'));
});

// --- findDuplicateAuthoritativeClaims (harness backstop, D8) ---

test('findDuplicateAuthoritativeClaims: flags two docs claiming the same subject, even paraphrased by case/diacritics/punctuation', () => {
  const candidates = [
    { path: 'docs/how-to/a.md', authoritativeFor: 'claiming a work item' },
    { path: 'docs/how-to/b.md', authoritativeFor: 'Claiming A Work Item!' },
    { path: 'docs/how-to/c.md', authoritativeFor: 'landing a work item' },
  ];
  const duplicates = findDuplicateAuthoritativeClaims(candidates);
  assert.equal(duplicates.length, 1);
  assert.deepEqual(duplicates[0], [candidates[0], candidates[1]]);
});

test('findDuplicateAuthoritativeClaims: returns [] when every claimed subject has exactly one owner', () => {
  const candidates = [
    { path: 'docs/how-to/a.md', authoritativeFor: 'topic one' },
    { path: 'docs/how-to/b.md', authoritativeFor: 'topic two' },
  ];
  assert.deepEqual(findDuplicateAuthoritativeClaims(candidates), []);
});

test('findDuplicateAuthoritativeClaims: ignores candidates with no/blank authoritativeFor', () => {
  const candidates = [
    { path: 'docs/how-to/a.md' },
    { path: 'docs/how-to/b.md', authoritativeFor: '  ' },
  ];
  assert.deepEqual(findDuplicateAuthoritativeClaims(candidates), []);
});

test('findDuplicateAuthoritativeClaims: empty input returns []', () => {
  assert.deepEqual(findDuplicateAuthoritativeClaims([]), []);
});

test('findDuplicateAuthoritativeClaims: unknown adapter name throws', () => {
  assert.throws(
    () => findDuplicateAuthoritativeClaims([{ path: 'a.md', authoritativeFor: 'x' }], { adapter: 'semantic-v1' }),
    /unknown adapter "semantic-v1"/,
  );
});
