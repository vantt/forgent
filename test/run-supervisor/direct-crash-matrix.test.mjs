// The direct launch under real crashes: `fgos run` as a real process, the sandbox real (bwrap), the
// supervisor, gate and settle steps real. The agent is fixtures/direct-agent.mjs.
import '../helpers/process-tmp-root.mjs';
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { seedFileLocalBwrapRegistry } from '../runner/confinement-registry-fixture.helper.mjs';
import { execFileSync, spawnSync } from 'node:child_process';
import { fgosProcess } from '../helpers/cli-entry.mjs';
import { lockHolders, lockIsFree } from '../helpers/hold-lock-in-child.mjs';
import { bwrapUsable, createProject, killToken, pidsWithToken, readJson, sleep, startRun, waitUntil } from './support/direct-harness.mjs';

/** First holder of the dispatch-cwd lease, or null when free (holder-lock door). */
function dispatchCwdHolder(fgosDir, cwd) {
  if (!fs.existsSync(cwd)) return null;
  const params = { fgosDir, cwd };
  const listed = lockHolders('dispatch-cwd', params);
  if (listed.kind === 'list') return listed.holders.length > 0 ? { pid: listed.holders[0].pid } : null;
  return lockIsFree('dispatch-cwd', params) ? null : { pid: null };
}

seedFileLocalBwrapRegistry();

const skip = !bwrapUsable() && 'bwrap with a pid namespace is not usable on this machine';
const here = (dir, name) => path.join(dir, name);
const exists = (dir, name) => fs.existsSync(here(dir, name));
const token = () => `tok-${crypto.randomBytes(6).toString('hex')}`;
const tokens = [];
after(() => { for (const t of tokens) killToken(t); });

function attemptLockState(project, dir) {
  return lockIsFree('attempt', { fgosDir: path.join(project.repoDir, '.fgos'), runDir: path.dirname(path.dirname(dir)), NN: path.basename(dir) }) ? 'free' : 'held';
}

/** What the adopt door says about an attempt, without adopting it. */
function adoptProbe(project, dir) {
  const call = fgosProcess(['internal', 'adopt', '--protocol', '1', '--run-dir', dir, '--probe-only'], project.env);
  const probe = spawnSync(call.command, call.args, { env: call.env, encoding: 'utf8' });
  assert.equal(probe.status, 0, probe.stderr);
  return JSON.parse(probe.stdout).state;
}

/** The first attempt directory that satisfies `where`, waited for at a 5 ms poll. */
const attemptWhere = (project, where, opts) => waitUntil(() => project.attemptDirs().find(where), { timeoutMs: 120_000, ...opts });

async function assertSettledAttempt(project, dir) {
  for (const name of ['result.json', 'exit.json', 'evidence.json', 'receipt.json', 'steps/settle-attempt.json', 'steps/finalize-home.json', 'closed.json']) {
    assert.ok(exists(dir, name), `${name} is missing in ${dir}`);
  }
  // The supervisor ends a moment after it wrote closed.json, and the lock goes with its process.
  const freeBy = Date.now() + 10_000;
  while (attemptLockState(project, dir) !== 'free' && Date.now() < freeBy) await sleep(25);
  assert.equal(attemptLockState(project, dir), 'free', 'the attempt lock is free');
  assert.deepEqual(project.homesLeft(), [], 'every private home is removed');
}

const starts = (dir) => fs.readFileSync(here(dir, 'worker-output/outbox/agent-starts.txt'), 'utf8').split('\n').filter(Boolean);

test('1. a controller killed with SIGKILL after the binding leaves an agent that finishes and an attempt that settles by itself', { skip, timeout: 240_000 }, async (t) => {
  const tok = token(); tokens.push(tok);
  const project = createProject({ agent: { runMs: 2500, grandchildToken: tok } });
  const run = startRun(project, project.unitFile('crash-sigkill'));
  const dir = await attemptWhere(project, (d) => exists(d, 'supervisor-binding.json'), { what: 'the supervisor binding' });
  assert.equal(project.homesLeft().length, 1, 'a private home exists while the attempt runs');
  run.child.kill('SIGKILL');
  assert.equal((await run.exited).signal, 'SIGKILL');
  await waitUntil(() => exists(dir, 'closed.json'), { timeoutMs: 150_000, what: 'the attempt to close without its controller' });
  await assertSettledAttempt(project, dir);
  assert.equal(starts(dir).length, 1, 'the agent ran exactly once');
  assert.deepEqual(pidsWithToken(tok), [], 'the setsid grandchild did not outlive the attempt');
  const receipt = readJson(here(dir, 'receipt.json'));
  assert.equal(receipt.outcome, 'exited');
  assert.equal(receipt.outboxPresent, true, 'a headless agent writes the protocol result name, so its receipt sees the claim');
  assert.equal(receipt.outboxResult, 'result-1.json');
});

