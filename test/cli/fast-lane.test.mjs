// test/cli/fast-lane.test.mjs -- the one wiring proof of `fgos supervisor fast-lane`: the chain's ports over the real
// doors (worktree, `fgos run`, the project's checks, land, the work-item close), with one stub executor as validator,
// worker and reviewer. The chain's order and stops are owned by packages/supervision/rust/tests/fast_lane.rs.

import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { spawnFgos } from '../helpers/cli-entry.mjs';
import { seedFileLocalBwrapRegistry } from '../runner/confinement-registry-fixture.helper.mjs';
import { makeFixtureDir } from '../helpers/fixture-dir.mjs';
import { activateGitFixture } from '../helpers/git-fixture.mjs';
import { capabilityServedBy, projectConfigPath, tasteServedBy, writeProjectConfig } from '../helpers/config-fixture.mjs';
import { macosGap } from '../helpers/macos-gaps.mjs';
import { windowsGap } from './helpers/windows-gaps.mjs';

seedFileLocalBwrapRegistry();

const git = (cwd, ...args) => execFileSync('git', args, { cwd, encoding: 'utf8' }).trim();

// The stub tells its seat by the brief: the read-only check names the file, the reviewer passes, the worker writes
// what `notes.mode` says.
const WORKER = `
  import fs from 'node:fs';
  import path from 'node:path';
  const prompt = process.argv.slice(2).join(' ');
  const match = /Write structured JSON to (\\S+result-1\\.json)/.exec(prompt);
  const out = match[1];
  const claim = { status: 'done', summary: 'Done' };
  if (prompt.includes('assessment.verdict')) claim.assessment = { verdict: 'pass' };
  else if (prompt.includes('Read-only check before any code')) claim.needsWrites = ['notes.md'];
  else fs.writeFileSync('notes.md', prompt.includes('Write broken notes') ? 'broken\\n' : 'notes\\n');
  fs.writeFileSync(path.join(path.dirname(out), 'report-1.md'), '# Report\\nAssignment execution completed successfully.\\n');
  fs.writeFileSync(out, JSON.stringify(claim));
`;

// Red on the trunk already (`old red`), and newly red when the branch writes broken notes.
const CHECK = `
  import fs from 'node:fs';
  console.log('not ok 1 - old red');
  if (fs.existsSync('notes.md') && fs.readFileSync('notes.md', 'utf8').includes('broken')) console.log('not ok 2 - notes are broken');
  process.exit(1);
`;

function project() {
  // Inside its own parent, so the lane's sibling worktree directory is removed with the fixture.
  const tmp = path.join(makeFixtureDir('fgos-cli-fast-lane-'), 'project');
  fs.mkdirSync(tmp);
  const remote = path.join(makeFixtureDir('fgos-cli-fast-lane-remote-'), 'remote.git');
  execFileSync('git', ['init', '-q', '--bare', '-b', 'main', remote]);
  git(tmp, 'init', '-q', '-b', 'main');
  git(tmp, 'config', 'user.name', 'CLI Test');
  git(tmp, 'config', 'user.email', 'cli@test.local');
  activateGitFixture(tmp);
  fs.writeFileSync(path.join(tmp, '.gitignore'), '.fgos/*\n');
  fs.writeFileSync(path.join(tmp, 'echo-worker.mjs'), WORKER);
  fs.writeFileSync(path.join(tmp, 'check.mjs'), CHECK);
  fs.mkdirSync(path.join(tmp, '.fgos'), { recursive: true });
  // The reviewer must be of another provider family than the worker, so the stub serves as two of them.
  const stub = (providerModel) => ({
    kind: 'agent',
    description: 'Test agent',
    allowCrossProvider: true,
    providerModel,
    invocations: [{ id: 'cli-default', via: 'cli', adapter: 'cli-spawn', confinement: { backend: 'bwrap' }, command: process.execPath, args: [path.join(tmp, 'echo-worker.mjs'), '{prompt}'] }],
  });
  const tiers = { nano: 'n', standard: 'n', advanced: 'n', flagship: 'n', frontier: 'n' };
  const pool = ['stub-a', 'stub-b'];
  writeProjectConfig(tmp, {
    verify: { checks: [{ name: 'probe', run: ['node', 'check.mjs'] }] },
    runner: {
      defaultExecutor: 'stub-a',
      defaults: { tier: 'standard' },
      modelPolicies: { one: tiers, two: tiers },
      executors: { 'stub-a': stub('one'), 'stub-b': stub('two') },
      ...tasteServedBy(pool),
      capabilities: {
        'code:review': capabilityServedBy(pool, 'code:review'),
        'code:implement': capabilityServedBy(pool, 'code:implement'),
      },
      patterns: { seatBinding: { schema: 1 } },
      loops: { reviewed: { maxRounds: 2, checkersByRigor: { low: ['reviewer'], standard: ['reviewer'], high: ['reviewer'], critical: ['reviewer'] } } },
    },
  });
  git(tmp, 'add', '-A');
  // The project's config is the one `.fgos` file a checkout of it must carry.
  git(tmp, 'add', '-f', projectConfigPath(tmp));
  git(tmp, 'commit', '-qm', 'seed');
  git(tmp, 'remote', 'add', 'origin', remote);
  git(tmp, 'push', '-q', '-u', 'origin', 'main');
  git(tmp, 'remote', 'set-head', 'origin', '-a');
  return { tmp, remote };
}

