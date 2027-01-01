// The full-suite queue on the real `full-suite` kernel lock, with real
// processes and the real host route. Every case passes its own lockRoot:
// the suite running these tests holds the machine's queue itself.
import '../helpers/process-tmp-root.mjs';
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { resolveActiveHostBin } from '../../scripts/lib/host-bin.mjs';
import { nativeDoor } from '../../scripts/lib/native-door.mjs';
import {
  acquireFullSuiteQueue,
  acquireTestSeats,
  SEATS_ENV,
  UNOPENABLE_PARALLEL,
  HEAVY_CRATES,
  HEAVY_NODE_FILES,
  isHeavyRun,
  POLL_MS,
  QUEUE_HELD_ENV,
  QUEUE_SWITCH_ENV,
} from '../../scripts/lib/full-suite-queue.mjs';
import { configuredTestLimits, queueAfterStaging, runTests } from '../../scripts/run-tests.mjs';
import { asWitnessedSpawn } from '../../scripts/lib/fgos-write-witness.mjs';
import { macosGap } from '../helpers/macos-gaps.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const QUEUE_URL = pathToFileURL(path.join(root, 'scripts', 'lib', 'full-suite-queue.mjs')).href;
const { bin: HOST_BIN } = resolveActiveHostBin({ fgosDir: path.join(root, '.fgos') });
const NEEDS_HOST = HOST_BIN ? false : 'no fgos host binary: set FGOS_HOST_BIN to a host built with the internal lock-fd route';
const NEEDS_HOST_POSIX = NEEDS_HOST || (process.platform === 'win32' && 'SIGKILL is POSIX-only');

const dirs = [];
const children = [];
after(() => {
  for (const child of children) {
    try {
      process.kill(child, 'SIGKILL');
    } catch {
      // already gone
    }
  }
  for (const dir of dirs) fs.rmSync(dir, { recursive: true, force: true });
});

function tmpDir(prefix) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), prefix));
  dirs.push(dir);
  return dir;
}

const quiet = { log: () => {}, env: {} };

/** The queue's lock under `lockRoot`, judged by a fresh description's shared try. */
const probe = (lockRoot) => nativeDoor().holderLock.probe(path.join(lockRoot, 'full-suite.lock'));

// A process that takes the queue through the real lib, starts a long-lived
// child of its own (as the suite's children are), prints both pids, and
// holds until killed.
const HOLDER = `
import { spawn } from 'node:child_process';
const { acquireFullSuiteQueue } = await import(process.env.QUEUE_URL);
acquireFullSuiteQueue({ env: {}, lockRoot: process.env.LOCK_ROOT, log: () => {} });
const child = spawn(process.execPath, ['-e', 'setInterval(() => {}, 1000)'], { stdio: 'ignore' });
process.stdout.write(JSON.stringify({ pid: process.pid, childPid: child.pid }) + '\\n');
setInterval(() => {}, 1000);
`;

// A process that waits for the queue with the real poll and reports when it got it.
const WAITER = `
const { acquireFullSuiteQueue } = await import(process.env.QUEUE_URL);
acquireFullSuiteQueue({ env: {}, lockRoot: process.env.LOCK_ROOT });
process.stdout.write(JSON.stringify({ acquiredAt: Date.now() }) + '\\n');
`;

function childEnv(extra) {
  return { ...process.env, FGOS_HOST_BIN: HOST_BIN, QUEUE_URL, ...extra };
}

function startNode(body, env) {
  const child = spawn(process.execPath, ['--input-type=module', '-e', body], { env, stdio: ['ignore', 'pipe', 'pipe'] });
  children.push(child.pid);
  const out = { stdout: '', stderr: '' };
  child.stdout.on('data', (chunk) => { out.stdout += chunk; });
  child.stderr.on('data', (chunk) => { out.stderr += chunk; });
  const exited = new Promise((resolve) => child.on('exit', (code, signal) => resolve({ code, signal })));
  return { child, out, exited };
}

