// Wiring proof of the host's detached Event Store children (spec §16, §14): a seal or sync child that fails, run by the
// real host, leaves one invocation-fault record, throttled within the interval. Which failure the host records is owned
// by apps/fgos/src/invocation_doors.rs (a_failed_event_store_child_is_recorded_with_the_failure_text_and_a_successful_or_silent_one_is_not),
// the throttle by packages/observe/rust/src/invocation_fault.rs (an_identical_fault_records_once_per_interval_...), and
// what a trigger seals and when a publish is due by packages/event-store/rust/tests/lifecycle.rs.
import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { addon, installFetchMapping, storeOf } from './phase07-fixture.mjs';
import { stateRootFromEnv } from '../../scripts/lib/host-bin.mjs';
import { initializeWorkRepository } from '../helpers/work-store-release.mjs';
import { macosGap } from '../helpers/macos-gaps.mjs';

const repoRoot = fileURLToPath(new URL('../..', import.meta.url));
const registryFiles = JSON.parse(fs.readFileSync(path.join(repoRoot, 'packages/event-store/contracts/consumers.v1.json'), 'utf8'))
  .consumers.map((entry) => path.join(repoRoot, entry.contractFile));

function workRepo(t) {
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-triggers-'));
  t.after(() => fs.rmSync(temp, { recursive: true, force: true }));
  const repo = path.join(temp, 'repo');
  const dir = initializeWorkRepository(repo);
  execFileSync('git', ['init', '--bare', '-q', path.join(temp, 'remote')]);
  execFileSync('git', ['-C', repo, 'remote', 'add', 'origin', path.join(temp, 'remote')]);
  const stateRoot = stateRootFromEnv();
  installFetchMapping({ repo, stateRoot });
  const resolved = addon.resolveEventStore(repo, stateRoot, repo, false);
  return { repo, dir, store: storeOf(addon.openStore(resolved, resolved.machineId, registryFiles, 'origin')) };
}
const addAt = (store, ageSec) => store.append('project', [{
  eventType: 'work.add', schemaVersion: 1, payload: { id: `item-${ageSec}` }, ts: new Date(Date.now() - ageSec * 1000).toISOString(),
}]);

/** The fault records of a project's invocation-fault log, oldest first. */
function faultRecords(dir) {
  const file = path.join(dir, 'logs', 'invocation-faults.jsonl');
  return fs.existsSync(file) ? fs.readFileSync(file, 'utf8').trim().split('\n').filter(Boolean).map((line) => JSON.parse(line)) : [];
}
const HOST = process.env.FGOS_HOST_BIN;
/** A locks directory others can write makes every seal refuse, while a read verb never takes that lock: group-writable
 * where there are modes, an access entry that lets Everyone write where there are access lists (Windows). */
const refuseSeals = (repo) => {
  const locks = path.join(repo, '.git/fgos/events/locks');
  if (process.platform === 'win32') execFileSync('icacls', [locks, '/grant', '*S-1-1-0:(OI)(CI)(W)'], { stdio: 'pipe' });
  else fs.chmodSync(locks, 0o775);
};

test('a detached seal or sync child that fails leaves a record and exits non-zero', { skip: macosGap('git-wal') }, (t) => {
  const { repo, dir, store } = workRepo(t);
  addAt(store, 3600);
  refuseSeals(repo);
  const env = { ...process.env }; delete env.FGOS_DISPATCH_DEPTH;
  for (const args of [['events', 'seal', '--stream', 'project'], ['events', 'sync', '--opportunistic']]) {
    const result = spawnSync(HOST, [...args, '--dir', repo], { cwd: repo, encoding: 'utf8', env });
    assert.notEqual(result.status, 0, `${args.join(' ')} fails with the locks directory refused`);
  }
  const faults = faultRecords(dir).filter((record) => record.faultClass === 'event-store-child');
  assert.deepEqual(faults.map((record) => record.argv.slice(0, 2)), [['events', 'seal'], ['events', 'sync']]);
  for (const record of faults) assert.match(record.message, /fgos doctor --fix/);
});

test('the same detached child failing again within the interval leaves no second record', { skip: macosGap('git-wal') }, (t) => {
  const { repo, dir, store } = workRepo(t);
  addAt(store, 3600);
  refuseSeals(repo);
  const env = { ...process.env }; delete env.FGOS_DISPATCH_DEPTH;
  const args = ['events', 'seal', '--stream', 'project', '--dir', repo];
  for (let run = 0; run < 3; run += 1) {
    const result = spawnSync(HOST, args, { cwd: repo, encoding: 'utf8', env });
    assert.notEqual(result.status, 0, 'every run still fails; only the record is throttled');
  }
  const faults = faultRecords(dir).filter((record) => record.faultClass === 'event-store-child');
  assert.equal(faults.length, 1, 'three identical failures inside one interval write one record');
});
