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

import { execFileSync } from 'node:child_process';

import { landRunnerItem } from '../../src/runner/merge.mjs';
import { startWorkflow, answerWorkflow } from '../../src/workflow/index.mjs';
import { validateWorkflow } from '../../src/workflow/definition.mjs';
import { seedFileLocalBwrapRegistry } from '../runner/confinement-registry-fixture.helper.mjs';
import { setupWorkflowFixtureRepo } from '../helpers/workflow-fixture-repo.mjs';
import { answerWorkflowAsOwner } from '../helpers/owner-and-agent-callers.mjs';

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

async function runToCompletion(dir) {
  let state = await startWorkflow({ workflowId: 'business-discussion', repoRoot: dir, cwd: dir });
  assert.equal(state.status, 'parked', JSON.stringify(state.steps));
  assert.equal(state.questions[0].stepId, 'approval');
  state = await answerWorkflowAsOwner(state.workflowRunId, { stepId: 'approval', answer: 'Approved', approved: true, repoRoot: dir, cwd: dir });
  assert.equal(state.status, 'completed');
  assert.equal(state.outcome, 'pass');
}

test('business-discussion completes on a detached HEAD without origin/HEAD and moves no ref', async () => {
  const dir = businessProject('fgos-consumer-detached-');
  const git = path.join(dir, '.git');
  // Detach by writing HEAD itself: the fixture has no remote, so origin/HEAD does not exist either.
  const tip = fs.readFileSync(path.join(git, 'refs/heads/main'), 'utf8').trim();
  fs.writeFileSync(path.join(git, 'HEAD'), `${tip}\n`);
  assert.equal(fs.existsSync(path.join(git, 'refs/remotes/origin/HEAD')), false);

  await runToCompletion(dir);

  // A read-only route leaves the checkout exactly where it was.
  assert.equal(fs.readFileSync(path.join(git, 'HEAD'), 'utf8').trim(), tip);
  assert.equal(fs.readFileSync(path.join(git, 'refs/heads/main'), 'utf8').trim(), tip);
});

test('outside a repository a gated Workflow is refused at start, naming git init, and a gate-less read-only one completes', async () => {
  // Owner decision 2026-10-18 (Git plan Q1, spec §18 item 8): a Workflow whose Units declare no writes runs outside
  // a repository; Inspect answers notARepository and nothing creates one. A human gate's approval lives in the
  // repository's event store, so a gated Workflow is refused at start instead (q-dwutzjmlz6, default A).
  const dir = businessProject('fgos-consumer-norepo-');
  fs.rmSync(path.join(dir, '.git'), { recursive: true, force: true });

  const before = fs.readdirSync(dir, { recursive: true }).sort();
  await assert.rejects(
    startWorkflow({ workflowId: 'business-discussion', repoRoot: dir, cwd: dir }),
    (err) => err.code === 'event-store-no-repository' && /has a human gate/.test(err.message) && /git init/.test(err.message),
  );
  assert.deepEqual(fs.readdirSync(dir, { recursive: true }).sort(), before, 'the refusal creates no run and no file');

  const workflow = validateWorkflow({
    id: 'noncoding-read-only-fixture',
    steps: [
      { id: 'framing', units: [{ id: 'frame-problem', template: { capability: 'business:frame', pattern: 'solo', objective: 'Frame the business problem.' } }] },
    ],
  });
  const state = await startWorkflow({ workflow, repoRoot: dir, cwd: dir });
  assert.equal(state.status, 'completed', JSON.stringify(state.steps));

  assert.equal(fs.existsSync(path.join(dir, '.git')), false);
});

test('a labelled noncoding writing fixture lands its one declared file on main', async () => {
  // Fixture, not a production route: a business capability whose Unit declares writes is committed
  // by the runner onto its own branch, and that branch lands through Land exactly as a coding Unit's does.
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
  const before = git(['rev-parse', 'main']);
  const workflow = validateWorkflow({
    id: 'noncoding-writing-fixture',
    steps: [
      { id: 'plan', units: [{ id: 'plan', template: { capability: 'business:plan', pattern: 'reviewed', objective: 'Write the business plan.', writes: ['business-plan.md'] } }] },
    ],
  });

  const state = await startWorkflow({ workflow, repoRoot: dir, cwd: dir, worktree: dir });

  assert.equal(state.status, 'completed', JSON.stringify(state.steps));
  const { branch } = state.steps.plan.units.plan;
  assert.equal(git(['rev-parse', 'main']), before, 'the runner commits the unit branch and moves no trunk');
  const landed = await landRunnerItem(dir, { id: 'plan', verify: 'true' }, { branch });
  assert.equal(landed.outcome, 'merged', JSON.stringify(landed));
  assert.equal(git(['show', 'main:business-plan.md']), '# Business plan');
  assert.equal(git(['merge-base', '--is-ancestor', before, 'main']), '');
  assert.notEqual(git(['rev-parse', 'main']), before);
});