async function waitFor(check, what, timeoutMs = 20_000) {
  const deadline = Date.now() + timeoutMs;
  for (;;) {
    const value = check();
    if (value) return value;
    if (Date.now() > deadline) throw new Error(`timed out waiting for ${what}`);
    await new Promise((resolve) => setTimeout(resolve, 10));
  }
}

function firstLine(text) {
  const line = text.split('\n').find((l) => l.trim() !== '');
  return line ? JSON.parse(line) : null;
}

test('isHeavyRun calls a 100-file chosen run and a whole-workspace rust scope heavy, and a 5-file run light', () => {
  assert.equal(isHeavyRun({ nodeFiles: HEAVY_NODE_FILES }), true, 'a chosen run of as many files as the threshold is a suite-sized job');
  assert.equal(isHeavyRun({ nodeFiles: HEAVY_NODE_FILES - 1 }), false, 'one file under the threshold still fits beside another run');
  assert.equal(isHeavyRun({ nodeFiles: 5 }), false, 'a look at a few files never waits');
  assert.equal(isHeavyRun({}), false, 'no work at all is light');
  assert.equal(isHeavyRun({ rustScope: 'workspace' }), true, '`cargo test --workspace` is the whole workspace, whatever the node side');
  assert.equal(isHeavyRun({ rustScope: Array.from({ length: HEAVY_CRATES }, (_, i) => `c${i}`) }), true, 'the threshold of crates is heavy');
  assert.equal(isHeavyRun({ nodeFiles: 5, rustScope: Array.from({ length: HEAVY_CRATES - 1 }, (_, i) => `c${i}`) }), false, 'fewer crates than the threshold stay light');
  assert.equal(isHeavyRun({ nodeFiles: 5, rustScope: [] }), false, 'no reached crate is light');
});

test('acquires a free queue as a kernel lock under lockRoot; release frees it and is idempotent', { skip: NEEDS_HOST }, () => {
  const lockRoot = tmpDir('full-suite-queue-');
  const release = acquireFullSuiteQueue({ ...quiet, lockRoot });
  assert.equal(probe(lockRoot).result, 'held');
  release();
  assert.equal(probe(lockRoot).result, 'free');
  release();
  assert.equal(probe(lockRoot).result, 'free');
});

test('a second run waits on a live holder, announcing its pid once; the holder SIGKILLed lets it in within one poll, and the holder\'s own child never kept the queue', { skip: NEEDS_HOST_POSIX || macosGap('lock-driver') }, async () => {
  const lockRoot = tmpDir('full-suite-queue-');
  const holder = startNode(HOLDER, childEnv({ LOCK_ROOT: lockRoot }));
  const { pid, childPid } = await waitFor(() => firstLine(holder.out.stdout), 'the holder to take the queue');
  children.push(childPid);

  const waiter = startNode(WAITER, childEnv({ LOCK_ROOT: lockRoot }));
  await waitFor(() => /another full-suite run holds/.test(waiter.out.stderr), 'the waiter to announce the holder');
  assert.match(waiter.out.stderr, new RegExp(`\\(pid ${pid}\\)`), 'the announced holder is the run, not its child');

  // Two more polls go by: still waiting, still announced once.
  await new Promise((resolve) => setTimeout(resolve, POLL_MS * 2));
  assert.equal(waiter.out.stdout, '', 'waits while the holder lives');
  assert.equal(waiter.out.stderr.match(new RegExp(`holds the machine-wide queue \\(pid ${pid}\\)`, 'g')).length, 1, 'holder announced once, not every poll');

  const killedAt = Date.now();
  process.kill(pid, 'SIGKILL');
  assert.equal((await holder.exited).signal, 'SIGKILL');
  const { acquiredAt } = await waitFor(() => firstLine(waiter.out.stdout), 'the waiter to take the queue');
  // The holder's child is still alive here, so the lock was never its.
  assert.doesNotThrow(() => process.kill(childPid, 0), 'the holder\'s child outlived it');
  // One poll at most, plus room for the helper spawn under a loaded suite.
  assert.ok(acquiredAt - killedAt <= 2 * POLL_MS, `waiter entered ${acquiredAt - killedAt} ms after the kill; one ${POLL_MS} ms poll plus spawn time is the bound`);
  assert.match(waiter.out.stderr, /queue acquired after \d+s/);
  assert.equal((await waiter.exited).code, 0);
  assert.equal(probe(lockRoot).result, 'free', 'the waiter released on exit');
});

