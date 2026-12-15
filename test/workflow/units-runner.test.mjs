// test/workflow/units-runner.test.mjs — Running a units file: unit prefer/persona, --effort,
// out-of-scope writes, and chaining a writing unit onto the branch of the writing unit it builds on.

import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { ensureScriptAddon } from '../../scripts/lib/git-ports.mjs';
import { activateGitFixture } from '../helpers/git-fixture.mjs';
import { execFileSync } from 'node:child_process';
import { fgosProcess } from '../helpers/cli-entry.mjs';

import { startWorkflow, resumeWorkflow, answerWorkflow } from '../../src/workflow/index.mjs';
import { statusWorkflow } from '../helpers/workflow-status.mjs';
import { validateWorkflow } from '../../src/workflow/definition.mjs';
import { readWorkflowEvents } from '../../src/workflow/store.mjs';
import { resolveLock } from '../../src/holder-lock/index.mjs';
import { seedFileLocalBwrapRegistry } from '../runner/confinement-registry-fixture.helper.mjs';
import { makeFixtureDir } from '../helpers/fixture-dir.mjs';
import { answerWorkflowAsOwner } from '../helpers/owner-and-agent-callers.mjs';
import { moveMachineKeysTo, writeAccountsFile, writeProjectConfig, readProjectConfig } from '../helpers/config-fixture.mjs';

/** `execFileSync` of an fgos call on the entry that answers it. */
const execFgos = (args, options) => {
  const { command, args: argv, env } = fgosProcess(path.resolve('bin/fgos.mjs'), args, options?.env ?? process.env);
  return execFileSync(command, argv, { ...options, env });
};

ensureScriptAddon();
seedFileLocalBwrapRegistry();
if (!process.env.XDG_STATE_HOME) {
  process.env.XDG_STATE_HOME = makeFixtureDir('fgos-state-');
}

// makeFixtureDir removes these at exit (FGOS_KEEP_TEST_FIXTURES=1 keeps them for debugging).
const fixtures = [];

