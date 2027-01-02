import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { nightlyFullSuite } from '../../scripts/nightly-full-suite.mjs';
import { commitAt } from '../../scripts/lib/git-ports.mjs';
import { sandboxGit } from '../../scripts/lib/sandbox-git.mjs';
import { initFixtureRepo } from '../helpers/git-fixture.mjs';
import { projectConfigExists, readRawProjectConfig, writeRawProjectConfig } from '../helpers/config-fixture.mjs';

// No other test reaches this script: the trunk tip is certified once, in a tree that is a project, a red reaches the
// supervisor, and a run that never happened certifies nothing.
test('the daily full run certifies each trunk tip once, in a tree carrying .fgos, and records only a run that happened', (t) => {
  const base = fs.mkdtempSync(path.join(os.tmpdir(), 'nightly-'));
  t.after(() => fs.rmSync(base, { recursive: true, force: true }));
  const root = path.join(base, 'project');
  fs.mkdirSync(path.join(root, '.fgos'), { recursive: true });
  initFixtureRepo(root);
  const git = sandboxGit(base);
  const commit = (config) => {
    writeRawProjectConfig(root, config);
    git(['-C', root, 'add', '.fgos/config.yaml']);
    git(['-C', root, 'commit', '-q', '-m', 'config']);
    return commitAt(root, 'HEAD');
  };
  const calls = [];
  const seen = [];
  let tip = commit('first: 1\n');
  let suite = 1;
  let created = 0;
  const run = (program, args, options) => {
    calls.push([program, ...args].join(' '));
    // The worktree door as it behaves for a linked checkout: the tracked `.fgos` files are skip-worktree and absent.
    if (args[1] === 'create') {
      const [tree, at] = [args[2], args.at(-1)];
      git(['-C', root, 'worktree', 'add', '-q', '--detach', tree, at]);
      git(['-C', tree, 'update-index', '--skip-worktree', '.fgos/config.yaml']);
      fs.rmSync(path.join(tree, '.fgos'), { recursive: true });
      created += 1;
    }
    if (args[1] === 'remove') git(['-C', root, 'worktree', 'remove', '--force', args[2]]);
    if (args[0] !== 'coding') return { status: 0, stdout: '', stderr: '' };
    seen.push(projectConfigExists(options.cwd) ? readRawProjectConfig(options.cwd) : null);
    return { status: suite, stdout: '', stderr: '' };
  };
  const once = () => {
    calls.length = 0;
    return nightlyFullSuite(root, { run, tipOf: () => tip, log: () => {}, inherited: {} });
  };

  assert.equal(once(), 1);
  assert.ok(calls.some((c) => c.startsWith('fgos worktree create') && c.endsWith(`--detach --base ${tip}`)));
  assert.ok(calls.includes('fgos coding test run --base HEAD --record'));
  assert.ok(calls.some((c) => c.startsWith('fgos supervisor raise --kind coordination-help --ref release')));
  assert.deepEqual(seen, ['first: 1\n']);

  assert.equal(once(), 0);
  assert.deepEqual(calls, []);

  tip = commit('second: 2\n');
  for (suite of [null, 2, 4, 130]) {
    assert.equal(once(), 1);
    assert.ok(!calls.some((c) => c.startsWith('fgos supervisor')), `status ${suite} is not a red`);
  }
  suite = 0;
  assert.equal(once(), 0);
  assert.ok(calls.includes('fgos coding test run --base HEAD --record'), 'a tip that did not run is tried again');
  assert.equal(seen.at(-1), 'second: 2\n');
  assert.ok(!calls.some((c) => c.startsWith('fgos supervisor')));
  assert.equal(created, 6);
});