/** Kill the controller, then the supervisor, once the agent runs; returns the attempt directory. */
async function orphanTheAttempt(project, unitId) {
  const run = startRun(project, project.unitFile(unitId));
  // The agent has started (the supervisor writes agent-binding.json from the gate's AGENT frame): a supervisor
  // that dies before GO leaves a gate that never runs the agent, which is another case.
  const dir = await attemptWhere(project, (d) => exists(d, 'agent-binding.json'), { what: 'the agent to start' });
  const { supervisor } = readJson(here(dir, 'supervisor-binding.json'));
  run.child.kill('SIGKILL');
  await run.exited;
  process.kill(supervisor.pid, 'SIGKILL');
  await waitUntil(() => { try { process.kill(supervisor.pid, 0); return false; } catch { return true; } }, { what: 'the supervisor to be gone' });
  return dir;
}

/** A trivial run: its start sweeps the attempts nobody finished. */
async function sweepWith(project, unitId) {
  const run = startRun(project, project.unitFile(unitId));
  const { code } = await run.exited;
  assert.equal(code, 0, run.output().stderr);
}

test('3. a supervisor killed midway: the agent runs to its end and the next fgos run settles it from gate-exit and the outbox', { skip, timeout: 240_000 }, async () => {
  const tok = token(); tokens.push(tok);
  const project = createProject({ agent: { runMs: 2500, grandchildToken: tok } });
  const dir = await orphanTheAttempt(project, 'crash-supervisor');
  await waitUntil(() => exists(dir, 'gate-exit.json') && readJson(here(dir, 'gate-exit.json')), { timeoutMs: 120_000, what: 'the gate to end the attempt' });
  assert.equal(exists(dir, 'receipt.json'), false, 'no supervisor, no receipt yet');
  assert.equal(exists(dir, 'closed.json'), false);
  // The gate publishes gate-exit.json before it exits, and it holds the attempt lock until then: a run started
  // in that window rightly leaves the attempt alone.
  await waitUntil(() => adoptProbe(project, dir) === 'needs-adopt', { intervalMs: 50, what: 'the gate to be gone and the attempt adoptable' });
  await sweepWith(project, 'crash-supervisor-next');
  assert.equal(readJson(here(dir, 'receipt.json')).synthesizedBy, 'adopt');
  await assertSettledAttempt(project, dir);
  assert.equal(starts(dir).length, 1, 'the agent ran exactly once');
  assert.deepEqual(pidsWithToken(tok), []);
  assert.equal(readJson(here(dir, 'closed.json')).closedBy, 'adopt');
});

/**
 * Start `fgos run` and SIGKILL it the moment `edge(dir)` holds for an attempt directory; retried (fresh
 * project) until the kill landed on that edge, because the edge is a few milliseconds wide.
 * `edge(dir, project)` names the edge; `confirm(project, dir)` says whether the state left behind is the one the edge names.
 */
async function killAtEdge(label, makeProject, edge, confirm, { tries = 8 } = {}) {
  for (let attempt = 1; attempt <= tries; attempt += 1) {
    const project = makeProject();
    const run = startRun(project, project.unitFile(`edge-${label}-${attempt}`));
    const deadline = Date.now() + 30_000;
    let dir = null;
    while (!dir && Date.now() < deadline) {
      dir = project.attemptDirs().find((d) => edge(d, project)) ?? null;
      if (!dir) await new Promise((resolve) => setImmediate(resolve));
    }
    run.child.kill('SIGKILL');
    await run.exited;
    if (dir && await confirm(project, dir)) return { project, dir };
  }
  assert.fail(`the controller was never stopped on the "${label}" edge in ${tries} tries`);
}

/** The prepare published the descriptor that lets a finalizer find the home it made. */
const homeIsRecorded = (dir) => { try { return fs.readdirSync(here(dir, 'protected/confinement-finalization')).some((name) => name.endsWith('.json')); } catch { return false; } };

const edgeProject = () => createProject({ agent: { runMs: 1500 } });

test('7b. a controller that dies after its prepare made the home and before it wrote the envelope: adopt closes it abandoned-not-started and removes the home', { skip, timeout: 240_000 }, async () => {
  const { project, dir } = await killAtEdge('after-home', edgeProject, (d, p) => exists(d, 'attempt.lock') && homeIsRecorded(d) && !exists(d, 'envelope.json') && p.homesLeft().length === 1, (p, d) => homeIsRecorded(d) && !exists(d, 'envelope.json') && p.homesLeft().length === 1);
  await sleep(1500);
  assert.equal(exists(dir, 'supervisor-binding.json'), false);
  assert.equal(attemptLockState(project, dir), 'free', 'the lock went with the dead controller');
  assert.ok(exists(dir, 'attempt-intent.json'), 'the controller left what adopt closes it from');
  await sweepWith(project, 'edge-after-home-sweep');
  const receipt = readJson(here(dir, 'receipt.json'));
  assert.equal(receipt.outcome, 'abandoned-not-started');
  assert.equal(receipt.reason, 'start-refused:no-envelope');
  assert.equal(readJson(here(dir, 'envelope.json')).origin, 'adopt-not-started');
  assert.equal(fs.existsSync(here(dir, 'worker-output/outbox/agent-starts.txt')), false, 'the agent never started');
  await assertSettledAttempt(project, dir);
});

