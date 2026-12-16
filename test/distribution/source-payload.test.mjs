import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { listLegacyNodeSourceFiles, REPO_ROOT } from '../../scripts/build-rust-distribution.mjs';

// The selection rule has one owner, `packages/distribution/rust/src/source_payload.rs`, with its own cases; this
// file proves the builder's side of the wiring: the list the host answers holds the payload entry the host runs
// (`components.legacyNode.entry`).
test('the payload entry the host runs is part of the staged source payload', () => {
  assert.ok(listLegacyNodeSourceFiles(REPO_ROOT).includes('bin/fgos.mjs'), 'the entry is part of the staged source payload');
});
