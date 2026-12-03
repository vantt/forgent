// The owning proof of the rotation rule steps rotate.mjs keeps: the stop-fact check and the host's logged-out classifier.
// The executor, the request entry and the answer record live in head-start.mjs and head-request.mjs and are proved in
// test/session-host/head-rotation.test.mjs.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { checkStopFacts, hostSaysLoggedOut } from '../../src/session-rotation/rotate.mjs';

const hostAnswer = (answer, extra = {}) => ({
  resolveBin: () => ({ bin: '/host/fgos' }),
  run: () => ({ status: 0, stdout: JSON.stringify({ data: answer }), ...extra }),
});

test('the host answering activity logged-out is the only answer that makes a head logged out', () => {
  assert.equal(hostSaysLoggedOut('head:planner-x', '/p', hostAnswer({ activity: 'logged-out' })), true);
  for (const activity of ['busy', 'idle', 'unknown', undefined]) {
    assert.equal(hostSaysLoggedOut('head:planner-x', '/p', hostAnswer({ activity })), false, String(activity));
  }
});

test('a host that is missing, refuses, errors or answers garbage never makes a head logged out', () => {
  const run = (over) => hostSaysLoggedOut('head:planner-x', '/p', { resolveBin: () => ({ bin: '/host/fgos' }), ...over });
  assert.equal(run({ resolveBin: () => ({ bin: null }) }), false);
  assert.equal(run({ run: () => ({ status: 4, stdout: '{"data":{"activity":"logged-out"}}' }) }), false);
  assert.equal(run({ run: () => ({ error: new Error('timeout'), status: null, stdout: '' }) }), false);
  assert.equal(run({ run: () => ({ status: 0, stdout: 'not json' }) }), false);
  assert.equal(run({ run: () => { throw new Error('spawn failed'); } }), false);
});

test('the host is asked through session read for the head role', () => {
  let argv = null;
  hostSaysLoggedOut('head:planner-x', '/p', { resolveBin: () => ({ bin: '/host/fgos' }), run: (bin, args) => { argv = [bin, ...args]; return { status: 0, stdout: '{}' }; } });
  assert.deepEqual(argv.slice(0, 4), ['/host/fgos', 'session', 'read', 'head:planner-x']);
  assert.ok(argv.includes('--json'));
});

test('the host binary is resolved and run from the project root', () => {
  let resolvedWith = null;
  let ranWith = null;
  hostSaysLoggedOut('head:planner-x', '/the/project', {
    resolveBin: (opts) => { resolvedWith = opts; return { bin: '/host/fgos' }; },
    run: (bin, args, opts) => { ranWith = opts; return { status: 0, stdout: '{}' }; },
  });
  assert.equal(resolvedWith?.cwd, '/the/project');
  assert.equal(ranWith?.cwd, '/the/project');
});

test('checkStopFacts accepts and validates quota { weeklyUsed: number, resetsAt: string }', () => {
  assert.deepEqual(
    checkStopFacts({ quota: { weeklyUsed: 0.85, resetsAt: '2026-11-28T16:00:00Z' } }),
    { quota: { weeklyUsed: 0.85, resetsAt: '2026-11-28T16:00:00Z' } },
  );
  assert.throws(
    () => checkStopFacts({ quota: 'invalid' }),
    (err) => err.code === 'bad-stop-facts',
  );
  assert.throws(
    () => checkStopFacts({ quota: { weeklyUsed: 'not-a-number' } }),
    (err) => err.code === 'bad-stop-facts',
  );
  assert.throws(
    () => checkStopFacts({ quota: { weeklyUsed: 0.9, unknownField: true } }),
    (err) => err.code === 'bad-stop-facts',
  );
  assert.throws(
    () => checkStopFacts({ quota: { weeklyUsed: 0.9, resetsAt: 12345 } }),
    (err) => err.code === 'bad-stop-facts',
  );
});
