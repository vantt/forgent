// Owning proof of the Event Store lifecycle triggers (spec §16, §14): what a trigger seals, when it publishes, and
// that it never reads the integrity status. What a trigger seals and when a publish is due is owned by the crate's
// `lifecycle` tests; this file proves the Node hand-offs (the child, the records, the CLI wiring). The runner, session and
// gateway wiring are proven in their own files.
import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync, spawnSync } from 'node:child_process';
import { maintainEventStore, runWithEventStoreLifecycle } from '../../src/event-store/maintenance.mjs';
import { processSealCoalescer } from '../../src/event-store/seal-coalescing.mjs';
import { loadNativeAddon } from '../../src/git/native.mjs';
import { prepareWorkStore } from '../../src/state/work-event-store.mjs';
import { installFetchMapping } from './phase07-fixture.mjs';
import { resolveStateRoot } from '../../src/holder-lock/state-root.mjs';
import { writeRawProjectConfig } from '../helpers/config-fixture.mjs';
import { initializeWorkRepository } from '../helpers/work-store-release.mjs';
import { acquireSync, createLockScope } from '../../src/holder-lock/index.mjs';
import { scan, signalByIdentity } from '../../src/native/process-identity.mjs';
import { resolveFaultLogPath } from '../../src/observe/invocation-fault-log.mjs';

function workRepo(t, { remote = false } = {}) {
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-triggers-'));
  t.after(() => fs.rmSync(temp, { recursive: true, force: true }));
  const repo = path.join(temp, 'repo');
  const dir = initializeWorkRepository(repo);
  if (remote) {
    execFileSync('git', ['init', '--bare', '-q', path.join(temp, 'remote')]);
    execFileSync('git', ['-C', repo, 'remote', 'add', 'origin', path.join(temp, 'remote')]);
    installFetchMapping({ repo, stateRoot: resolveStateRoot().stateRoot });
  }
  return { temp, repo, dir, store: prepareWorkStore(dir, dir).store };
}
const addAt = (store, ageSec) => store.append('project', [{
  eventType: 'work.add', schemaVersion: 1, payload: { id: `item-${ageSec}` }, ts: new Date(Date.now() - ageSec * 1000).toISOString(),
}], {}, 'fixture', []);
/** Count the calls the native addon receives while `fn` runs: `names` are methods of the store class or functions of the addon; the facade is frozen, so the native side is wrapped. */
function countNativeCalls(names, fn) {
  const addon = loadNativeAddon();
  const proto = addon.EventStore.prototype;
  const holder = (name) => (typeof proto[name] === 'function' ? proto : addon);
  const counts = Object.fromEntries(names.map((name) => [name, 0]));
  const originals = names.map((name) => [name, holder(name), holder(name)[name]]);
  for (const [name, owner, original] of originals) owner[name] = function (...args) { counts[name] += 1; return original.apply(this, args); };
  try { fn(); } finally { for (const [name, owner, original] of originals) owner[name] = original; }
  return counts;
}
const projectAge = (store) => store.maintenance([]).streams.find((row) => row.stream === 'project').oldestUnsealedAgeSec;

// Wiring only: the native entry is called once per trigger and the JS side makes no integrity-status call. That the policy itself
// reads no ref or remote is owned by packages/event-store/rust/tests/lifecycle.rs (a_trigger_never_looks_at_the_remote_...).
test('every trigger mode calls the crate maintain entry once and makes no status call from JS', (t) => {
  const { repo, store } = workRepo(t, { remote: true });
  addAt(store, 3600);
  const calls = countNativeCalls(['status', 'maintainEventStore'], () => {
    for (const policy of [{}, { shutdown: true }, { end: true }]) maintainEventStore(repo, { trustedMain: repo, ...policy });
  });
  assert.deepEqual(calls, { status: 0, maintainEventStore: 3 });
});