test('never takes the lock when switched off or when a parent run already holds it', { skip: NEEDS_HOST_POSIX }, async () => {
  const lockRoot = tmpDir('full-suite-queue-');
  const holder = startNode(HOLDER, childEnv({ LOCK_ROOT: lockRoot }));
  const { pid, childPid } = await waitFor(() => firstLine(holder.out.stdout), 'the holder to take the queue');
  children.push(childPid);
  for (const env of [{ [QUEUE_SWITCH_ENV]: 'off' }, { [QUEUE_HELD_ENV]: '1' }]) {
    const release = acquireFullSuiteQueue({ env, lockRoot, log: () => {}, sleep: () => assert.fail('must not wait') });
    release();
    assert.equal(probe(lockRoot).result, 'held', 'the other holder still has the queue');
  }
  process.kill(pid, 'SIGKILL');
  await holder.exited;
});

test('without a host binary the queue stops with lock-driver-unavailable and names the way to run unqueued', () => {
  const cwd = tmpDir('full-suite-queue-nohost-');
  const env = { ...process.env, QUEUE_URL, FGOS_HOST_BIN: path.join(cwd, 'no-such-fgos') };
  delete env.FGOS_STATE_ROOT;
  const body = `
const { acquireFullSuiteQueue } = await import(process.env.QUEUE_URL);
try {
  acquireFullSuiteQueue({ env: {} });
  process.stdout.write(JSON.stringify({ acquired: true }) + '\\n');
} catch (err) {
  process.stdout.write(JSON.stringify({ code: err.code, message: err.message }) + '\\n');
}
`;
  const res = spawnSync(process.execPath, ['--input-type=module', '-e', body], { cwd, env, encoding: 'utf8', timeout: 20_000 });
  const line = firstLine(res.stdout);
  assert.ok(line, `no answer from the child: ${res.stderr}`);
  assert.equal(line.code, 'lock-driver-unavailable');
  assert.match(line.message, new RegExp(`${QUEUE_SWITCH_ENV}=off`));
});

test('runTests takes the queue only when there are files to run, marks the child env, and releases after', () => {
  const dir = tmpDir('full-suite-queue-runtests-');
  let acquired = 0;
  let released = 0;
  const queue = () => { acquired += 1; return () => { released += 1; }; };

  const empty = runTests({ root: dir, queue });
  assert.equal(empty.status, 1);
  assert.equal(acquired, 0, 'a refused empty run never queues');

  fs.writeFileSync(path.join(dir, 'a.test.mjs'), '');
  let childEnvSeen;
  // The parent's own environment less the queue mark: staging the door needs what the platform keeps there (a Windows process cannot start cargo or a host without SystemRoot and the profile directories).
  const { [QUEUE_HELD_ENV]: _held, ...parentEnv } = process.env;
  const result = runTests({
    root: dir,
    cwd: dir,
    queue,
    env: parentEnv,
    spawn: asWitnessedSpawn((_exec, _argv, opts) => { childEnvSeen = opts.env; return { status: 0 }; }),
  });
  assert.equal(result.status, 0);
  assert.equal(acquired, 1);
  assert.equal(released, 1);
  assert.equal(childEnvSeen[QUEUE_HELD_ENV], '1');
});

test('the CLI door stages the checkout\'s door before it takes the queue, and gives the queue back when a later step fails', () => {
  const order = [];
  const release = queueAfterStaging({ env: {} }, {
    stage: () => order.push('stage'),
    queue: () => { order.push('queue'); return () => order.push('release'); },
    artifacts: () => order.push('artifacts'),
  });
  assert.deepEqual(order, ['stage', 'queue', 'artifacts'], 'the lock driver needs the staged door, so staging comes first; the heavy build stays inside the queue');
  release();

  const failed = [];
  assert.throws(() => queueAfterStaging({ env: {} }, {
    stage: () => {},
    queue: () => () => failed.push('release'),
    artifacts: () => { throw new Error('release build failed'); },
  }), /release build failed/);
  assert.deepEqual(failed, ['release']);

  let queued = false;
  assert.throws(() => queueAfterStaging({ env: {} }, {
    stage: () => { throw new Error('cargo is required'); },
    queue: () => { queued = true; return () => {}; },
  }), /cargo is required/);
  assert.equal(queued, false, 'a failed staging never takes the queue');
});

