// test/cli/fgos-workflow-propose.test.mjs — `fgos workflow propose` end to end on the real guide: the proposal writes
// nothing, and the lines it generates are the lines the real CLI accepts and the case admits

import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';

import { eventsOf } from '../helpers/workflow-case-fixture.mjs';
import { seedFileLocalBwrapRegistry } from '../runner/confinement-registry-fixture.helper.mjs';
import { setupWorkflowFixtureRepo } from '../helpers/workflow-fixture-repo.mjs';
import { makeFixtureDir } from '../helpers/fixture-dir.mjs';
import { spawnFgos } from '../helpers/cli-entry.mjs';
import { readProjectConfig, writeProjectConfig } from '../helpers/config-fixture.mjs';
import { macosGap } from '../helpers/macos-gaps.mjs';
import { windowsGap } from './helpers/windows-gaps.mjs';

seedFileLocalBwrapRegistry();

const here = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.resolve(here, '../..');

// The report carries the evidence both plan reads need (RUL-WF-43): the two plan-check answers, and the six
// reality-gate dimensions of a validate-plan verdict, each with a citation; the fixture plan names no medium+ risk.
const REPORT = [
  '# Report',
  'The request is clear enough to plan from; no decision is open.',
  '- still needed: yes plans/260101-0000-p/plan.md',
  '- still true: yes git status',
  '- Mode fit: PASS plans/260101-0000-p/plan.md',
  '- Repo fit: PASS git status',
  '- Assumptions: PASS plans/260101-0000-p/plan.md',
  '- Smaller path: PASS plans/260101-0000-p/plan.md',
  '- Proof surface: PASS node --version',
  '- Impact-analysis posture: PASS fgos dispatch decide',
].join('\\n');
const WORKER_BODY = `
  fs.writeFileSync(path.join(runDir, 'report-1.md'), '${REPORT}\\n');
  fs.writeFileSync(path.join(runDir, 'result-1.json'), JSON.stringify({ status: 'done', summary: 'Clear' }));
`;