const git = (cwd, args) => execFileSync('git', args, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();

// A worker that writes every file its brief names as WRITE:<path> (with the content "<path>
// written"), and reports the files named EXPECT:<path> that it found in its worktree.
const WORKER = `
import fs from 'node:fs';
import path from 'node:path';
const prompt = process.argv.slice(2).join(' ');
// Only the producer writes; a reviewer reads the same objective and must leave the worktree alone.
const ownResult = /Write structured JSON to (\\S+result-1\\.json)/.exec(prompt)?.[1] ?? '';
const producer = ownResult.includes('/producer/');
for (const m of producer ? prompt.matchAll(/WRITE:(\\S+)/g) : []) {
  fs.mkdirSync(path.dirname(m[1]), { recursive: true });
  fs.writeFileSync(m[1], m[1] + ' written\\n');
}
const seen = [...prompt.matchAll(/EXPECT:(\\S+)/g)].map((m) => m[1]).filter((f) => fs.existsSync(f));
const effortAt = process.argv.indexOf('--effort');
const effort = effortAt === -1 ? 'none' : process.argv[effortAt + 1];
const match = /Write structured JSON to (\\S+result-1\\.json)/.exec(prompt);
if (match) {
  const claimDir = path.dirname(match[1]);
  const outbox = path.join(claimDir, 'worker-output', 'outbox');
  const runDir = fs.existsSync(outbox) ? outbox : claimDir;
  fs.mkdirSync(runDir, { recursive: true });
  fs.writeFileSync(path.join(runDir, 'report-1.md'), '# Report\\nThe assigned work was carried out and checked in full. Seen: ' + seen.join(',') + '\\n');
  fs.writeFileSync(path.join(runDir, 'result-1.json'), JSON.stringify({ status: 'done', summary: 'Seen: ' + (seen.join(',') || 'none') + ' Effort: ' + effort, assessment: { verdict: 'pass' } }));
}
`;

// With effortCli the executor's command is a script named "agy", a CLI fgOS knows how to hand a
// reasoning effort to (--effort <level>), so a requested effort is really rendered into argv.
function setupRepo({ effortCli = false } = {}) {
  const tmp = makeFixtureDir('fgos-units-run-');
  fixtures.push(tmp);
  execFileSync('git', ['init', '-b', 'main'], { cwd: tmp, stdio: 'ignore' });
  execFileSync('git', ['config', 'user.name', 'Units Test'], { cwd: tmp, stdio: 'ignore' });
  execFileSync('git', ['config', 'user.email', 'units@test.local'], { cwd: tmp, stdio: 'ignore' });
  fs.writeFileSync(path.join(tmp, 'README.md'), '# Units\n');
  fs.writeFileSync(path.join(tmp, '.gitignore'), '.fgos/\nworker.mjs\n*-bin\n');
  execFileSync('git', ['add', 'README.md', '.gitignore'], { cwd: tmp, stdio: 'ignore' });
  execFileSync('git', ['commit', '-m', 'initial'], { cwd: tmp, stdio: 'ignore' });
  activateGitFixture(tmp);

  const worker = path.join(tmp, 'worker.mjs');
  fs.writeFileSync(worker, WORKER);
  fs.mkdirSync(path.join(tmp, '.fgos'), { recursive: true });
  let command = process.execPath;
  let args = [worker, '{prompt}'];
  if (effortCli) {
    command = path.join(tmp, '.fgos', 'bin', 'agy');
    fs.mkdirSync(path.dirname(command), { recursive: true });
    fs.writeFileSync(command, `#!${process.execPath}\n${WORKER}`, { mode: 0o755 });
    args = ['{prompt}'];
  }
  writeProjectConfig(tmp, {
    runner: {
      defaultExecutor: 'test-node',
      defaults: { tier: 'standard' },
      modelPolicies: { node: { standard: 'node-std' } },
      executors: {
        'test-node': {
          kind: 'agent',
          description: 'Test node executor',
          allowCrossProvider: true,
          providerModel: 'node',
          invocations: [{ id: 'cli-default', via: 'cli', adapter: 'cli-spawn', confinement: { backend: 'bwrap' }, command, args, credentialStore: { use: 'node', homeEnv: 'ACCOUNT_HOME', files: ['login'] } }],
        },
      },
      capabilities: { 'docs:write': { prefer: [{ executor: 'test-node' }], rigor: 'standard', tier: 'standard' } },
      patterns: { seatBinding: { schema: 1 } },
      loops: { reviewed: { maxRounds: 1, checkersByRigor: { standard: ['reviewer'] } } },
    },
  });
  return tmp;
}

// A reviewed unit needs its reviewer in another provider family than its producer: two executors
// whose commands are differently named links to node, both preferred for every capability.
function useTwoFamilies(tmp) {
  const cfg = readProjectConfig(tmp);
  const worker = path.join(tmp, 'worker.mjs');
  cfg.runner.executors = {};
  for (const name of ['alpha', 'beta']) {
    const command = path.join(tmp, `${name}-bin`);
    fs.symlinkSync(process.execPath, command);
    const args = [worker, '{prompt}'];
    cfg.runner.executors[name] = {
      kind: 'agent', allowCrossProvider: true,   providerModel: name,
      invocations: [{ id: 'cli-default', via: 'cli', adapter: 'cli-spawn', confinement: { backend: 'bwrap' }, command, args }],
    };
    cfg.runner.modelPolicies[name] = { nano: `${name}-nano`, standard: `${name}-std`, advanced: `${name}-adv`, flagship: `${name}-flagship`, frontier: `${name}-frontier` };
  }
  cfg.runner.defaultExecutor = 'alpha';
  cfg.runner.capabilities['docs:write'].prefer = [{ executor: 'alpha' }, { executor: 'beta' }];
  writeProjectConfig(tmp, cfg);
}

function unitsFile(tmp, units) {
  const file = path.join(tmp, '.fgos', `units-${fixtures.length}-${Date.now()}.json`);
  fs.writeFileSync(file, JSON.stringify({ units }));
  return file;
}

const unitRecordOf = (tmp, unitRunId) => JSON.parse(fs.readFileSync(path.join(tmp, '.fgos', 'assignments', unitRunId, 'unit.json'), 'utf8'));
const producerAssignment = (tmp, unitRunId) => JSON.parse(fs.readFileSync(path.join(tmp, '.fgos', 'assignments', unitRunId, 'producer', '1', 'assignment.json'), 'utf8'));
const opts = (tmp) => ({ repoRoot: tmp, cwd: tmp, worktree: tmp });

test('a units file runs through startWorkflow, and a unit\'s prefer and persona reach the Unit it runs', async () => {
  const tmp = setupRepo();
  const file = unitsFile(tmp, [
    { id: 'look', objective: 'Read the readme', capability: 'docs:write', prefer: ['test-node'], persona: 'code-reviewer' },
  ]);
  const state = await startWorkflow({ unitsPath: file, ...opts(tmp) });
  assert.equal(state.status, 'completed', JSON.stringify(state.steps));
  assert.match(state.workflowId, /^units\//);

  const unitRunId = state.steps.look.units.look.unitRunId;
  const record = unitRecordOf(tmp, unitRunId);
  assert.deepEqual(record.unit.prefer, ['test-node']);
  assert.equal(record.unit.persona, 'code-reviewer');
  // bind() chose from the unit's own prefer and took its persona, no override involved.
  const provenance = producerAssignment(tmp, unitRunId).binding.provenance;
  assert.deepEqual(provenance.executor, { value: 'test-node', source: 'unit-prefer' });
  assert.deepEqual(provenance.persona, { value: 'code-reviewer', source: 'unit' });
  assert.deepEqual(record.overrides, []);
  // A run without --seats still says who served its seat, read from the binding on the ledger; no account was pinned.
  const served = statusWorkflow(state.workflowRunId, opts(tmp)).seatProviders;
  assert.equal(served.length, 1);
  assert.equal(served[0].executor, 'test-node');
  assert.equal(served[0].account, null);
});

test('an effort level outside the canonical ones is refused before any run exists', async () => {
  const tmp = setupRepo();
  const workflow = validateWorkflow({ id: 'effort-bad', steps: [{ id: 's', units: [{ id: 'u', template: { capability: 'docs:write', objective: 'x' } }] }] });
  await assert.rejects(() => startWorkflow({ workflow, effort: 'turbo', ...opts(tmp) }), /reasoningEffort "turbo"/);
  assert.equal(fs.existsSync(path.join(tmp, '.fgos', 'workflow-runs')), false);
});

test('a unit that wrote outside its writes ends findings and its branch is not integrated', async () => {
  const tmp = setupRepo();
  const workflow = validateWorkflow({
    id: 'stray',
    steps: [
      { id: 'w', units: [{ id: 'w', template: { capability: 'docs:write', objective: 'WRITE:a.txt WRITE:stray.txt', writes: ['a.txt'] } }] },
    ],
  });
  const state = await startWorkflow({ workflow, ...opts(tmp) });
  const unit = state.steps.w.units.w;
  assert.equal(unit.outcome, 'findings', JSON.stringify(unit));
  assert.deepEqual(unit.outOfScope, ['stray.txt']);
  assert.equal(state.status, 'failed');
  assert.match(state.steps.w.reason, /out-of-scope-writes/);
  assert.equal(fs.existsSync(path.join(tmp, 'a.txt')), false, 'nothing reached the trunk');
});

test('a writing unit that builds on one writing unit starts from that unit\'s branch; status lists both branches', async () => {
  const tmp = setupRepo();
  const file = unitsFile(tmp, [
    { id: 'w-a', objective: 'WRITE:a.txt', capability: 'docs:write', writes: ['a.txt'] },
    { id: 'read', objective: 'Read only', capability: 'docs:write', dependsOn: ['w-a'] },
    { id: 'w-b', objective: 'WRITE:b.txt EXPECT:a.txt', capability: 'docs:write', writes: ['b.txt'], dependsOn: ['read'] },
  ]);
  const state = await startWorkflow({ unitsPath: file, ...opts(tmp) });
  assert.equal(state.status, 'completed', JSON.stringify(state.steps));

  const a = state.steps['w-a'].units['w-a'];
  const b = state.steps['w-b'].units['w-b'];
  assert.ok(a.branch && b.branch && a.worktreePath && b.worktreePath);
  assert.equal(b.baseRef, a.branch, 'the base of w-b is the branch of w-a');
  assert.equal(b.baseSha, git(tmp, ['rev-parse', a.branch]));
  assert.equal(a.baseRef, 'HEAD');
  // w-b saw a.txt while it ran, and its branch carries the commit of w-a under its own.
  assert.match(b.results.at(-1).runResult.agentClaim.summary, /Seen: a\.txt/);
  assert.equal(git(tmp, ['merge-base', '--is-ancestor', a.branch, b.branch]) === '', true);
  assert.deepEqual(git(tmp, ['show', '--name-only', '--format=', b.branch]).split('\n'), ['b.txt']);
  // Nothing was merged into the trunk; the user merges the branch at the end of the chain.
  assert.equal(fs.existsSync(path.join(tmp, 'a.txt')), false);

  const status = statusWorkflow(state.workflowRunId, { repoRoot: tmp, cwd: tmp });
  assert.deepEqual(status.writeBranches.map((e) => [e.unitId, e.branch, e.baseRef]), [
    ['w-a', a.branch, 'HEAD'],
    ['w-b', b.branch, a.branch],
  ]);
  assert.deepEqual(state.writeBranches, status.writeBranches);
});

test('a writing unit that builds on two writing units is refused at start, before any run exists', async () => {
  const tmp = setupRepo();
  const file = unitsFile(tmp, [
    { id: 'w-a', objective: 'WRITE:a.txt', capability: 'docs:write', writes: ['a.txt'] },
    { id: 'w-b', objective: 'WRITE:b.txt', capability: 'docs:write', writes: ['b.txt'] },
    { id: 'w-c', objective: 'WRITE:c.txt', capability: 'docs:write', writes: ['c.txt'], dependsOn: ['w-a', 'w-b'] },
  ]);
  await assert.rejects(() => startWorkflow({ unitsPath: file, ...opts(tmp) }), /w-c.*w-a.*w-b.*merge these units into one, or make one depend on the other/s);
  assert.equal(fs.existsSync(path.join(tmp, '.fgos', 'workflow-runs')), false);

  // Building on a chain (w-c on w-b on w-a) is one writing unit, the nearest one.
  const chain = unitsFile(tmp, [
    { id: 'w-a', objective: 'WRITE:a.txt', capability: 'docs:write', writes: ['a.txt'] },
    { id: 'w-b', objective: 'WRITE:b.txt', capability: 'docs:write', writes: ['b.txt'], dependsOn: ['w-a'] },
    { id: 'w-c', objective: 'WRITE:c.txt EXPECT:a.txt EXPECT:b.txt', capability: 'docs:write', writes: ['c.txt'], dependsOn: ['w-a', 'w-b'] },
  ]);
  const state = await startWorkflow({ unitsPath: chain, ...opts(tmp) });
  assert.equal(state.status, 'completed', JSON.stringify(state.steps));
  assert.equal(state.steps['w-c'].units['w-c'].baseRef, state.steps['w-b'].units['w-b'].branch);
  assert.match(state.steps['w-c'].units['w-c'].results.at(-1).runResult.agentClaim.summary, /Seen: a\.txt,b\.txt/);
});

test('a file outside the scope is found by its real name, so a non-ASCII name inside the scope passes', async () => {
  const tmp = setupRepo();
  const workflow = validateWorkflow({
    id: 'unicode',
    steps: [{ id: 'w', units: [{ id: 'w', template: { capability: 'docs:write', objective: 'WRITE:docs/résumé.md', writes: ['docs/**'] } }] }],
  });
  const state = await startWorkflow({ workflow, ...opts(tmp) });
  assert.equal(state.status, 'completed', JSON.stringify(state.steps.w));
  assert.equal(state.steps.w.units.w.outOfScope, undefined);
});

test('an out-of-scope file left uncommitted on a writer does not hold back the clean writer built on its branch', async () => {
  const tmp = setupRepo();
  useTwoFamilies(tmp);
  const workflow = validateWorkflow({
    id: 'leak',
    steps: [
      { id: 'a', units: [{ id: 'w-a', template: { capability: 'docs:write', pattern: 'reviewed', acceptOutcomes: ['pass', 'findings'], objective: 'WRITE:a.txt WRITE:stray.txt', writes: ['a.txt'] } }] },
      { id: 'b', dependsOn: ['a'], units: [{ id: 'w-b', template: { capability: 'docs:write', pattern: 'reviewed', acceptOutcomes: ['pass', 'findings'], objective: 'WRITE:b.txt', writes: ['b.txt'] } }] },
    ],
  });
  const state = await startWorkflow({ workflow, ...opts(tmp) });
  assert.equal(state.steps.a.units['w-a'].outcome, 'findings', JSON.stringify(state.steps.a));
  assert.deepEqual(state.steps.a.units['w-a'].outOfScope, ['stray.txt']);
  // The runner commits only the write scope, so stray.txt never reached w-a's branch: w-b, built on
  // that branch, carries nothing out of scope, passes, and its branch holds the in-scope work under it.
  assert.equal(git(tmp, ['show', '--name-only', '--format=', state.steps.a.units['w-a'].branch]), 'a.txt');
  assert.equal(state.steps.b.units['w-b'].outOfScope, undefined);
  assert.equal(state.steps.b.units['w-b'].outcome, 'pass');
  assert.equal(state.status, 'completed', JSON.stringify(state.steps.b));
  const bBranch = state.steps.b.units['w-b'].branch;
  assert.equal(git(tmp, ['show', `${bBranch}:b.txt`]), 'b.txt written');
  assert.equal(git(tmp, ['show', `${bBranch}:a.txt`]), 'a.txt written');
  assert.throws(() => git(tmp, ['show', `${bBranch}:stray.txt`]), 'the stray file never reached the branch');
});

test('a units file refuses a unit id that cannot name a branch, and --seats with a units file', async () => {
  const tmp = setupRepo();
  await assert.rejects(
    () => startWorkflow({ unitsPath: unitsFile(tmp, [{ id: 'fix login', objective: 'x', capability: 'docs:write' }]), ...opts(tmp) }),
    /unit id "fix login"/,
  );
  await assert.rejects(
    () => startWorkflow({ unitsPath: unitsFile(tmp, [{ id: 'fix.', objective: 'x', capability: 'docs:write' }]), ...opts(tmp) }),
    /unit id "fix\."/,
  );
  await assert.rejects(
    () => startWorkflow({ unitsPath: unitsFile(tmp, [{ id: 'u', objective: 'x', capability: 'docs:write' }]), seats: ['a', 'b', 'c'], ...opts(tmp) }),
    /seats.*units file/,
  );
  assert.equal(fs.existsSync(path.join(tmp, '.fgos', 'workflow-runs')), false);
});

test('a writer whose base writer has no branch fails instead of starting from HEAD', async () => {
  const tmp = setupRepo();
  const workflow = validateWorkflow({
    id: 'lost-base',
    steps: [
      { id: 'a', units: [{ id: 'w-a', template: { capability: 'docs:write', objective: 'WRITE:a.txt', writes: ['a.txt'] } }] },
      { id: 'gate', dependsOn: ['a'], gate: { kind: 'human', question: 'Go?' } },
      { id: 'b', dependsOn: ['gate'], units: [{ id: 'w-b', template: { capability: 'docs:write', objective: 'WRITE:b.txt', writes: ['b.txt'] } }] },
    ],
  });
  const parked = await startWorkflow({ workflow, ...opts(tmp) });
  assert.equal(parked.status, 'parked');
  const branchA = parked.steps.a.units['w-a'].branch;
  execFileSync('git', ['worktree', 'remove', '--force', parked.steps.a.units['w-a'].worktreePath], { cwd: tmp });
  execFileSync('git', ['branch', '-D', branchA], { cwd: tmp });
  const state = await answerWorkflowAsOwner(parked.workflowRunId, { stepId: 'gate', answer: 'yes', approved: true, ...opts(tmp) });
  assert.equal(state.status, 'failed');
  assert.match(state.steps.b.reason, new RegExp(`base branch "${branchA}"`));
});

test('a preset or plan writer that builds on two writers keeps starting from HEAD; only a units file is refused', async () => {
  const tmp = setupRepo();
  const workflow = validateWorkflow({
    id: 'two-bases',
    steps: [
      { id: 'a', units: [{ id: 'w-a', template: { capability: 'docs:write', objective: 'WRITE:a.txt', writes: ['a.txt'] } }] },
      { id: 'b', units: [{ id: 'w-b', template: { capability: 'docs:write', objective: 'WRITE:b.txt', writes: ['b.txt'] } }] },
      { id: 'c', dependsOn: ['a', 'b'], units: [{ id: 'w-c', template: { capability: 'docs:write', objective: 'WRITE:c.txt', writes: ['c.txt'] } }] },
    ],
  });
  const state = await startWorkflow({ workflow, ...opts(tmp) });
  assert.equal(state.status, 'completed', JSON.stringify(state.steps));
  assert.equal(state.steps.c.units['w-c'].baseRef, 'HEAD');
});

test('workflow start with invalid --timeout or --account is refused before run exists', async () => {
  const tmp = setupRepo();
  const workflow = validateWorkflow({
    id: 'bad-params',
    steps: [{ id: 's', units: [{ id: 'u', template: { capability: 'docs:write', objective: 'Read' } }] }],
  });

  await assert.rejects(() => startWorkflow({ workflow, timeout: '10h', ...opts(tmp) }), /at most 4h/);
  assert.equal(fs.existsSync(path.join(tmp, '.fgos', 'workflow-runs')), false);

  await assert.rejects(() => startWorkflow({ workflow, account: '', ...opts(tmp) }), /account/);
  assert.equal(fs.existsSync(path.join(tmp, '.fgos', 'workflow-runs')), false);

  await assert.rejects(() => startWorkflow({ workflow, account: 'node/unknown-acct', ...opts(tmp) }), /not configured: pool "node" has no account "unknown-acct"/);
  assert.equal(fs.existsSync(path.join(tmp, '.fgos', 'workflow-runs')), false);

  await assert.rejects(() => startWorkflow({ workflow, account: 'unknown-acct', ...opts(tmp) }), /written pool\/account/);
  assert.equal(fs.existsSync(path.join(tmp, '.fgos', 'workflow-runs')), false);
});

test('workflow with two units on different providers pins account only on matching unit and both run', async () => {
  const tmp = setupRepo();
  const fakeHome = makeFixtureDir('fgos-diff-home-');
  fixtures.push(fakeHome);
  // The account's login store sits beside the project, never around it: a confined launch masks every store.
  const store = makeFixtureDir('fgos-login-store-');
  fixtures.push(store);
  fs.writeFileSync(path.join(store, 'login'), 'token\n');
  fs.mkdirSync(path.join(fakeHome, '.fgos'), { recursive: true });
  writeAccountsFile(path.join(fakeHome, '.fgos'), {
    llmAccounts: {
      alpha: { 'acct-alpha': { label: 'acct-alpha', credentialStore: { alpha: store } } },
    },
  });

  const cfg = readProjectConfig(tmp);
  const worker = path.join(tmp, 'worker.mjs');
  cfg.runner.executors = {};
  for (const name of ['alpha', 'beta']) {
    const command = path.join(tmp, `${name}-bin`);
    if (!fs.existsSync(command)) fs.symlinkSync(process.execPath, command);
    const args = [worker, '{prompt}'];
    cfg.runner.executors[name] = {
      kind: 'agent', allowCrossProvider: true,   providerModel: name,
      invocations: [{ id: 'cli-default', via: 'cli', adapter: 'cli-spawn', confinement: { backend: 'bwrap' }, command, args, credentialStore: { use: name, homeEnv: 'ACCOUNT_HOME', files: ['login'] } }],
    };
    cfg.runner.modelPolicies[name] = { nano: `${name}-nano`, standard: `${name}-std`, advanced: `${name}-adv`, flagship: `${name}-flagship`, frontier: `${name}-frontier` };
  }
  cfg.runner.capabilities = {
    'cap-alpha': { prefer: [{ executor: 'alpha' }], rigor: 'standard', tier: 'standard' },
    'cap-beta': { prefer: [{ executor: 'beta' }], rigor: 'standard', tier: 'standard' },
  };
  writeProjectConfig(tmp, cfg);

  const prevHome = process.env.HOME;
  moveMachineKeysTo(tmp, fakeHome);
  process.env.HOME = fakeHome;
  try {
    const workflow = validateWorkflow({
      id: 'diff-provider-workflow',
      steps: [
        { id: 's1', units: [{ id: 'u1', template: { capability: 'cap-alpha', objective: 'Task 1' } }] },
        { id: 's2', dependsOn: ['s1'], units: [{ id: 'u2', template: { capability: 'cap-beta', objective: 'Task 2' } }] },
      ],
    });
    const state = await startWorkflow({ workflow, account: 'alpha/acct-alpha', ...opts(tmp) });
    assert.equal(state.status, 'completed', JSON.stringify(state.steps));

    const u1RunId = state.steps.s1.units.u1.unitRunId;
    const u2RunId = state.steps.s2.units.u2.unitRunId;

    const b1 = producerAssignment(tmp, u1RunId).binding;
    const b2 = producerAssignment(tmp, u2RunId).binding;

    assert.deepEqual(b1.account, { pool: 'alpha', id: 'acct-alpha' });
    assert.equal(b2.account, undefined);
    // The unit the account did not reach runs unpinned and its seat's binding says why, instead of dropping the pin silently.
    assert.equal(b2.provenance.account.skipped.reason, 'account-pin-other-pool');
    assert.equal(readWorkflowEvents({ repoRoot: tmp, workflowRunId: state.workflowRunId }).some((e) => e.type === 'unit.account-unpinned'), false);
    // Status names the pinned account on the unit it reached and not on the other.
    const rows = statusWorkflow(state.workflowRunId, opts(tmp)).seatProviders;
    assert.equal(rows.find((r) => r.executor === 'alpha').account, 'alpha/acct-alpha');
    assert.notEqual(rows.find((r) => r.executor === 'beta').account, 'alpha/acct-alpha');
  } finally {
    if (prevHome === undefined) delete process.env.HOME;
    else process.env.HOME = prevHome;
  }
});

test('CLI workflow start --units takes --effort, --timeout and --account and reports the write branches, while resume refuses --timeout and --account', async () => {
  const tmp = setupRepo({ effortCli: true });
  const fakeHome = makeFixtureDir('fgos-cli-home-');
  // The account's login store sits beside the project, never around it: a confined launch masks every store.
  const store = makeFixtureDir('fgos-login-store-');
  fixtures.push(store);
  fs.writeFileSync(path.join(store, 'login'), 'token\n');
  fixtures.push(fakeHome);
  fs.mkdirSync(path.join(fakeHome, '.fgos'), { recursive: true });
  writeAccountsFile(path.join(fakeHome, '.fgos'), {
    llmAccounts: {
      node: { 'acct-cli': { label: 'acct-cli', credentialStore: { node: store } } },
    },
  });

  const file = unitsFile(tmp, [
    { id: 'w-u', objective: 'WRITE:out.txt', capability: 'docs:write', writes: ['out.txt'] },
  ]);
  moveMachineKeysTo(tmp, fakeHome);
  const cliEnv = { ...process.env, HOME: fakeHome, USERPROFILE: fakeHome };
  const out = execFgos([
    'workflow', 'start',
    '--units', file,
    '--effort', 'high',
    '--timeout', '90m',
    '--account', 'node/acct-cli',
    '--foreground',
    '--dir', tmp,
  ], { cwd: tmp, env: cliEnv, encoding: 'utf8' });
  const state = JSON.parse(out).data;
  assert.equal(state.status, 'completed');
  assert.equal(state.timeoutMs, 5400000);
  assert.equal(state.account, 'node/acct-cli');
  assert.equal(state.effort, 'high');
  assert.deepEqual(state.writeBranches.map((e) => e.unitId), ['w-u']);
  assert.match(state.steps['w-u'].units['w-u'].results.at(-1).runResult.agentClaim.summary, /Effort: high/);

  // resume with --timeout is refused (the refusals themselves are owned by workflow-runner-resume.test.mjs; this is the wiring proof)
  assert.throws(() => execFgos([
    'workflow', 'resume', state.workflowRunId,
    '--timeout', '2h',
    '--dir', tmp,
  ], { cwd: tmp, env: cliEnv, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }), /--timeout cannot change a resumed workflow run/);
});


test('workflow resume preserves an unknown custody predecessor and redispatches in a fresh worktree', async () => {
  const tmp = setupRepo();
  const file = unitsFile(tmp, [{ id: 'write', objective: 'WRITE:output.txt', capability: 'docs:write', writes: ['output.txt'] }]);
  const first = await startWorkflow({ unitsPath: file, ...opts(tmp) });
  assert.equal(first.status, 'completed', JSON.stringify(first.steps));
  const old = first.steps.write.units.write;
  const events = readWorkflowEvents({ repoRoot: tmp, workflowRunId: first.workflowRunId });
  const complete = events.find((e) => e.type === 'unit.complete');
  const kept = events.filter((e) => e.seq < complete.seq);
  fs.writeFileSync(path.join(tmp, '.fgos', 'workflow-runs', first.workflowRunId, 'events.jsonl'), kept.map((e) => JSON.stringify(e)).join('\n') + '\n');
  const lock = resolveLock('dispatch-cwd', { fgosDir: path.join(tmp, '.fgos'), cwd: old.worktreePath }).v3Path;
  const predecessor = JSON.stringify({ v: 1, domainKind: 'linux-pgroup', domainId: { host: 'other', bootId: 'old', pidNs: 'old', pid: 2147483647, startTime: '0' } });
  fs.mkdirSync(path.dirname(lock), { recursive: true });
  fs.writeFileSync(`${lock}.predecessor.json`, predecessor);
  fs.writeFileSync(path.join(old.worktreePath, 'preserve.txt'), 'uncommitted predecessor work');
  const resumed = await resumeWorkflow(first.workflowRunId, opts(tmp));
  assert.equal(resumed.status, 'completed', JSON.stringify(resumed.steps));
  const next = resumed.steps.write.units.write;
  assert.notEqual(next.unitRunId, old.unitRunId);
  assert.notEqual(next.worktreePath, old.worktreePath);
  assert.notEqual(next.branch, old.branch);
  assert.equal(fs.readFileSync(`${lock}.predecessor.json`, 'utf8'), predecessor);
  assert.equal(fs.readFileSync(path.join(old.worktreePath, 'preserve.txt'), 'utf8'), 'uncommitted predecessor work');
  assert.equal(fs.readFileSync(path.join(next.worktreePath, 'output.txt'), 'utf8'), 'output.txt written\n');
  const recovery = readWorkflowEvents({ repoRoot: tmp, workflowRunId: first.workflowRunId }).find((e) => e.payload.recovery);
  assert.equal(recovery.payload.recovery.preservedWorktree, old.worktreePath);
});

test('resume runs a writing unit that failed on infrastructure again in its own worktree and branch, and the worktrees settle again', async () => {
  const tmp = setupRepo();
  const file = unitsFile(tmp, [{ id: 'write', objective: 'WRITE:output.txt', capability: 'docs:write', writes: ['output.txt'] }]);
  const worker = path.join(tmp, 'worker.mjs');
  fs.renameSync(worker, `${worker}.off`);
  const failed = await startWorkflow({ unitsPath: file, ...opts(tmp) });
  assert.equal(failed.status, 'failed');
  const old = failed.steps.write.units.write;
  assert.equal(old.outcome, 'execution-failure');
  assert.ok(failed.worktrees?.kept.some((k) => k.worktreePath === old.worktreePath), 'a failed unit keeps its worktree');

  fs.renameSync(`${worker}.off`, worker);
  const resumed = await resumeWorkflow(failed.workflowRunId, opts(tmp));
  assert.equal(resumed.status, 'completed', JSON.stringify(resumed.steps));
  const next = resumed.steps.write.units.write;
  assert.notEqual(next.unitRunId, old.unitRunId, 'a fresh Unit run');
  assert.equal(next.worktreePath, old.worktreePath, 'the recorded worktree is reused');
  assert.equal(next.branch, old.branch, 'and so is its branch');
  assert.equal(fs.readFileSync(path.join(next.worktreePath, 'output.txt'), 'utf8'), 'output.txt written\n');
  assert.ok(resumed.worktrees, 'the end of the run settles the worktrees again');
});

test('a writing unit whose controller died between its scheduling and its Unit run is continued in the recorded worktree on resume', async () => {
  const tmp = setupRepo();
  const file = unitsFile(tmp, [{ id: 'write', objective: 'WRITE:output.txt', capability: 'docs:write', writes: ['output.txt'] }]);
  const first = await startWorkflow({ unitsPath: file, ...opts(tmp) });
  assert.equal(first.status, 'completed', JSON.stringify(first.steps));
  const old = first.steps.write.units.write;
  const events = readWorkflowEvents({ repoRoot: tmp, workflowRunId: first.workflowRunId });
  const started = events.find((e) => e.type === 'unit.started');
  const kept = events.filter((e) => e.seq < started.seq);
  fs.writeFileSync(path.join(tmp, '.fgos', 'workflow-runs', first.workflowRunId, 'events.jsonl'), kept.map((e) => JSON.stringify(e)).join('\n') + '\n');
  // The window is before any seat ran: the worktree is still at the base the unit was scheduled on.
  git(old.worktreePath, ['reset', '--hard', old.baseSha]);

  const resumed = await resumeWorkflow(first.workflowRunId, opts(tmp));
  assert.equal(resumed.status, 'completed', JSON.stringify(resumed.steps));
  const next = resumed.steps.write.units.write;
  assert.equal(next.worktreePath, old.worktreePath, 'no second worktree on a branch that is already checked out');
  assert.equal(next.branch, old.branch);
});

test('workflow start --plan/--phase reaches every Unit that names no plan of its own; a units file plan wins and a missing plan directory is refused before any run', async () => {
  const tmp = setupRepo();
  for (const dir of ['plans/261118-0900-run-plan', 'plans/261118-0901-own-plan']) fs.mkdirSync(path.join(tmp, dir), { recursive: true });
  const file = unitsFile(tmp, [
    { id: 'own', objective: 'Read the readme', capability: 'docs:write', plan: { dir: 'plans/261118-0901-own-plan', phase: '2' } },
    { id: 'given', objective: 'Read the readme again', capability: 'docs:write' },
  ]);
  const state = await startWorkflow({ unitsPath: file, plan: 'plans/261118-0900-run-plan', phase: '3', ...opts(tmp) });
  assert.equal(state.status, 'completed', JSON.stringify(state.steps));
  assert.deepEqual(unitRecordOf(tmp, state.steps.own.units.own.unitRunId).unit.plan, { dir: 'plans/261118-0901-own-plan', phase: '2' });
  assert.deepEqual(unitRecordOf(tmp, state.steps.given.units.given.unitRunId).unit.plan, { dir: 'plans/261118-0900-run-plan', phase: '3' });

  const runsBefore = fs.readdirSync(path.join(tmp, '.fgos', 'workflow-runs')).length;
  await assert.rejects(() => startWorkflow({ unitsPath: file, plan: 'plans/261118-0902-missing', ...opts(tmp) }), /plan "plans\/261118-0902-missing" is not an existing plan directory/);
  await assert.rejects(() => startWorkflow({ unitsPath: file, phase: '3', ...opts(tmp) }), /--phase needs --plan/);
  const missingOwn = unitsFile(tmp, [{ id: 'u', objective: 'x', capability: 'docs:write', plan: { dir: 'plans/261118-0903-gone' } }]);
  await assert.rejects(() => startWorkflow({ unitsPath: missingOwn, ...opts(tmp) }), /plan "plans\/261118-0903-gone" is not an existing plan directory/);
  assert.equal(fs.readdirSync(path.join(tmp, '.fgos', 'workflow-runs')).length, runsBefore, 'a refused start leaves no run');
});

test('a unit\'s verify in a units file reaches the Unit and runs in its worktree', async () => {
  const tmp = setupRepo();
  useTwoFamilies(tmp);
  const file = unitsFile(tmp, [{
    id: 'checked',
    objective: 'Read the readme',
    capability: 'docs:write',
    pattern: 'reviewed',
    verify: `node -e "require('fs').writeFileSync('verify-ran.txt', 'yes')"`,
  }]);
  const state = await startWorkflow({ unitsPath: file, ...opts(tmp) });
  assert.equal(state.status, 'completed', JSON.stringify(state.steps));
  const record = unitRecordOf(tmp, state.steps.checked.units.checked.unitRunId);
  assert.equal(record.unit.verify, `node -e "require('fs').writeFileSync('verify-ran.txt', 'yes')"`);
  assert.equal(fs.readFileSync(path.join(tmp, 'verify-ran.txt'), 'utf8'), 'yes');
});

test('a unit\'s skills in a units file reach bind(), and a pool that cannot provide them refuses the unit', async () => {
  const tmp = setupRepo();
  const file = unitsFile(tmp, [{ id: 'needs-skill', objective: 'Read the readme', capability: 'docs:write', skills: ['docs-seeker'] }]);
  const state = await startWorkflow({ unitsPath: file, ...opts(tmp) });
  assert.notEqual(state.status, 'completed');
  assert.match(JSON.stringify(state.steps), /skills-unavailable/);

  const cfg = readProjectConfig(tmp);
  cfg.runner.executors['test-node'].supports = { skills: ['docs-seeker'] };
  writeProjectConfig(tmp, cfg);
  const served = await startWorkflow({ unitsPath: file, ...opts(tmp) });
  assert.equal(served.status, 'completed', JSON.stringify(served.steps));
  assert.deepEqual(unitRecordOf(tmp, served.steps['needs-skill'].units['needs-skill'].unitRunId).unit.skills, ['docs-seeker']);
});

test('--effort, --timeout and --account reach the Unit of every step, a unit\'s own timeoutMs wins over --timeout, and all three are kept through an answer and a resume', async () => {
  const tmp = setupRepo({ effortCli: true });
  // The account's login store sits beside the project, never around it: a confined launch masks every store.
  const store = makeFixtureDir('fgos-login-store-');
  fixtures.push(store);
  fs.writeFileSync(path.join(store, 'login'), 'token\n');
  const fakeHome = makeFixtureDir('fgos-home-');
  fixtures.push(fakeHome);
  fs.mkdirSync(path.join(fakeHome, '.fgos'), { recursive: true });
  writeAccountsFile(path.join(fakeHome, '.fgos'), {
    llmAccounts: { node: { 'acct-test': { label: 'acct-test', credentialStore: { node: store } } } },
  });
  const prevHome = process.env.HOME;
  moveMachineKeysTo(tmp, fakeHome);
  process.env.HOME = fakeHome;
  try {
    const workflow = validateWorkflow({
      id: 'run-options',
      steps: [
        { id: 'gate', gate: { kind: 'human', question: 'Proceed?' } },
        { id: 's', dependsOn: ['gate'], units: [
          { id: 'u', template: { capability: 'docs:write', objective: 'Read' } },
          { id: 'u-own', template: { capability: 'docs:write', objective: 'Read with own timeout', timeoutMs: 120000 } },
        ] },
      ],
    });
    const parked = await startWorkflow({ workflow, effort: 'high', timeout: '90m', account: 'node/acct-test', ...opts(tmp) });
    assert.equal(parked.status, 'parked');

    const answered = await answerWorkflowAsOwner(parked.workflowRunId, { stepId: 'gate', answer: 'yes', approved: true, ...opts(tmp) });
    assert.equal(answered.status, 'completed', JSON.stringify(answered.steps));
    const kept = (state) => [state.effort, state.timeoutMs, state.account];
    assert.deepEqual(kept(answered), ['high', 5400000, 'node/acct-test'], 'the answer runs the units with what the run started with');
    assert.deepEqual(kept(await resumeWorkflow(parked.workflowRunId, opts(tmp))), ['high', 5400000, 'node/acct-test']);

    const runOf = (unitId) => answered.steps.s.units[unitId];
    for (const unitId of ['u', 'u-own']) {
      const unitRunId = runOf(unitId).unitRunId;
      const { binding } = producerAssignment(tmp, unitRunId);
      assert.deepEqual(binding.provenance.reasoningEffort, { value: 'high', source: 'override:workflow' });
      assert.match(runOf(unitId).results.at(-1).runResult.agentClaim.summary, /Effort: high/, 'the CLI was launched with --effort high');
      assert.deepEqual(binding.account, { pool: 'node', id: 'acct-test' });
      assert.deepEqual(binding.provenance.account, { value: 'node/acct-test', source: 'override:workflow' });
    }

    const plain = unitRecordOf(tmp, runOf('u').unitRunId);
    assert.deepEqual(plain.overrides, [{ reasoningEffort: 'high', timeoutMs: 5400000, account: 'node/acct-test', origin: 'workflow' }]);
    const plainBinding = producerAssignment(tmp, runOf('u').unitRunId).binding;
    assert.deepEqual(plainBinding.provenance.timeoutMs, { value: 5400000, source: 'override:workflow' });
    assert.equal(plainBinding.timeoutMs, 5400000);

    const own = unitRecordOf(tmp, runOf('u-own').unitRunId);
    assert.deepEqual(own.overrides, [{ reasoningEffort: 'high', account: 'node/acct-test', origin: 'workflow' }], 'the run timeout is not an override of a unit that has its own');
    assert.equal(own.unit.timeoutMs, 120000);
    const ownBinding = producerAssignment(tmp, runOf('u-own').unitRunId).binding;
    assert.deepEqual(ownBinding.provenance.timeoutMs, { value: 120000, source: 'unit' });
    assert.equal(ownBinding.timeoutMs, 120000);
    assert.equal(JSON.parse(fs.readFileSync(path.join(tmp, '.fgos', 'assignments', runOf('u-own').unitRunId, 'producer', '1', 'runs', '01', 'run.json'), 'utf8')).timeoutMs, 120000);
  } finally {
    if (prevHome === undefined) delete process.env.HOME;
    else process.env.HOME = prevHome;
  }
});
