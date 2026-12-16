import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { ensureGitAddon, root } from '../../scripts/git-addon.mjs';
import { loadNativeAddon } from '../../scripts/lib/native-door.mjs';
import { inHotSection } from '../helpers/hot-section.mjs';
import { writeGlobalConfig } from '../helpers/config-fixture.mjs';
import { coded, storeOf } from './phase07-fixture.mjs';
import { readStagedManifest } from '../../scripts/lib/dev-host-manifest.mjs';

// The combined addon's Event Store handle at its N-API boundary: what only the addon decides (write admission, the
// secrets it masks from the project's files, the identity an opened store binds). What the crate decides is owned by
// packages/event-store/rust/tests; the topologies by topologies.test.mjs.

const built = ensureGitAddon();
const loaderOptions = { descriptor: { manifest: readStagedManifest(built.manifest), releaseRoot: root } };
const addon = loadNativeAddon(loaderOptions);
function fixture(t, beforeOpen = () => {}) {
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-es-facade-'));
  t.after(() => fs.rmSync(temp, { recursive: true, force: true }));
  const repo = path.join(temp, 'repo');
  execFileSync('git', ['init', '-q', repo]);
  const git = (...args) => execFileSync('git', ['-C', repo, ...args], { encoding: 'utf8' }).trim();
  git('config', 'fgos.machineId', 'facade-machine');
  const stateRoot = path.join(temp, 'state'); fs.mkdirSync(stateRoot, { mode: 0o700 });
  fs.mkdirSync(path.join(repo, '.git/fgos/events/locks'), { recursive: true, mode: 0o700 });
  fs.mkdirSync(path.join(repo, '.fgos/locks/activation.lock'), { recursive: true });
  fs.writeFileSync(path.join(repo, '.fgos/locks/activation.lock/TOMBSTONE'), JSON.stringify({ lock: 'activation', by: 'fgos git', at: 'fixture' }));
  const contracts = path.join(temp, 'contract.json');
  fs.writeFileSync(contracts, JSON.stringify({ v: 1, types: [{ type: 'example.created', domain: 'example', schemaVersion: 1, scope: 'project', sealOnWrite: false }] }));
  beforeOpen({ temp, repo });
  const resolved = addon.resolveEventStore(repo, stateRoot, repo, false);
  const store = storeOf(addon.openStore(resolved, resolved.machineId, [contracts], 'origin'));
  return { temp, repo, git, store, stateRoot, resolved, contracts };
}
const event = { eventType: 'example.created', schemaVersion: 1, payload: { n: 1 }, ts: '2026-10-19T00:00:00.000Z' };

test('a secret the project declares, with its value only in the project secrets file, is masked in the stored and returned event through the addon', { skip: process.platform !== 'linux' }, t => {
  const fake = 'fake-credential-for-facade-0001';
  const home = process.env.HOME;
  t.after(() => { if (home === undefined) delete process.env.HOME; else process.env.HOME = home; });
  const { store } = fixture(t, ({ temp, repo }) => {
    writeGlobalConfig(path.join(temp, 'home'), { secrets: { declarations: { FACADE_PROBE_KEY: { source: 'file', consumers: ['probe'] } } } });
    fs.writeFileSync(path.join(repo, '.fgos', 'secrets.local.env'), `FACADE_PROBE_KEY=${fake}\n`, { mode: 0o600 });
    process.env.HOME = path.join(temp, 'home');
  });
  assert.equal(process.env.FACADE_PROBE_KEY, undefined, 'the value was never exported');
  const result = store.append('project', [{ ...event, payload: { n: 1, text: `failed with ${fake}` } }]);
  const read = store.read();
  assert.ok(!JSON.stringify(result.events).includes(fake), 'returned event carries a declared secret');
  assert.ok(!JSON.stringify(read.events).includes(fake), 'stored event carries a declared secret');
  assert.equal(read.events[0].payload.text, 'failed with [redacted]');
  assert.equal(read.events[0].h, result.events[0].h);
});

