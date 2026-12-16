import '../helpers/process-tmp-root.mjs';
import { initializeWorkRepository } from '../helpers/work-store-release.mjs';
// test/state/decision-scope-field.test.mjs — tsk-1lv-2 (D4): `state.decisions`
// gains an optional `scope` field for platform/repo-wide decisions
// (`--id` stays the item-scoped axis, unchanged). `addDecision` itself
// stays fully lenient about it (same "CLI validates, store persists"
// split tsk-1lv-1's `relation` field already established) -- these tests
// prove the round-trip through the real store.

import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { addDecision, listWork } from '../../src/state/store.mjs';

function tmpDir() {
  return initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-decision-scope-')));
}

// --- addDecision round-trips `scope` verbatim (store layer) ---

test('addDecision persists an explicit scope field verbatim', () => {
  const dir = tmpDir();
  addDecision(dir, { text: 'D1: repo-wide naming convention', rationale: 'because reasons', scope: 'repo' });
  const view = listWork(dir);
  assert.equal(view.decisions.at(-1).scope, 'repo');
});

test('addDecision leaves scope entirely absent when the caller omits it -- no default, no inference', () => {
  const dir = tmpDir();
  addDecision(dir, { text: 'an ordinary item-scoped decision', rationale: 'because reasons' });
  const view = listWork(dir);
  assert.equal('scope' in view.decisions.at(-1), false);
});

test('addDecision never validates scope -- an arbitrary non-empty string round-trips unchanged (store stays lenient, per tsk-1lv-1\'s relation precedent)', () => {
  const dir = tmpDir();
  addDecision(dir, { text: 'D2: area-scoped decision', rationale: 'because reasons', scope: 'runner' });
  const view = listWork(dir);
  assert.equal(view.decisions.at(-1).scope, 'runner');
});

// --- CLI: `fgos decision --scope <value>` ---
