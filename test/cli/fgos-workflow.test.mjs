import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import fs from 'node:fs';
import os from 'node:os';
import { execFileSync } from 'node:child_process';
import { compileWorkflows } from '../helpers/compile-workflows.mjs';
import { writeTrivialWorkflow } from '../helpers/trivial-workflow.mjs';
import { spawnFgos } from '../helpers/cli-entry.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

test('workflow start repeats context-ref into one persisted field and refuses malformed values', (t) => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-context-cli-'));
  t.after(() => fs.rmSync(tmp, { recursive: true, force: true }));
  execFileSync('git', ['init', '-b', 'main'], { cwd: tmp, stdio: 'ignore' });
  execFileSync('git', ['-c', 'user.name=Test', '-c', 'user.email=test@example.invalid', 'commit', '--allow-empty', '-m', 'fixture'], { cwd: tmp, stdio: 'ignore' });
  fs.mkdirSync(path.join(tmp, 'core', 'workflows'), { recursive: true });
  fs.writeFileSync(path.join(tmp, 'core', 'workflows', 'context.json'), JSON.stringify({
    id: 'context', steps: [{ id: 'entry', gate: { kind: 'human', question: 'Start?' } }],
  }));
  compileWorkflows(tmp);
  const invoke = (refs) => spawnFgos(['workflow', 'start', 'context', '--foreground', '--dir', tmp, ...refs], { cwd: tmp, encoding: 'utf8' });
  const result = invoke(['--context-ref', 'owner.txt', '--context-ref', 'unit-run:unit-1/producer']);
  assert.equal(result.status, 0, result.stderr);
  const state = JSON.parse(result.stdout).data;
  assert.deepEqual(state.contextRefs, ['owner.txt', 'unit-run:unit-1/producer']);
  const first = JSON.parse(fs.readFileSync(path.join(tmp, '.fgos', 'workflow-runs', state.workflowRunId, 'events.jsonl'), 'utf8').split('\n')[0]);
  assert.deepEqual(first.payload.contextRefs, state.contextRefs);
  for (const refs of [['--context-ref'], ['--context-ref', '../escape'], ['--context-ref', 'ok.txt', '--context-ref']]) {
    const refused = invoke(refs);
    assert.notEqual(refused.status, 0);
    assert.match(refused.stderr, /contextRefs/);
  }
});

test('workflow start --units refuses a second definition source, --seats and a bad --effort before any run exists', (t) => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-units-cli-'));
  t.after(() => fs.rmSync(tmp, { recursive: true, force: true }));
  execFileSync('git', ['init', '-b', 'main'], { cwd: tmp, stdio: 'ignore' });
  execFileSync('git', ['-c', 'user.name=Test', '-c', 'user.email=test@example.invalid', 'commit', '--allow-empty', '-m', 'fixture'], { cwd: tmp, stdio: 'ignore' });
  const units = path.join(tmp, 'units.json');
  fs.writeFileSync(units, JSON.stringify([{ id: 'u', objective: 'Read', capability: 'docs:write' }]));
  const invoke = (args) => spawnFgos(['workflow', 'start', ...args, '--foreground', '--dir', tmp], { cwd: tmp, encoding: 'utf8' });

  const cases = [
    [['delphi', '--units', units], /exactly one of <workflowId> or --units <file>/],
    [[], /exactly one of/],
    [['--units', units, '--seats', 'a|b|c'], /cannot be used with --units/],
    [['--units', units, '--effort', 'turbo'], /reasoningEffort "turbo"/],
    [['--units', path.join(tmp, 'missing.json')], /units file not readable/],
  ];
  for (const [args, expected] of cases) {
    const refused = invoke(args);
    assert.notEqual(refused.status, 0, args.join(' '));
    assert.match(refused.stderr, expected, args.join(' '));
  }
  assert.equal(fs.existsSync(path.join(tmp, '.fgos', 'workflow-runs')), false, 'no run was created');
});

test('workflow status carries the case block, a finished Playbook case has closed itself, and --frame only narrows', (t) => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-close-cli-'));
  t.after(() => fs.rmSync(tmp, { recursive: true, force: true }));
  execFileSync('git', ['init', '-b', 'main'], { cwd: tmp, stdio: 'ignore' });
  execFileSync('git', ['-c', 'user.name=Test', '-c', 'user.email=test@example.invalid', 'commit', '--allow-empty', '-m', 'fixture'], { cwd: tmp, stdio: 'ignore' });
  const workflowId = writeTrivialWorkflow(tmp);
  const invoke = (...args) => spawnFgos(['workflow', ...args, '--dir', tmp], { cwd: tmp, encoding: 'utf8' });

  const started = invoke('start', workflowId, '--foreground');
  assert.equal(started.status, 0, started.stderr);
  const id = JSON.parse(started.stdout).data.workflowRunId;

  const status = JSON.parse(invoke('status', id).stdout).data;
  assert.equal(status.case.kind, 'playbook');
  assert.equal(status.advance.running, false, 'status prints the advance block');
  assert.ok(status.advance.logPath.endsWith('advance.log'));
  // A Playbook case that ran to a pass closed itself; the close verb agrees and says so.
  assert.equal(status.case.open, false);
  assert.equal(status.case.milestones['only-step.settled'].state, 'achieved');
  assert.deepEqual(Object.keys(status.case.routes), ['points', 'unlisted']);
  assert.deepEqual(status.bindingsJudgment, { sound: true, problems: [] }, 'status prints the bindings judgment of the case');
  const missing = invoke('status', 'wf-run-0000-missing');
  assert.notEqual(missing.status, 0);
  assert.match(missing.stderr, /not found/);
  const closed = invoke('close', id, '--reason', 'finished');
  assert.notEqual(closed.status, 0);
  assert.match(closed.stderr, /already closed/);

  const widened = invoke('start', workflowId, '--frame', 'dispatches=1', '--foreground');
  assert.notEqual(widened.status, 0);
  assert.match(widened.stderr, /states none/, 'a guide with no frame defaults has nothing to narrow');
});

