// test/workflow/guide-schema.test.mjs — the one guide model: playbook step form, explicit guide form, load errors.
// What the shipped definitions' guides say is proved over the live catalog in packages/workflow/rust/tests/definition.rs.

import test, { after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';

import { validateWorkflow, WorkflowDefinitionError } from '../../src/workflow/definition.mjs';
import { eventsOf } from '../helpers/workflow-case-fixture.mjs';
import { spawnFgos } from '../helpers/cli-entry.mjs';
import { domainSteps, getDomain } from '../../src/state/domain-registry.mjs';
import { compileDomain } from '../../src/state/domain-compile.mjs';
import { makeFixtureDir } from '../helpers/fixture-dir.mjs';

const ROOT = path.resolve('.');
const made = [];
after(() => {
  for (const dir of made) fs.rmSync(dir, { recursive: true, force: true });
});

const guideOf = (raw) => validateWorkflow(raw).guide;
const stepWorkflow = (extra = {}) => ({
  id: 'guide-test',
  steps: [{ id: 'a' }, { id: 'b', dependsOn: ['a'], gate: { kind: 'human', question: 'Go on?' } }],
  ...extra,
});
const refuses = (raw, pattern) => assert.throws(() => validateWorkflow(raw), (err) => {
  assert.ok(err instanceof WorkflowDefinitionError, String(err));
  assert.match(err.message, pattern);
  return true;
});

test('a workflow with no head still loads with a derived playbook guide', () => {
  const plain = guideOf({ id: 'plain', steps: [{ id: 'only' }] });
  assert.equal(plain.kind, 'playbook');
  assert.equal(plain.frameDefaults, null);
  assert.deepEqual(plain.must, []);
});

test('an explicit guide with its own activities leaves the steps to the Work lifecycle', () => {
  const guide = guideOf({
    id: 'explicit',
    kind: 'guide',
    steps: [{ id: 'discovery', phase: 'discover' }],
    milestones: [{ id: 'received' }, { id: 'done', subject: 'the artifact', evidence: 'receipt', acceptedBy: 'verify' }],
    activities: [{ id: 'work', entry: ['received'], produces: ['done'], effects: 'writes', operation: 'discovery/judge', unit: { pattern: 'reviewed' } }],
    decisions: [
      { at: 'received', should: 'work', reason: 'it is the cheapest route', mayInstead: ['ask'] },
      { at: 'done', listedRoutesOnly: true },
    ],
    must: [{ id: 'receipt', guard: 'verify-receipt', subject: 'done', reason: 'a claim is not a receipt' }],
    unenforced: [{ id: 'taste', becomes: 'a reviewer verdict' }],
    frameDefaults: { dispatches: 'set-at-approval', mutatingDispatches: 1, fallbackPerSeat: 2, deviationsBeforeAsk: 2, rigorFloor: 'standard' },
    closure: ['done'],
  });
  assert.equal(guide.kind, 'guide');
  assert.deepEqual(guide.activities.map((a) => a.id), ['work']);
  assert.deepEqual(guide.milestones.map((m) => m.id), ['received', 'done']);
  assert.deepEqual(guide.decisions.map((d) => [d.at, d.listedRoutesOnly]), [['received', false], ['done', true]]);
  assert.deepEqual(guide.decisions[0].should, ['work']);
});

test('the coding domain registry walks the four lifecycle steps and its compiled file carries the guide part', () => {
  assert.deepEqual(domainSteps(getDomain('coding')), ['discovery', 'exploring', 'planning', 'executing']);
  const compiled = compileDomain(path.join(ROOT, 'domains', 'coding'));
  assert.ok(compiled.workflows.feature.activities.length > 0, 'the compiled file carries the guide part');
});

test('a MUST naming a guard outside the catalog is refused and pointed at unenforced', () => {
  refuses(stepWorkflow({ must: [{ id: 'taste', guard: 'tasteful-architecture', reason: 'beauty' }] }), /must\[0\] \("taste"\) names guard "tasteful-architecture".*"unenforced"/s);
  refuses(stepWorkflow({ must: [{ id: 'no-guard', reason: 'beauty' }] }), /names no guard.*no guard, no MUST/s);
  refuses(stepWorkflow({ must: [{ id: 'x', guard: 'platform:vibes', reason: 'r' }] }), /platform:vibes/);
  assert.ok(guideOf(stepWorkflow({ must: [{ id: 'g2', guard: 'platform:g2', reason: 'the platform already checks it' }] })).must[0].guard === 'platform:g2');
});

test('a MUST needs a reason and, for a milestone check, an existing milestone', () => {
  refuses(stepWorkflow({ must: [{ id: 'x', guard: 'human-consent', subject: 'a.settled' }] }), /needs a "reason"/);
  refuses(stepWorkflow({ must: [{ id: 'x', guard: 'human-consent', reason: 'r' }] }), /needs "subject"/);
  refuses(stepWorkflow({ must: [{ id: 'x', guard: 'human-consent', subject: 'nowhere', reason: 'r' }] }), /unknown milestone "nowhere"/);
});

test('expression fields are refused by name anywhere in the guide', () => {
  for (const key of ['when', 'if', 'expr', 'condition']) {
    refuses(stepWorkflow({ must: [{ id: 'x', guard: 'frame-allowance', reason: 'r', [key]: 'a == b' }] }), new RegExp(`has "${key}": a guide holds no expressions`));
  }
  refuses(stepWorkflow({ decisions: [{ at: 'a.settled', when: 'tests green' }] }), /has "when"/);
});

test('listedRoutesOnly belongs to a decision point only', () => {
  refuses(stepWorkflow({ milestones: [{ id: 'm', listedRoutesOnly: true }] }), /milestones\[0\] has "listedRoutesOnly", which only a decision point may carry/);
  refuses(stepWorkflow({ decisions: [{ at: 'a.settled', should: [{ route: 'x', listedRoutesOnly: true }], reason: 'r' }] }), /listedRoutesOnly/);
  refuses(stepWorkflow({ must: [{ id: 'x', guard: 'frame-allowance', reason: 'r', listedRoutesOnly: true }] }), /must\[0\] has "listedRoutesOnly"/);
  assert.equal(guideOf(stepWorkflow({ decisions: [{ at: 'a.settled', listedRoutesOnly: false }] })).decisions.at(-1).listedRoutesOnly, false);
});

test('a frame default sets a rigor floor, never a ceiling, and every count is a count', () => {
  const frame = { dispatches: 2, mutatingDispatches: 0, fallbackPerSeat: 2, deviationsBeforeAsk: 1, rigorFloor: 'standard' };
  assert.deepEqual(guideOf(stepWorkflow({ frameDefaults: frame })).frameDefaults, frame);
  refuses(stepWorkflow({ frameDefaults: { ...frame, rigorCeiling: 'high' } }), /never a ceiling/);
  refuses(stepWorkflow({ frameDefaults: { ...frame, dispatches: -1 } }), /dispatches must be a non-negative integer/);
  refuses(stepWorkflow({ frameDefaults: { ...frame, rigorFloor: 'extreme' } }), /rigorFloor must be one of/);
  refuses(stepWorkflow({ frameDefaults: { dispatches: 1 } }), /needs "mutatingDispatches"/);
});

test('activities, decisions and the closure may only name milestones that exist', () => {
  const explicit = (activity) => ({ id: 'bad', kind: 'guide', milestones: [{ id: 'm' }], activities: [{ effects: 'none', ...activity }], steps: [{ id: 's' }] });
  refuses(explicit({ id: 'x', entry: ['ghost'], produces: ['m'] }), /entry names unknown milestone "ghost"/);
  refuses(explicit({ id: 'x', entry: ['m'], produces: ['ghost'] }), /produces unknown milestone "ghost"/);
  refuses({ id: 'bad', kind: 'guide', steps: [{ id: 's' }], milestones: [{ id: 'm' }], activities: [{ id: 'x', entry: ['m'] }] }, /effects must be one of/);
  refuses(stepWorkflow({ decisions: [{ at: 'ghost' }] }), /is at unknown milestone "ghost"/);
  refuses(stepWorkflow({ decisions: [{ at: 'a.settled', should: 'x' }] }), /has a SHOULD route and needs a "reason"/);
  refuses(stepWorkflow({ closure: ['ghost'] }), /closure names unknown milestone "ghost"/);
  refuses(stepWorkflow({ kind: 'script' }), /kind must be one of \[playbook, guide\]/);
});

test('a run records the normalised guide in its start snapshot', async () => {
  const repo = makeFixtureDir('fgos-guide-snapshot-');
  made.push(repo);
  execFileSync('git', ['init', '-b', 'main'], { cwd: repo, stdio: 'ignore' });
  execFileSync('git', ['-c', 'user.name=Guide Test', '-c', 'user.email=guide@test.local', 'commit', '--allow-empty', '-m', 'fixture'], { cwd: repo, stdio: 'ignore' });
  const raw = {
    id: 'snapshot-test',
    steps: [{ id: 'only' }],
    must: [{ id: 'blind', guard: 'independence-blind', subject: 'only.settled', reason: 'independent seats' }],
  };
  const workflow = validateWorkflow(raw);
  fs.mkdirSync(path.join(repo, 'core', 'workflows'), { recursive: true });
  fs.writeFileSync(path.join(repo, 'core', 'workflows', 'snapshot-test.json'), JSON.stringify(raw));
  const started = spawnFgos(path.resolve(ROOT, 'bin/fgos.mjs'), ['workflow', 'start', 'snapshot-test', '--foreground', '--json', '--dir', repo], { cwd: repo, encoding: 'utf8' });
  assert.equal(started.status, 0, started.stderr);
  const state = JSON.parse(started.stdout).data;
  assert.equal(state.status, 'completed');
  const [start] = eventsOf({ repoRoot: repo, caseId: state.workflowRunId });
  assert.equal(start.type, 'workflow.start');
  assert.deepEqual(start.payload.workflow.guide, JSON.parse(JSON.stringify(workflow.guide)));
  assert.deepEqual(start.payload.workflow.guide.must.map((m) => m.guard), ['independence-blind']);
});
