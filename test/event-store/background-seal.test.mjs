// Owning proof of the CLI seal hand-off (spec §16): a Work command appends and fsyncs its event, prints its answer and
// hands the seal to one short detached `fgos events seal` child. Everything here runs the real CLI and the real child.
import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { initGitCwd, addOk, moveOk, run } from '../cli/helpers/fgos-cli-harness.mjs';
import { holdLockInChild } from '../helpers/hold-lock-in-child.mjs';
import { prepareWorkStore } from '../../src/state/work-event-store.mjs';
import { scan, judge, signalByIdentity } from '../../src/native/process-identity.mjs';
import { acquireSync, createLockScope } from '../../src/holder-lock/index.mjs';

const BIN = path.resolve(import.meta.dirname, '../../bin/fgos.mjs');
const REFUSE_SPAWN = path.resolve(import.meta.dirname, 'fixtures/refuse-detached-spawn.cjs');
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const waitFor = async (what, predicate, timeoutMs = 20000) => {
  const deadline = Date.now() + timeoutMs;
  for (;;) {
    const value = predicate();
    if (value) return value;
    if (Date.now() > deadline) assert.fail(`timed out waiting for ${what}`);
    await sleep(25);
  }
};

// How many Work commands one test may run: each approves its own waiting item.
const ITEMS = 5;

async function workspace() {
  const cwd = fs.realpathSync(initGitCwd());
  // Seeded in this process, which seals each status change before it returns: no seal of the setup is left pending.
  for (let n = 1; n <= ITEMS; n += 1) {
    addOk(cwd, `bs-${n}`, { verify: 'true' });
    assert.equal(moveOk(cwd, `bs-${n}`, 'awaiting-approval').status, 0);
  }
  const dir = path.join(cwd, '.fgos');
  const store = prepareWorkStore(dir, dir).store;
  const eventRoot = path.join(cwd, '.git', 'fgos', 'events');
  const receipt = () => {
    const file = path.join(eventRoot, 'project', 'sealed.json');
    return fs.existsSync(file) ? JSON.parse(fs.readFileSync(file)).lastSeq : 0;
  };
  const events = () => store.read({ streams: ['project'] }, []).events;
  const total = () => events().length;
  const childrenRunning = (verb) => {
    const views = scan({});
    return views === 'unsupported' ? [] : views.filter((view) => {
      const args = Array.isArray(view.cmdline) ? view.cmdline.join(' ') : String(view.cmdline);
      return view.pid !== process.pid && args.includes(` events ${verb} `) && args.includes(cwd);
    });
  };
  const sealChildren = () => childrenRunning('seal');
  const env = { ...process.env, FGOS_SESSION_ID: 'fgos-cli-harness-test' };
  let count = 0;
  // A Work command whose event is sealed on write: the approval of the next waiting item.
  const nextArgs = () => ['approve', `bs-${++count}`];
  const lastId = () => `bs-${count}`;
  return {
    cwd, receipt, total, events, sealChildren, env, eventRoot,
    holdSeal: () => holdLockInChild('event-seal', { eventOpenRoot: eventRoot }),
    nextArgs, lastId,
    write: () => run(cwd, nextArgs()),
  };
}
const stopHolder = async (holder) => { holder.child.kill('SIGKILL'); await holder.exited; };
/** A seal-lock holder that is stopped however the test ends. */
const holdSealFor = async (t, w) => { const holder = await w.holdSeal(); t.after(() => stopHolder(holder)); return holder; };
const gone = (views) => views.every((view) => view.tuple === null || judge(view.tuple) === 'dead');

test('a CLI Work command returns before its seal, a detached child then certifies it, and the child exits', async (t) => {
  const w = await workspace();
  const holder = await holdSealFor(t, w);
  const before = w.receipt();
  const moved = w.write();
  assert.equal(moved.status, 0, moved.stderr);
  assert.equal(w.receipt(), before, 'the answer came back while the seal lock was held elsewhere: the command did not wait for the seal');
  assert.ok(w.total() > before, 'the appended event is durable and readable before the seal');
  const [child] = await waitFor('the seal child', () => { const found = w.sealChildren(); return found.length ? found : null; });
  await stopHolder(holder);
  await waitFor('the receipt to cover every event', () => w.receipt() === w.total());
  await waitFor('the seal child to exit', () => gone([child]));
  assert.deepEqual(w.sealChildren(), [], 'no seal child is left');
});