// Takes seats through the real lib, prints how many it got and holds them until killed.
const SEATED = `
const { acquireTestSeats } = await import(process.env.QUEUE_URL);
const { count } = acquireTestSeats({ env: {}, lockRoot: process.env.LOCK_ROOT, ceiling: 3, wanted: 2 });
process.stdout.write(JSON.stringify({ pid: process.pid, count }) + '\\n');
setInterval(() => {}, 1000);
`;

test('test seats never pass the ceiling across processes, and a killed holder frees its own', { skip: NEEDS_HOST_POSIX }, async () => {
  const lockRoot = tmpDir('test-seats-');
  const env = childEnv({ LOCK_ROOT: lockRoot });
  const seated = () => startNode(SEATED, env);
  const answer = (run) => waitFor(() => firstLine(run.out.stdout), `seats (${run.out.stderr})`);
  const a = await answer(seated());
  const b = await answer(seated());
  assert.deepEqual([a.count, b.count], [2, 1], 'the second run gets only the seat left');
  const third = seated();
  await waitFor(() => third.out.stderr.includes('all 3 test seats of this machine are held'), 'the waiter to say so');
  assert.equal(firstLine(third.out.stdout), null, 'with every seat held a run waits');
  process.kill(a.pid, 'SIGKILL');
  assert.equal((await answer(third)).count, 2, 'the dead holder left its two seats');
});

test('a run inside another takes no seat, and one that cannot open the seats runs two tests at once', () => {
  const closed = path.join(tmpDir('test-seats-closed-'), 'file');
  fs.writeFileSync(closed, '');
  const inherited = acquireTestSeats({ env: { [SEATS_ENV]: '3' }, lockRoot: closed, ceiling: 8, wanted: 6 });
  assert.deepEqual([inherited.count, inherited.handDown], [3, true]);

  const off = acquireTestSeats({ env: { [QUEUE_SWITCH_ENV]: 'off' }, lockRoot: closed, ceiling: 8, wanted: 6 });
  assert.deepEqual([off.count, off.handDown], [6, false], 'the switched-off queue takes no seat and hands nothing down');

  const said = [];
  const blind = acquireTestSeats({ env: {}, lockRoot: closed, ceiling: 8, wanted: 6, log: (line) => said.push(line) });
  assert.deepEqual([blind.count, blind.handDown], [UNOPENABLE_PARALLEL, true]);
  assert.match(said.join('\n'), /test seats cannot be opened .* running 2 tests at once/);
});

test('the limits of a Node run come from configuration, and a number above the machine\'s is lowered and said', () => {
  const said = [];
  const read = (values) => (key) => values[key];
  const options = { cores: 8, log: (line) => said.push(line) };
  assert.deepEqual(configuredTestLimits({ ...options, read: read({}) }), { ceiling: 8, wanted: 6, suiteSizedFrom: HEAVY_NODE_FILES });
  const configured = { 'verify.machine.testsAtOnce': 4, 'verify.tests.adapters.node.parallel': 9, 'verify.tests.adapters.node.suiteSizedFrom': 7 };
  assert.deepEqual(configuredTestLimits({ ...options, read: read(configured) }), { ceiling: 4, wanted: 4, suiteSizedFrom: 7 });
  assert.match(said.join('\n'), /parallel is 9, above this machine's limit of 4 tests at once: lowered to 4/);
  assert.equal(isHeavyRun({ nodeFiles: 7, suiteSizedFrom: 7 }), true);
  assert.equal(isHeavyRun({ nodeFiles: 500, suiteSizedFrom: null }), false);
});
