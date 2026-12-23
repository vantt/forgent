import '../helpers/process-tmp-root.mjs';
// V-CONSUMER (Git spec §15, §1): the real business-discussion Workflow, a read-only Unit route,
// runs where a business project lives. No other test runs a registered Workflow on a detached HEAD
// without origin/HEAD or outside a repository: test/workflow/playbook-observable-order.test.mjs
// owns the preset's step order and gate on an ordinary branch checkout, and
// test/git/inspect.test.mjs owns Inspect's typed `notARepository` answer. The labelled writing
// fixture below is the one noncoding Unit that writes and lands; it is never a production caller.
// The fake worker is confined by bwrap, so this file needs a host that allows user namespaces.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { execFileSync } from 'node:child_process';

import { seedFileLocalBwrapRegistry } from '../runner/confinement-registry-fixture.helper.mjs';
import { setupWorkflowFixtureRepo } from '../helpers/workflow-fixture-repo.mjs';
import { runAsOwner } from '../helpers/owner-and-agent-callers.mjs';
import { spawnFgos } from '../helpers/cli-entry.mjs';
import { macosGap } from '../helpers/macos-gaps.mjs';
import { windowsGap } from '../cli/helpers/windows-gaps.mjs';
import { compileWorkflows } from '../helpers/compile-workflows.mjs';

seedFileLocalBwrapRegistry();

function businessProject(prefix) {
  return setupWorkflowFixtureRepo({
    prefix,
    readme: '# Business project',
    gitName: 'Consumer Test',
    capabilities: ['business:frame', 'business:perspectives', 'business:critique', 'business:synthesize', 'business:plan'],
    reviewed: { maxRounds: 2, checkersByRigor: { standard: ['reviewer'] } },
    workerBody: `
      fs.writeFileSync(path.join(runDir, 'report-1.md'), '# Strategic Report\\nComprehensive strategic business analysis completed with clear market viability and financial risk assessments.\\n');
      fs.writeFileSync(path.join(runDir, 'result-1.json'), JSON.stringify({ status: 'done', summary: 'Done' }));
    `,
  });
}


/** `fgos workflow <args> --foreground --dir <dir>` through the host: `{ status, data, stderr }`. */
function workflow(dir, args) {
  const result = spawnFgos(['workflow', ...args, '--foreground', '--json', '--dir', dir], { cwd: dir, encoding: 'utf8' });
  let data = null;
  try {
    data = JSON.parse(result.stdout).data;
  } catch {
    data = null;
  }
  return { status: result.status, data, stderr: result.stderr };
}

/** Register a one-off Workflow definition in the project, as a project does. */
function register(dir, definition) {
  fs.mkdirSync(path.join(dir, 'core', 'workflows'), { recursive: true });
  fs.writeFileSync(path.join(dir, 'core', 'workflows', `${definition.id}.json`), JSON.stringify(definition));
  compileWorkflows(dir);
  return definition.id;
}

function runToCompletion(dir) {
  const started = workflow(dir, ['start', 'business-discussion']);
  assert.equal(started.status, 0, started.stderr);
  assert.equal(started.data.status, 'parked', JSON.stringify(started.data.steps));
  assert.equal(started.data.questions[0].stepId, 'approval');
  // The owner approves from the owner's own terminal: the answer verb asks the human gate door.
  const answered = runAsOwner([process.env.FGOS_HOST_BIN, 'workflow', 'answer', started.data.workflowRunId, '--step', 'approval', '--answer', 'Approved', '--approve', '--foreground', '--json', '--dir', dir], { cwd: dir });
  assert.equal(answered.status, 0, answered.stderr);
  const state = JSON.parse(answered.stdout).data;
  assert.equal(state.status, 'completed');
  assert.equal(state.outcome, 'pass');
}

test('business-discussion completes on a detached HEAD without origin/HEAD and moves no ref', { skip: macosGap('confinement') || windowsGap('confinement') }, async () => {
  const dir = businessProject('fgos-consumer-detached-');
  const git = path.join(dir, '.git');
  // Detach by writing HEAD itself: the fixture has no remote, so origin/HEAD does not exist either.
  const tip = fs.readFileSync(path.join(git, 'refs/heads/main'), 'utf8').trim();
  fs.writeFileSync(path.join(git, 'HEAD'), `${tip}\n`);
  assert.equal(fs.existsSync(path.join(git, 'refs/remotes/origin/HEAD')), false);

  runToCompletion(dir);

  // A read-only route leaves the checkout exactly where it was.
  assert.equal(fs.readFileSync(path.join(git, 'HEAD'), 'utf8').trim(), tip);
  assert.equal(fs.readFileSync(path.join(git, 'refs/heads/main'), 'utf8').trim(), tip);
});

test('a labelled noncoding writing fixture commits its one declared file on its unit branch and moves no trunk', { skip: macosGap('confinement') || windowsGap('confinement') }, async () => {
  // Fixture, not a production route: a business capability whose Unit declares writes is committed
  // by the runner onto its own branch; landing that branch is the land door's (`fgos land`), as for a coding Unit.
  const dir = setupWorkflowFixtureRepo({
    prefix: 'fgos-consumer-writing-',
    readme: '# Business project',
    gitName: 'Consumer Test',
    capabilities: ['business:plan'],
    workerBody: `
      if (match[1].includes('/producer/')) fs.writeFileSync('business-plan.md', '# Business plan\\n');
      fs.writeFileSync(path.join(runDir, 'report-1.md'), '# Business plan\\nThe plan was written to its declared file and checked against the brief in full.\\n');
      fs.writeFileSync(path.join(runDir, 'result-1.json'), JSON.stringify({ status: 'done', summary: 'Done', assessment: { verdict: 'pass' } }));
    `,
  });
  const git = (args) => execFileSync('git', args, { cwd: dir, encoding: 'utf8' }).trim();
  // Land refuses a main checkout with unfinished changes, so the run's own state is ignored the way a project's is.
  fs.writeFileSync(path.join(dir, '.gitignore'), '.fgos/\necho-worker.mjs\n');
  git(['add', '.gitignore']);
  git(['commit', '-qm', 'ignore run state']);
  const writing = register(dir, {
    id: 'noncoding-writing-fixture',
    steps: [
      { id: 'plan', units: [{ id: 'plan', template: { capability: 'business:plan', pattern: 'reviewed', objective: 'Write the business plan.', writes: ['business-plan.md'] } }] },
    ],
  });
  git(['add', 'core']);
  git(['commit', '-qm', 'register the fixture workflow']);
  const before = git(['rev-parse', 'main']);

  const started = workflow(dir, ['start', writing, '--worktree', dir]);
  assert.equal(started.status, 0, started.stderr);
  const state = started.data;
  assert.equal(state.status, 'completed', JSON.stringify(state.steps));
  const { branch } = state.steps.plan.units.plan;
  assert.equal(git(['rev-parse', 'main']), before, 'the runner commits the unit branch and moves no trunk');
  assert.equal(git(['show', `${branch}:business-plan.md`]), '# Business plan');
  assert.equal(git(['merge-base', '--is-ancestor', before, branch]), '');
});