// Recorded from the Node verbs before the port (3j): a resume keeps the run's timeout, account and seats, and a run
// no step of which failed on infrastructure has nothing to reopen but advances again.
test('workflow resume refuses --timeout, --account and other --seats, and a finished run resumes to its state', (t) => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-wf-resume-'));
  t.after(() => fs.rmSync(tmp, { recursive: true, force: true }));
  execFileSync('git', ['init', '-b', 'main'], { cwd: tmp, stdio: 'ignore' });
  execFileSync('git', ['-c', 'user.name=Test', '-c', 'user.email=test@example.invalid', 'commit', '--allow-empty', '-m', 'fixture'], { cwd: tmp, stdio: 'ignore' });
  const workflowId = writeTrivialWorkflow(tmp);
  const invoke = (...args) => spawnFgos(['workflow', ...args, '--dir', tmp], { cwd: tmp, encoding: 'utf8' });
  const started = invoke('start', workflowId, '--foreground');
  assert.equal(started.status, 0, started.stderr);
  const id = JSON.parse(started.stdout).data.workflowRunId;
  assert.match(id, /^wf-run-\d+-[0-9a-f]{8}$/);

  for (const [args, expected] of [
    [['--timeout', '5m'], /--timeout cannot change a resumed workflow run: it keeps the timeout it was started with/],
    [['--account', 'openai/x'], /--account cannot change a resumed workflow run: it keeps the account its seats were bound to/],
    [['--seats', 'skeptic|optimist|realist'], /started with no --seats; resume refuses different --seats \(given "skeptic\|optimist\|realist"\)/],
  ]) {
    const refused = invoke('resume', id, ...args);
    assert.equal(refused.status, 4, `${args.join(' ')}: ${refused.stderr}`);
    assert.match(refused.stderr, expected);
  }
  const missing = invoke('resume');
  assert.equal(missing.status, 4);
  assert.match(missing.stderr, /workflow resume requires a workflowRunId: fgos workflow resume <id>/);
  const resumed = invoke('resume', id, '--foreground');
  assert.equal(resumed.status, 0, resumed.stderr);
  assert.equal(JSON.parse(resumed.stdout).data.status, 'completed');
});

test('workflow prune is a dry run until --apply, refuses a malformed age, and a young case stays at the default age', (t) => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-wf-prune-'));
  t.after(() => fs.rmSync(tmp, { recursive: true, force: true }));
  execFileSync('git', ['init', '-b', 'main'], { cwd: tmp, stdio: 'ignore' });
  execFileSync('git', ['-c', 'user.name=Test', '-c', 'user.email=test@example.invalid', 'commit', '--allow-empty', '-m', 'fixture'], { cwd: tmp, stdio: 'ignore' });
  const workflowId = writeTrivialWorkflow(tmp);
  // boundary: the verb door and its flag parsing (--older-than, --apply) are only observable through the real CLI.
  const invoke = (...args) => spawnFgos(['workflow', ...args, '--dir', tmp], { cwd: tmp, encoding: 'utf8' });
  const started = invoke('start', workflowId, '--foreground');
  assert.equal(started.status, 0, started.stderr);
  const id = JSON.parse(started.stdout).data.workflowRunId;
  const caseDir = path.join(tmp, '.fgos', 'workflow-runs', id);

  const young = JSON.parse(invoke('prune').stdout).data;
  assert.equal(young.applied, false);
  assert.deepEqual(young.cases, []);
  assert.equal(fs.existsSync(caseDir), true, 'a case that closed just now is younger than the default age');

  const dry = JSON.parse(invoke('prune', '--older-than', '0d').stdout).data;
  assert.deepEqual(dry.cases, [id]);
  assert.equal(fs.existsSync(caseDir), true, 'a dry run removes nothing');

  const bad = invoke('prune', '--older-than', 'soon');
  assert.notEqual(bad.status, 0);
  assert.match(bad.stderr, /whole number of days/);

  const applied = JSON.parse(invoke('prune', '--older-than', '0d', '--apply').stdout).data;
  assert.equal(applied.applied, true);
  assert.deepEqual(applied.cases, [id]);
  assert.equal(fs.existsSync(caseDir), false);
});