test('a burst of CLI commands ends with every event sealed, no child running and no lock held', async (t) => {
  const w = await workspace();
  for (let i = 0; i < ITEMS; i += 1) assert.equal(w.write().status, 0);
  await waitFor('every event sealed', () => w.receipt() === w.total());
  await waitFor('no seal child left', () => w.sealChildren().length === 0);
  const taken = acquireSync(createLockScope('background-seal-test'), 'event-seal', { eventOpenRoot: w.eventRoot });
  assert.equal(taken.result, 'acquired', 'the seal lock is free');
  taken.handle.release();
});

test('a seal child killed before it seals loses nothing and the next command seals both events', async (t) => {
  const w = await workspace();
  const holder = await holdSealFor(t, w);
  assert.equal(w.write().status, 0);
  const [child] = await waitFor('the seal child', () => { const found = w.sealChildren(); return found.length ? found : null; });
  assert.equal(signalByIdentity(child.tuple, 'kill'), 'sent');
  await waitFor('the child to die', () => gone([child]));
  await stopHolder(holder);
  assert.ok(w.total() - w.receipt() >= 1, 'the killed child sealed nothing');
  assert.equal(JSON.parse(run(w.cwd, ['show', w.lastId()]).stdout).data.work.status, 'delivered', 'the event is not lost');
  assert.equal(w.write().status, 0);
  await waitFor('the next command to seal both', () => w.receipt() === w.total());
});

test('a seal child that cannot be started never fails the command, and the next command seals', async (t) => {
  const w = await workspace();
  // Not the receipt: the command's own start trigger may seal the older setup event inline, child or no child.
  const refused = path.join(w.cwd, 'refused-spawns.log');
  const result = spawnSync(process.execPath, ['--require', REFUSE_SPAWN, BIN, ...w.nextArgs()], { cwd: w.cwd, env: { ...w.env, REFUSED_SPAWN_LOG: refused }, encoding: 'utf8' });
  assert.equal(result.status, 0, result.stderr);
  const attempts = fs.readFileSync(refused, 'utf8').trim().split('\n');
  assert.equal(attempts.filter((args) => args.startsWith('events seal ')).length, 1, `the seal child was refused: ${attempts}`);
  assert.deepEqual(w.sealChildren(), [], 'no seal child runs');
  assert.equal(w.write().status, 0);
  await waitFor('the next command to seal both', () => w.receipt() === w.total());
});

test('a seal child lives on when the CLI process group is interrupted', { skip: process.platform === 'win32' && 'process groups are a unix notion' }, async (t) => {
  const w = await workspace();
  const holder = await holdSealFor(t, w);
  const cli = spawn(process.execPath, [BIN, ...w.nextArgs()], { cwd: w.cwd, env: w.env, detached: true, stdio: 'ignore' });
  const [child] = await waitFor('the seal child', () => { const found = w.sealChildren(); return found.length ? found : null; });
  assert.notEqual(child.pid, cli.pid);
  const groupOf = (pid) => Number(spawnSync('ps', ['-o', 'pgid=', '-p', String(pid)], { encoding: 'utf8' }).stdout.trim());
  assert.equal(groupOf(child.pid), child.pid, 'the seal child leads its own process group, apart from the CLI group');
  try { process.kill(-cli.pid, 'SIGINT'); } catch { /* the CLI already ended: nothing left to interrupt */ }
  await sleep(300);
  assert.equal(gone([child]), false, 'the interrupt of the CLI group did not reach the seal child');
  await stopHolder(holder);
  await waitFor('the receipt to cover every event', () => w.receipt() === w.total());
});