test('7d. a controller that dies right after the spawn: the attempt is settled once, whichever side of the binding the kill fell on', { skip, timeout: 240_000 }, async () => {
  const { project, dir } = await killAtEdge('after-spawn', edgeProject, (d) => exists(d, 'supervisor.log'), () => true, { tries: 1 });
  await sleep(2500);
  if (exists(dir, 'supervisor-binding.json')) {
    // The supervisor outlived the controller and finishes the attempt by itself.
    await waitUntil(() => exists(dir, 'closed.json'), { timeoutMs: 90_000, what: 'the supervisor to settle the attempt' });
    assert.equal(starts(dir).length, 1);
    assert.equal(readJson(here(dir, 'closed.json')).closedBy, 'supervisor');
  } else {
    await sweepWith(project, 'edge-after-spawn-sweep');
    assert.equal(readJson(here(dir, 'receipt.json')).outcome, 'abandoned-not-started');
    assert.equal(fs.existsSync(here(dir, 'worker-output/outbox/agent-starts.txt')), false);
  }
  await assertSettledAttempt(project, dir);
});

/** `pid` and its parents up to init, read from /proc. */
function ancestry(pid) {
  const chain = [];
  for (let current = pid; current > 1 && chain.length < 32; ) {
    chain.push(current);
    try {
      const stat = fs.readFileSync(`/proc/${current}/stat`, 'utf8');
      current = Number(stat.slice(stat.lastIndexOf(')') + 2).split(' ')[1]);
    } catch { break; }
  }
  return chain;
}

function projectWithWorktree(agent) {
  const project = createProject({ agent });
  const worktree = path.join(project.tmpDir, 'wt');
  execFileSync('git', ['worktree', 'add', '-q', '-b', 'work', worktree], { cwd: project.repoDir, stdio: 'ignore' });
  return { project, worktree };
}

const writingRun = (project, worktree, id) => startRun(
  project,
  project.unitFile(id, { writes: ['out.txt'] }),
  { cwd: worktree, args: ['--worktree', worktree] },
);

test('9. read-only attempts on one cwd share it without a lease; a writing attempt holds the lease until the run exits', { skip, timeout: 180_000 }, async () => {
  const project = createProject({ agent: { runMs: 3000 } });
  const fgosDir = path.join(project.repoDir, '.fgos');
  const runs = ['ro-a', 'ro-b', 'ro-c'].map((id) => startRun(project, project.unitFile(id)));
  await waitUntil(() => project.attemptDirs().filter((d) => exists(d, 'supervisor-binding.json')).length === 3, { timeoutMs: 60_000, what: 'three read-only attempts to run side by side' });
  assert.equal(dispatchCwdHolder(fgosDir, project.repoDir), null, 'a read-only attempt takes no cwd lease');
  const outcomes = await Promise.all(runs.map((run) => run.exited));
  assert.deepEqual(outcomes.map((o) => o.code), [0, 0, 0], runs.map((r) => r.output().stderr).join('\n'));

  const { project: writer, worktree } = projectWithWorktree({ runMs: 2500, writeFile: 'out.txt' });
  const writerFgos = path.join(writer.repoDir, '.fgos');
  const run = writingRun(writer, worktree, 'writer');
  const dir = await attemptWhere(writer, (d) => exists(d, 'supervisor-binding.json'), { what: 'the writing attempt to bind' });
  const { supervisor, gate } = readJson(here(dir, 'supervisor-binding.json'));
  const holders = await waitUntil(() => {
    const listed = lockHolders('dispatch-cwd', { fgosDir: writerFgos, cwd: worktree });
    const pids = listed.kind === 'list' ? listed.holders.map((h) => h.pid) : [];
    return pids.includes(run.child.pid) && pids.length > 1 ? pids : null;
  }, { timeoutMs: 10_000, what: 'the controller and attempt to hold the cwd lease together' });
  for (const pid of holders.filter((pid) => pid !== run.child.pid)) {
    assert.ok(ancestry(pid).some((p) => p === supervisor.pid || p === gate.pid), `lease holder ${pid} is not part of the attempt of supervisor ${supervisor.pid}`);
  }
  const outcome = await run.exited;
  assert.equal(outcome.code, 0, run.output().stderr);
  assert.equal(dispatchCwdHolder(writerFgos, worktree), null);
});