function fgos(tmp, args) {
  const run = spawnFgos([...args, '--json'], { cwd: tmp, encoding: 'utf8' });
  let data;
  try {
    data = JSON.parse(run.stdout).data;
  } catch {
    data = undefined;
  }
  return { status: run.status, data, text: `${run.stdout}${run.stderr}` };
}

function addRow(tmp, input) {
  const file = path.join(tmp, '.fgos', 'row.json');
  fs.writeFileSync(file, JSON.stringify({ why: 'Notes are missing.', notes: '-', area: 'docs', ...input }));
  const added = fgos(tmp, ['backlog', 'add', '--input', file]);
  assert.equal(added.status, 0, added.text);
  return added.data.id;
}

const skip = macosGap('confinement') || windowsGap('confinement');

test('fgos supervisor fast-lane takes a small row to the trunk: red checks of the trunk do not stop it and the row is closed', { skip }, () => {
  const { tmp, remote } = project();
  const row = addRow(tmp, { title: 'Write the notes', doneWhen: 'notes.md holds the notes.' });
  const before = git(remote, 'rev-parse', 'main');

  const lane = fgos(tmp, ['supervisor', 'fast-lane', row]);
  assert.ok(lane.data, lane.text);
  assert.equal(lane.status, 0, lane.text);
  assert.equal(lane.data.landed, true, lane.text);
  assert.equal(git(remote, 'show', 'main:notes.md'), 'notes');
  const report = git(remote, 'show', `main:plans/${lane.data.plan}/reports/closing.md`);
  assert.match(report, /\| probe \| 1 \| inherited \| old red \|/);
  assert.match(git(remote, 'show', `main:plans/${lane.data.plan}/plan.md`), /status: done/);
  assert.equal(fgos(tmp, ['backlog', 'show', row]).data.status, 'done');
  assert.ok(git(remote, 'rev-list', '--count', `${before}..main`) <= 3, git(remote, 'log', '--oneline', `${before}..main`));
  assert.equal(git(tmp, 'worktree', 'list').split('\n').length, 1, 'the run removed its checkouts');
});

test('fgos supervisor fast-lane stops on a newly red check with one line, lands nothing and returns the row', { skip }, () => {
  const { tmp, remote } = project();
  const row = addRow(tmp, { title: 'Write broken notes', doneWhen: 'notes.md holds the notes.' });
  const before = git(remote, 'rev-parse', 'main');

  const lane = fgos(tmp, ['supervisor', 'fast-lane', row]);
  assert.equal(lane.status, 1, lane.text);
  assert.equal(lane.data.landed, false, lane.text);
  assert.equal(lane.data.stopped.code, 'verify-new-red', lane.text);
  assert.equal(git(remote, 'rev-parse', 'main'), before);
  assert.equal(fgos(tmp, ['backlog', 'show', row]).data.status, 'backlog');

});