test('a dispatched worker seals inline: the command returns sealed and starts no seal child', async () => {
  const w = await workspace();
  const before = w.total();
  const moved = spawnSync(process.execPath, [BIN, ...w.nextArgs()], { cwd: w.cwd, env: { ...w.env, FGOS_DISPATCH_DEPTH: '1' }, encoding: 'utf8' });
  assert.equal(moved.status, 0, moved.stderr);
  // The approval's status change is sealed on write; the call record it appends afterwards is not, and waits for the next trigger.
  const delivered = w.events().findLast((event) => event.type === 'work.move').seq;
  assert.ok(delivered > before, 'the command appended its status change');
  assert.equal(w.receipt(), delivered, 'the seal was done by the command itself');
  await sleep(300);
  assert.deepEqual(w.sealChildren(), []);
});

test('a detached seal or publish child skips quietly when its state root is gone and never rebuilds it', async () => {
  const w = await workspace();
  const stateRoot = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'bs-state-')), 'state');
  const env = { ...w.env, FGOS_STATE_ROOT: stateRoot };
  assert.equal(spawnSync(process.execPath, [BIN, ...w.nextArgs()], { cwd: w.cwd, env, encoding: 'utf8' }).status, 0);
  assert.ok(fs.existsSync(stateRoot), 'a foreground Work command creates its state root');
  await waitFor('every child of the command to end', () => scan({}).every((view) => !/ events (?:seal|sync) /.test(` ${[view.cmdline].flat().join(' ')} `) || !String(view.cmdline).includes(w.cwd) || (view.tuple !== null && judge(view.tuple) === 'dead')));
  fs.rmSync(stateRoot, { recursive: true, force: true });
  for (const args of [['events', 'sync', '--opportunistic', '--dir', w.cwd], ['events', 'seal', '--stream', 'project', '--dir', w.cwd]]) {
    const child = spawnSync(process.env.FGOS_HOST_BIN, args, { cwd: w.cwd, env, encoding: 'utf8' });
    assert.equal(child.status, 0, `${args[1]}: ${child.stderr}`);
    assert.equal(child.stderr, '', `${args[1]} is quiet`);
    assert.equal(JSON.parse(child.stdout).data.skipped, 'state root gone', `${args[1]} reports why it skipped: ${child.stdout}`);
    assert.equal(fs.existsSync(stateRoot), false, `${args[1]} left the gone state root gone`);
  }
  // The host takes the child decision from the registry's declaration: the same sync run in the
  // foreground (no --opportunistic) is no child, so it does not skip and creates the root as setup would.
  const foreground = spawnSync(process.env.FGOS_HOST_BIN, ['events', 'sync', '--no-push', '--dir', w.cwd], { cwd: w.cwd, env, encoding: 'utf8' });
  assert.notEqual(JSON.parse(foreground.stdout || '{}').data?.skipped, 'state root gone', `${foreground.stdout} ${foreground.stderr}`);
  assert.equal(fs.existsSync(stateRoot), true, 'a foreground sync creates its state root');
});

test('a lock-holder child exits within a bound once its parent is killed', { skip: process.platform === 'win32' && 'SIGKILL and pid probes are unix notions' }, async (t) => {
  const cwd = fs.realpathSync(initGitCwd());
  const helper = path.resolve(import.meta.dirname, '../helpers/hold-lock-in-child.mjs');
  const parentSource = `
    import { holdLockInChild } from ${JSON.stringify(helper)};
    const held = await holdLockInChild('merge-slot', { fgosDir: ${JSON.stringify(path.join(cwd, '.fgos'))}, ref: encodeURIComponent('refs/heads/main') });
    process.stdout.write('child=' + held.child.pid + '\\n');
    setInterval(() => {}, 1000);
  `;
  const parent = spawn(process.execPath, ['--input-type=module', '-e', parentSource], { stdio: ['ignore', 'pipe', 'inherit'] });
  let childPid = 0;
  t.after(() => {
    parent.kill('SIGKILL');
    if (childPid) {
      try { process.kill(childPid, 'SIGKILL'); } catch (error) { if (error.code !== 'ESRCH') throw error; }
    }
  });
  let out = '';
  parent.stdout.on('data', (chunk) => { out += chunk; });
  childPid = Number(await waitFor('the holder child pid', () => /child=(\d+)/.exec(out)?.[1]));
  process.kill(childPid, 0);
  parent.kill('SIGKILL');
  await waitFor('the holder child to exit after its parent died', () => {
    try { process.kill(childPid, 0); return false; } catch (error) { return error.code === 'ESRCH'; }
  }, 5000);
});
