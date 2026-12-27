import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { nightlyFullSuite } from '../../scripts/nightly-full-suite.mjs';

// No other test reaches this script: the trunk tip is certified once, and a red reaches the supervisor.
test('the daily full run certifies each trunk tip once and raises a red to the supervisor', (t) => {
  const base = fs.mkdtempSync(path.join(os.tmpdir(), 'nightly-'));
  t.after(() => fs.rmSync(base, { recursive: true, force: true }));
  const root = path.join(base, 'project');
  fs.mkdirSync(root);
  const calls = [];
  let tip = 'a'.repeat(40);
  let suite = 1;
  const run = (program, args) => {
    calls.push([program, ...args].join(' '));
    if (program === 'git') return { status: 0, stdout: tip, stderr: '' };
    return { status: args[0] === 'coding' ? suite : 0, stdout: '', stderr: '' };
  };
  const once = () => {
    calls.length = 0;
    return nightlyFullSuite(root, { run, log: () => {}, inherited: {} });
  };

  assert.equal(once(), 1);
  assert.ok(calls.includes('fgos coding test run --base HEAD'));
  assert.ok(calls.some((c) => c.startsWith('fgos supervisor raise --kind coordination-help --ref release')));

  assert.equal(once(), 0);
  assert.deepEqual(calls, ['git rev-parse main']);

  tip = 'b'.repeat(40);
  suite = 0;
  assert.equal(once(), 0);
  assert.ok(!calls.some((c) => c.startsWith('fgos supervisor')));
});
