import { test } from 'node:test';
import assert from 'node:assert/strict';
import { exitCodeOf } from '../../src/cli/verb-exit.mjs';

// Why no existing test proves it: execution-outcome-exit-codes.test.mjs owns the outcome table, and the CLI cases
// only see the exit code of a whole spawned call; this owns which verb result asks for which code.
test('a verb result maps to its exit code and every other verb exits 0', () => {
  assert.equal(exitCodeOf('run', { outcome: 'blocked' }, {}), 13);
  assert.equal(exitCodeOf('run', { outcome: 'pass' }, {}), 0);
  assert.equal(exitCodeOf('run', {}, {}), 0);
  assert.equal(exitCodeOf('list', [], { positional: [], flags: {} }), 0);
});

// `workflow` exits are the host's: `settled_exit` in apps/fgos/src/wiring/workflow.rs owns them (its unit test).
