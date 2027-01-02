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
    fs.writeFileSync(path.join(root, 'generated.json'), config);
    fs.mkdirSync(path.join(root, 'sub'), { recursive: true });
    fs.writeFileSync(path.join(root, 'sub', 'out.json'), config);
    git(['-C', root, 'add', '.fgos/config.yaml', 'generated.json', 'sub/out.json']);
    git(['-C', root, 'commit', '-q', '-m', 'config']);
    return commitAt(root, 'HEAD');
  };
  const calls = [];
  const seen = [];
  let tip = commit('first: 1\n');
  let suite = 1;
  let created = 0;
  let runs = 0;
  let refusal = null;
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
    // As the door refuses it: a tracked file the checkout rewrote, a hidden `.fgos` one included, is never removed.
    if (args[1] === 'remove') {
      const tree = args[2];
      // A live cwd, a lock or a custody refusal comes whatever the files hold.
      if (refusal) return { status: 1, stdout: '', stderr: refusal };
      if (fs.lstatSync(path.join(tree, 'sub')).isSymbolicLink()) return { status: 1, stdout: '', stderr: 'worktree-dirty-preserved' };
      const rewritten = ['generated.json', '.fgos/config.yaml'].filter((file) => fs.existsSync(path.join(tree, file))
        && fs.readFileSync(path.join(tree, file), 'utf8').trim() !== git(['-C', tree, 'show', `HEAD:${file}`]));
      if (rewritten.length) return { status: 1, stdout: '', stderr: 'worktree-worker-state-preserved' };
      git(['-C', root, 'worktree', 'remove', '--force', tree]);
    }
    if (args[0] !== 'coding') return { status: 0, stdout: '', stderr: '' };
    seen.push(projectConfigExists(options.cwd) ? readRawProjectConfig(options.cwd) : null);
    // The suite regenerates tracked files in the tree it runs in.
    runs += 1;
    for (const file of ['generated.json', '.fgos/config.yaml']) fs.writeFileSync(path.join(options.cwd, file), `rewritten by run ${runs}\n`);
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
  const previous = tip;
  tip = commit('third: 3\n');
  assert.equal(once(), 0);
  assert.equal(created, 7);
  // What each run rewrote is kept, attempts on one commit side by side, before the committed bytes go back.
  const keptRoot = path.join(root, '.fgos', 'runtime', 'nightly-full-suite-rewritten');
  const copies = (head, file) => fs.readdirSync(keptRoot).filter((name) => name.startsWith(head.slice(0, 10)))
    .map((name) => fs.readFileSync(path.join(keptRoot, name, file), 'utf8')).sort();
  for (const file of ['generated.json', '.fgos/config.yaml']) {
    assert.deepEqual(copies(previous, file), [2, 3, 4, 5, 6].map((n) => `rewritten by run ${n}\n`));
  }

  // A refusal that is not about rewritten files leaves the tree exactly as it was.
  const tree = path.join(base, 'project-worktrees', 'nightly-full-suite-run');
  const keptBefore = fs.readdirSync(keptRoot);
  tip = commit('fourth: 4\n');
  refusal = 'fgos: worktree-user-locked';
  assert.throws(once, /worktree-user-locked/);
  assert.equal(fs.readFileSync(path.join(tree, 'generated.json'), 'utf8'), 'rewritten by run 7\n');
  assert.deepEqual(fs.readdirSync(keptRoot), keptBefore);

  // Nothing is written through a directory the run replaced with a link.
  refusal = null;
  const outside = path.join(base, 'outside');
  fs.mkdirSync(outside);
  fs.writeFileSync(path.join(outside, 'out.json'), 'not the tree\n');
  fs.rmSync(path.join(tree, 'sub'), { recursive: true });
  fs.symlinkSync(outside, path.join(tree, 'sub'));
  assert.throws(once, /worktree-dirty-preserved/);
  assert.equal(fs.readFileSync(path.join(outside, 'out.json'), 'utf8'), 'not the tree\n');
});