const git = (cwd, ...args) => execFileSync('git', args, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim();

function setup() {
  const tmp = setupWorkflowFixtureRepo({ prefix: 'fgos-propose-', readme: '# Propose', gitName: 'Propose Test', capabilities: ['advise', 'review', 'code:implement', 'docs:write'], workerBody: WORKER_BODY });
  fs.appendFileSync(path.join(tmp, '.gitignore'), '.fgos/\n*.mjs\n');
  // The project declares the command its final gate runs.
  const cfg = readProjectConfig(tmp);
  cfg.runner.capabilities['code:implement'].verify = 'node --version';
  writeProjectConfig(tmp, cfg);
  fs.cpSync(path.join(REPO, 'domains', 'coding'), path.join(tmp, 'domains', 'coding'), { recursive: true });
  for (const [file, text] of Object.entries({ 'src/a.mjs': 'export const a = 1;\n', 'docs/note.md': '# note\n', 'plans/260101-0000-p/plan.md': '---\ntitle: P\nstatus: draft\n---\n# plan\n' })) {
    fs.mkdirSync(path.dirname(path.join(tmp, file)), { recursive: true });
    fs.writeFileSync(path.join(tmp, file), text);
  }
  git(tmp, 'add', '-A', '-f');
  git(tmp, 'commit', '-q', '-m', 'fixture files');
  return tmp;
}

// boundary: the generated lines are only proven usable by the host's own argument parser, start and admission, which no use-case test reaches.
const fgos = (tmp, args) => spawnFgos([...args, '--dir', tmp], { cwd: tmp, encoding: 'utf8' });

test('the proposal writes nothing, and the lines it generates are accepted by the real parser, the real start and the case', (t) => {
  const tmp = setup();
  const worktree = path.join(makeFixtureDir('fgos-propose-wt-'), 'case');
  const slices = path.join(tmp, 'slices.json');
  fs.writeFileSync(slices, JSON.stringify({
    request: 'Add the note and tweak the code',
    slices: [
      { id: 'note', objective: 'Write the note', writes: ['docs/note.md'], verify: 'node --version' },
      { id: 'code', objective: 'Change the code', writes: ['src/a.mjs'], verify: 'node --version', dependsOn: ['note'] },
    ],
  }));
  const before = fs.readdirSync(tmp).sort();

  const proposed = fgos(tmp, ['workflow', 'propose', '--slices', slices, '--plan', 'plans/260101-0000-p/plan.md', '--worktree', worktree, '--json']);
  assert.equal(proposed.status, 0, proposed.stderr || proposed.stdout);
  const proposal = JSON.parse(proposed.stdout).data;
  assert.equal(proposal.ok, true, JSON.stringify(proposal.refusals));
  assert.equal(fs.existsSync(path.join(tmp, '.fgos', 'workflow-runs')), false, 'proposing opened no case');
  assert.deepEqual(fs.readdirSync(tmp).sort(), before, 'proposing wrote nothing to the checkout');

  // The same answer as readable text, with the question first and the exit code saying it is fine.
  const text = fgos(tmp, ['workflow', 'propose', '--slices', slices, '--plan', 'plans/260101-0000-p/plan.md', '--worktree', worktree]);
  assert.equal(text.status, 0);
  assert.match(text.stdout, /1\. Việc đang xảy ra:/);
  assert.match(text.stdout, /fgos workflow start coding\/deliver/);

  // Every line runs verbatim below, so the host's own parser and flag check read each one: a flag its verb does not
  // declare is refused there (exit 4). The worktree and the start lines run first; the case opens with exactly the
  // frame proposed.
  const run = (id) => {
    const c = proposal.commands.find((command) => command.id === id);
    const result = fgos(tmp, c.argv);
    assert.equal(result.status, 0, `${id}: ${result.stderr || result.stdout}`);
    return JSON.parse(result.stdout).data;
  };
  t.after(() => { try { git(tmp, 'worktree', 'remove', '--force', worktree); } catch { /* the fixture directory is removed with the process root */ } });
  run('worktree');
  assert.ok(fs.existsSync(path.join(worktree, 'src', 'a.mjs')), 'the worktree line made the worktree');
  const started = run('start');
  const caseId = started.workflowRunId;
  const status = JSON.parse(fgos(tmp, ['workflow', 'status', caseId]).stdout).data.case;
  assert.equal(status.open, true);
  for (const key of ['dispatches', 'mutatingDispatches', 'seatLaunchesPerDispatch', 'rigorFloor']) assert.equal(status.frame[key], proposal.frame[key], key);

  // Every dispatch line runs verbatim, in order, against the case; each one the case admits leaves a reservation on its ledger,
  // so a line the case would refuse (a flag, a rigor under the floor, a launch ceiling, a route) shows up as a missing one. The fake worker
  // writes no file, so a writing slice may end in an execution failure; admission is what this test is about, not the outcome.
  const reservations = () => eventsOf({ repoRoot: tmp, caseId }).filter((e) => e.type === 'reservation');
  // A dispatch settles its milestone only when its confined worker runs, and macOS has no confinement backend yet, so
  // the later lines (which enter on a milestone an earlier one produced) are refused there; the parser, the worktree and
  // the start above are proven on every platform. Windows has no confinement backend either.
  const unconfined = macosGap('confinement') || windowsGap('confinement');
  if (unconfined) {
    t.diagnostic(`dispatch lines not run: ${unconfined}`);
    return;
  }
  const lines = proposal.commands.filter((c) => c.id !== 'worktree' && c.id !== 'start');
  for (const c of lines) {
    const before = reservations().length;
    const result = fgos(tmp, c.argv.map((a, i) => ((c.caseSlots ?? []).includes(i) ? caseId : a)));
    assert.equal(reservations().length - before, 1, `${c.id} was not admitted: ${result.stderr || result.stdout}`.slice(0, 1500));
  }
});

test('propose refuses by name and exits non-zero, with the reason in the answer', () => {
  const tmp = setup();
  const slices = path.join(tmp, 'slices.json');
  fs.writeFileSync(slices, JSON.stringify({ slices: [{ id: 'all', objective: 'Everything', writes: ['.'], verify: 'node --version' }] }));
  const refused = fgos(tmp, ['workflow', 'propose', '--slices', slices, '--plan', 'plans/260101-0000-p/plan.md', '--json']);
  assert.notEqual(refused.status, 0);
  const proposal = JSON.parse(refused.stdout).data;
  assert.equal(proposal.ok, false);
  assert.ok(proposal.refusals.some((r) => /cả repo/.test(r.ownerNote ?? '')));
  assert.deepEqual(proposal.commands, []);
  const neither = fgos(tmp, ['workflow', 'propose']);
  assert.notEqual(neither.status, 0);
  assert.match(neither.stderr, /exactly one of --slices/);
});
