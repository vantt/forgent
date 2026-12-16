import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { manifestEntry } from '../helpers/command-manifest.mjs';

test('dispatch entry in the verb manifest declares touchesState: true and externalEffect: true, which the help labels [write+external] (F2)', () => {
  const entry = manifestEntry('dispatch');
  assert.equal(entry.touchesState, true, 'dispatch touchesState must be true');
  assert.equal(entry.externalEffect, true, 'dispatch externalEffect must be true');
});