const waitFor = async (what, predicate, timeoutMs = 30000) => {
  const deadline = Date.now() + timeoutMs;
  for (;;) {
    const value = predicate();
    if (value) return value;
    if (Date.now() > deadline) assert.fail(`timed out waiting for ${what}`);
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
};
/** The detached `fgos events sync` children that name this repository. */
const syncChildren = (repo) => {
  const views = scan({});
  return views === 'unsupported' ? [] : views.filter((view) => {
    const args = Array.isArray(view.cmdline) ? view.cmdline.join(' ') : String(view.cmdline);
    return view.pid !== process.pid && args.includes(' events sync ') && args.includes(repo);
  });
};

test('the end trigger hands a due publish to a detached child, does not wait for it, and never publishes from a dispatched worker', async (t) => {
  const { repo, store } = workRepo(t, { remote: true });
  addAt(store, 3600);
  assert.equal(maintainEventStore(repo, { trustedMain: repo }).error, null);
  assert.deepEqual(syncChildren(repo), [], 'a start trigger never publishes');
  maintainEventStore(repo, { trustedMain: repo, end: true, dispatched: true });
  assert.deepEqual(syncChildren(repo), [], 'a dispatched worker never publishes');
  assert.equal(maintainEventStore(repo, { trustedMain: repo, end: true }).error, null);
  // The child needs its own process start before it can reach the remote; an in-process publish would already be done here.
  assert.equal(store.maintenance([]).lastPush, null, 'the trigger returned before the push');
  assert.equal(syncChildren(repo).length, 1, 'the due publish runs in one detached child');
  const first = await waitFor('the child to publish', () => store.maintenance([]).lastPush);
  assert.equal(first.error, null);
  assert.equal(first.remote, 'origin');
  await waitFor('the child to finish and record its attempt', () => syncChildren(repo).length === 0);
  maintainEventStore(repo, { trustedMain: repo, end: true });
  assert.deepEqual(syncChildren(repo), [], 'a push inside the interval starts no child');
  assert.deepEqual(store.maintenance([]).lastPush, first, 'a push inside the interval is not repeated');
});

test('a due publish with no host to run it is the trigger\'s error, never a silent loss', (t) => {
  const { repo, store } = workRepo(t, { remote: true });
  addAt(store, 3600);
  assert.equal(maintainEventStore(repo, { trustedMain: repo, end: true, childHost: () => null }).error, 'event-store-sync-child: host-unavailable');
});

test('end triggers that run while a publish child is in flight start no second child', async (t) => {
  const { temp, repo, store } = workRepo(t, { remote: true });
  // A git that stalls on network verbs keeps the first child inside its sync, holding the seal lock.
  const real = execFileSync('sh', ['-c', 'command -v git'], { encoding: 'utf8' }).trim();
  const bin = path.join(temp, 'slow-git'); fs.mkdirSync(bin);
  fs.writeFileSync(path.join(bin, 'git'), `#!/bin/sh\nfor a in "$@"; do case "$a" in fetch|push|ls-remote) exec sleep 8;; esac; done\nexec ${JSON.stringify(real)} "$@"\n`, { mode: 0o755 });
  addAt(store, 3600);
  const priorPath = process.env.PATH;
  process.env.PATH = `${bin}${path.delimiter}${priorPath}`;
  let child;
  try {
    assert.equal(maintainEventStore(repo, { trustedMain: repo, end: true }).error, null);
    // The first child is inside its sync once it holds the seal lock.
    const sealHeld = () => {
      const taken = acquireSync(createLockScope('triggers-test'), 'event-seal', { eventOpenRoot: path.join(repo, '.git/fgos/events') });
      if (taken.result === 'acquired') { taken.handle.release(); return false; }
      return true;
    };
    [child] = await waitFor('the first child to hold the seal lock', () => (sealHeld() && syncChildren(repo).length ? syncChildren(repo) : null));
    for (let burst = 0; burst < 5; burst += 1) assert.equal(maintainEventStore(repo, { trustedMain: repo, end: true }).error, null);
    assert.equal(syncChildren(repo).length, 1, 'five more end triggers started no second publisher');
  } finally {
    process.env.PATH = priorPath;
    if (child) signalByIdentity(child.tuple, 'kill');
  }
});

// The test above starts its burst once the first child holds the lock; this one fires the burst before any child can
// start, the window a facts scan before the lock used to stretch to minutes (spec §14, 2026-12-13).
test('a burst of 20 simultaneous end triggers leaves at most one publish child past the seal lock and at most one alive 3 s later', async (t) => {
  const { temp, repo, store } = workRepo(t, { remote: true });
  // Every child that gets past the seal lock reaches the network: the stalling git writes its parent's pid there.
  const real = execFileSync('sh', ['-c', 'command -v git'], { encoding: 'utf8' }).trim();
  const bin = path.join(temp, 'slow-git'); fs.mkdirSync(bin);
  const past = path.join(temp, 'past-the-lock');
  fs.writeFileSync(path.join(bin, 'git'), `#!/bin/sh\nfor a in "$@"; do case "$a" in fetch|push|ls-remote) echo "$PPID" >> ${JSON.stringify(past)}; exec sleep 8;; esac; done\nexec ${JSON.stringify(real)} "$@"\n`, { mode: 0o755 });
  addAt(store, 3600);
  const priorPath = process.env.PATH;
  process.env.PATH = `${bin}${path.delimiter}${priorPath}`;
  try {
    for (let burst = 0; burst < 20; burst += 1) assert.equal(maintainEventStore(repo, { trustedMain: repo, end: true }).error, null);
    const burstEnded = Date.now();
    await waitFor('one child to get past the seal lock', () => fs.existsSync(past));
    await new Promise((resolve) => setTimeout(resolve, Math.max(0, burstEnded + 3000 - Date.now())));
    assert.ok(syncChildren(repo).length <= 1, `at most one publish child alive 3 s after the burst: ${syncChildren(repo).length}`);
    const publishers = new Set(fs.readFileSync(past, 'utf8').trim().split('\n'));
    assert.equal(publishers.size, 1, 'exactly one child got past the seal lock');
  } finally {
    process.env.PATH = priorPath;
    for (const child of syncChildren(repo)) signalByIdentity(child.tuple, 'kill');
  }
});

test('a shared config that exists but does not parse still seals and never publishes', (t) => {
  const { repo, store } = workRepo(t, { remote: true });
  addAt(store, 3600);
  writeRawProjectConfig(repo, '{ eventStore: { sync: half-written');
  assert.equal(maintainEventStore(repo, { trustedMain: repo, end: true }).error, null);
  assert.equal(projectAge(store), 0, 'the due stream is still sealed');
  assert.equal(store.maintenance([]).lastPush, null, 'the defaults of a file that cannot be read never decide a publish');
});

/** Run the real CLI with a preload that logs each native call a lifecycle trigger or a Land release makes. */
function cliWithNativeSpy(t) {
  const { temp, repo, dir } = workRepo(t);
  const spy = path.join(temp, 'native-calls.log');
  const preload = path.join(temp, 'spy.mjs');
  const root = path.resolve(import.meta.dirname, '../..');
  fs.writeFileSync(preload, `
    import fs from 'node:fs';
    import { loadNativeAddon } from ${JSON.stringify(path.join(root, 'src/git/native.mjs'))};
    const addon = loadNativeAddon();
    const log = (name) => fs.appendFileSync(${JSON.stringify(spy)}, name + '\\n');
    const status = addon.EventStore.prototype.status;
    addon.EventStore.prototype.status = function (...args) { log('status'); return status.apply(this, args); };
    const maintain = addon.maintainEventStore;
    addon.maintainEventStore = function (...args) { log('maintain'); return maintain.apply(this, args); };
    const call = addon.GitRecovery.prototype.call;
    addon.GitRecovery.prototype.call = function (method, ...args) { if (method === 'listRetainedLand') log(method); return call.call(this, method, ...args); };
  `);
  // The Land verbs derive the repository from the cwd; the read verbs take the store directory.
  return (args, { dispatched = true, storeDir = true } = {}) => {
    fs.rmSync(spy, { force: true });
    const env = { ...process.env };
    if (dispatched) env.FGOS_DISPATCH_DEPTH = '1'; else delete env.FGOS_DISPATCH_DEPTH;
    // boundary: the start and end triggers are called from the CLI's verb dispatcher in bin/fgos.mjs, so only a real verb run proves them.
    const result = spawnSync(process.execPath, ['--import', preload, path.join(root, 'bin/fgos.mjs'), ...args, ...(storeDir ? ['--dir', dir] : [])], { cwd: repo, encoding: 'utf8', env });
    return { ...result, calls: fs.existsSync(spy) ? fs.readFileSync(spy, 'utf8').trim().split('\n') : [] };
  };
}

test('a CLI verb that opens the store runs its triggers through the crate policy', (t) => {
  const cli = cliWithNativeSpy(t);
  const list = cli(['list']);
  assert.equal(JSON.parse(list.stdout).contract, 'fgos.v1');
  assert.deepEqual(list.calls, ['maintain', 'maintain'], 'one trigger at the start and one at the end, no integrity status');
  // A command that hands its seals to a child skips the start trigger: only the end trigger reads facts and seals what is due.
  assert.deepEqual(cli(['list'], { dispatched: false }).calls, ['maintain'], 'a hand-off command runs the end trigger only');
  assert.equal(cli(['events', 'nonsense']).status, 4, 'a Node-run `events` call is refused: the verb runs in the host');
});

test('only a Land verb in a non-dispatched session sweeps retained Land candidates, at the end of the command', (t) => {
  const cli = cliWithNativeSpy(t);
  const sweeps = (args, options) => cli(args, { ...options, storeDir: false }).calls.filter((call) => call === 'listRetainedLand').length;
  // A refusal still ends the command, so the sweep is proven without building a landable item.
  for (const args of [['approve', 'tsk-absent'], ['sync-root', 'tsk-absent'], ['promote-to-component', 'tsk-a,tsk-b'], ['merge', 'next']]) {
    assert.equal(sweeps(args, { dispatched: false }), 1, `${args[0]} sweeps once at its end`);
    assert.equal(sweeps(args, { dispatched: true }), 0, `${args[0]} in a dispatched worker never sweeps`);
  }
  assert.equal(sweeps(['list'], { dispatched: false }), 0, 'a verb that does not land never sweeps');
  assert.equal(sweeps(['merge', 'list'], { dispatched: false }), 0, '`merge list` does not land');
});

/** The fault records of a repository's invocation-fault log, oldest first. */
function faultRecords(repo, dir) {
  const file = resolveFaultLogPath(dir, repo);
  return file && fs.existsSync(file) ? fs.readFileSync(file, 'utf8').trim().split('\n').filter(Boolean).map((line) => JSON.parse(line)) : [];
}
const BIN = path.resolve(import.meta.dirname, '../../bin/fgos.mjs');
const HOST = process.env.FGOS_HOST_BIN;
/** A group-writable locks directory makes every seal refuse, while a read verb never takes that lock. */
const refuseSeals = (repo) => fs.chmodSync(path.join(repo, '.git/fgos/events/locks'), 0o775);

test('a failing end trigger leaves a record, and the command it ended still succeeds', async (t) => {
  const { repo, dir, store } = workRepo(t);
  addAt(store, 3600);
  refuseSeals(repo);
  const env = { ...process.env }; delete env.FGOS_DISPATCH_DEPTH;
  const list = spawnSync(process.execPath, [BIN, 'list', '--dir', dir], { cwd: repo, encoding: 'utf8', env });
  assert.equal(list.status, 0, list.stderr);
  // The sync child the command handed off fails on the same refused locks directory and records that too, whenever it gets
  // to run; the record is read once the child has written its own, so the set is the same on a slow machine.
  const records = await waitFor('the detached sync child to record its failure', () => {
    const found = faultRecords(repo, dir);
    return found.some((record) => record.faultClass === 'event-store-child') ? found : null;
  });
  assert.deepEqual(records.map((record) => record.faultClass).sort(), ['event-store-child', 'event-store-end-trigger']);
  assert.match(records.find((record) => record.faultClass === 'event-store-end-trigger').message, /^event-store-lock-dir-invalid(: |$)/);
});

test('a failing start trigger of a dispatched worker leaves a record before the verb runs, and the command still succeeds', (t) => {
  const { repo, dir, store } = workRepo(t);
  addAt(store, 3600);
  refuseSeals(repo);
  const env = { ...process.env, FGOS_DISPATCH_DEPTH: '1' };
  const list = spawnSync(process.execPath, [BIN, 'list', '--dir', dir], { cwd: repo, encoding: 'utf8', env });
  assert.equal(list.status, 0, list.stderr);
  const records = faultRecords(repo, dir);
  assert.deepEqual(records.map((record) => record.faultClass), ['event-store-start-trigger', 'event-store-end-trigger']);
  for (const record of records) assert.match(record.message, /^event-store-lock-dir-invalid(: |$)/);
});

test('a detached seal or sync child that fails leaves a record and exits non-zero', (t) => {
  const { repo, dir, store } = workRepo(t, { remote: true });
  addAt(store, 3600);
  refuseSeals(repo);
  const env = { ...process.env }; delete env.FGOS_DISPATCH_DEPTH;
  for (const args of [['events', 'seal', '--stream', 'project'], ['events', 'sync', '--opportunistic']]) {
    const result = spawnSync(HOST, [...args, '--dir', repo], { cwd: repo, encoding: 'utf8', env });
    assert.notEqual(result.status, 0, `${args.join(' ')} fails with the locks directory refused`);
  }
  const faults = faultRecords(repo, dir).filter((record) => record.faultClass === 'event-store-child');
  assert.deepEqual(faults.map((record) => record.argv.slice(0, 2)), [['events', 'seal'], ['events', 'sync']]);
  for (const record of faults) assert.match(record.message, /fgos doctor --fix/);
});

test('the same detached child failing again within the interval leaves no second record', (t) => {
  const { repo, dir, store } = workRepo(t, { remote: true });
  addAt(store, 3600);
  refuseSeals(repo);
  const env = { ...process.env }; delete env.FGOS_DISPATCH_DEPTH;
  const args = ['events', 'seal', '--stream', 'project', '--dir', repo];
  for (let run = 0; run < 3; run += 1) {
    const result = spawnSync(HOST, args, { cwd: repo, encoding: 'utf8', env });
    assert.notEqual(result.status, 0, 'every run still fails; only the record is throttled');
  }
  const faults = faultRecords(repo, dir).filter((record) => record.faultClass === 'event-store-child');
  assert.equal(faults.length, 1, 'three identical failures inside one interval write one record');
});

// Last in the file: it puts this process's seal coalescer in hand-off mode, as a CLI entry does.
test('a seal child with no host to run it is recorded, and the command it follows is not failed', async (t) => {
  const { repo, store } = workRepo(t);
  processSealCoalescer.handOff();
  processSealCoalescer.seal(store, 'project', [], 30, undefined, repo);
  const records = [];
  const answer = await runWithEventStoreLifecycle({
    cwd: repo, trustedMain: repo, dispatched: true, opensStore: false, childHost: () => null,
    recordFault: (faultClass, message) => records.push([faultClass, message]),
  }, async () => 'answered');
  assert.equal(answer, 'answered');
  assert.deepEqual(records, [['event-store-seal-child', 'event-store-seal-child: host-unavailable']]);
});