test('machine fallback and Git environment scrubbing use the real config-read port', { skip: process.platform !== 'linux' }, t => {
  const { repo, git, stateRoot } = fixture(t);
  git('config', '--unset', 'fgos.machineId');
  fs.writeFileSync(path.join(stateRoot, 'machine-id'), 'fallback-machine\n');
  const hostile = { GIT_DIR: '/missing/hostile/git', GIT_COMMON_DIR: '/missing/common', GIT_CONFIG_COUNT: '1', GIT_CONFIG_KEY_0: 'fgos.machineId', GIT_CONFIG_VALUE_0: 'hostile-machine' };
  const previous = Object.fromEntries(Object.keys(hostile).map(key => [key, process.env[key]]));
  Object.assign(process.env, hostile);
  try {
    const resolved = addon.resolveEventStore(repo, stateRoot, repo, false);
    assert.equal(resolved.machineId, 'fallback-machine');
    assert.equal(resolved.commonDir, path.join(repo, '.git'));
  } finally {
    for (const [key, value] of Object.entries(previous)) {
      if (value === undefined) delete process.env[key]; else process.env[key] = value;
    }
  }
});

test('native prepared authority binds append identity and has no raw constructor', { skip: process.platform !== 'linux' }, t => {
  const { resolved, contracts } = fixture(t);
  assert.throws(() => new addon.EventStore('/tmp', []));
  assert.throws(() => coded(() => addon.openStore(resolved, 'other-machine', [contracts], 'origin')), { code: 'event-store-machine-id' });
  assert.throws(() => addon.openStore(resolved, resolved.machineId, [contracts], '../bad'), /invalid-fetch-mapping-remote/);
  const native = addon.openStore(resolved, resolved.machineId, [contracts]);
  assert.throws(() => native.append('project', [event], {}, 'fixture', 'other-machine', []));
  const result = native.append('project', [event], {}, 'fixture', []);
  assert.equal(result.ack.lastSeq, 1);
});

test('hot-section release is one-shot and nested sections preserve the process guard', async () => {
  const { enterHotLock, hotLockDepth } = await import('../../src/holder-lock/hot-guard.mjs');
  const outer = enterHotLock();
  const inner = enterHotLock();
  try {
    inner(); inner();
    assert.equal(hotLockDepth(), 1);
    assert.throws(() => execFileSync(process.execPath, ['-e', '']), { code: 'exec-under-hot-lock' });
  } finally { inner(); outer(); outer(); }
  assert.equal(hotLockDepth(), 0);
});

test('ownOrigin is explicitly absent until the first local append', t => {
  const { store } = fixture(t);
  assert.equal(store.ownOrigin, null);
  store.admitWrites([]);
  inHotSection(() => store.append('project', [event], {}, 'fixture', [60]));
  assert.equal(typeof store.ownOrigin, 'string');
  assert.ok(store.ownOrigin.length > 0);
});

test('write admission is asked of Git outside the gate and never by a read; a gate write that skipped it is refused', t => {
  const { store } = fixture(t);
  const inGate = () => inHotSection(() => store.append('project', [event], {}, 'fixture', [60]));
  // A read never settles admission, so the gate (rank 60) still has to be told first.
  store.read();
  assert.throws(inGate, { code: 'event-store-admission-required' });
  assert.equal(store.ownOrigin, null, 'a refused write left no trace');
  store.admitWrites([]);
  inGate();
  assert.equal(typeof store.ownOrigin, 'string');
  assert.throws(() => store.admitWrites([60]), { code: 'event-store-seal-under-state' });
  // Outside the gate the first write settles admission itself.
  const fresh = fixture(t);
  assert.equal(fresh.store.append('project', [event]).events.length, 1);
});

// No other test makes the first admission fail and then lets the failure clear.
test('a write refused by a transient Git failure is admitted once the failure clears', { skip: process.platform !== 'linux' }, t => {
  const { store, repo } = fixture(t);
  const refs = path.join(repo, '.git/refs');
  const original = fs.statSync(refs).mode & 0o7777;
  fs.chmodSync(refs, 0o000);
  try {
    assert.throws(() => store.append('project', [event]), 'unreadable refs refuse the first write');
  } finally { fs.chmodSync(refs, original); }
  assert.equal(store.append('project', [event]).events.length, 1, 'the refusal outlived the failure that caused it');
});
