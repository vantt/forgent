// Wiring proof of the host's detached Store children (spec §16, §14): a seal or sync child that fails, run by the
// real host, leaves one invocation-fault record, throttled within the interval. Which failure the host records is owned
// by apps/fgos/src/invocation_doors.rs (a_failed_store_child_is_recorded_with_the_failure_text_and_a_successful_or_silent_one_is_not),
// the throttle by packages/observe/rust/src/invocation_fault.rs (an_identical_fault_records_once_per_interval_...), and
// what a trigger seals and when a publish is due by apps/fgos/src/wiring/store_triggers.rs.
import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fixture } from './host-fixture.mjs';
import { macosGap } from '../helpers/macos-gaps.mjs';

/** A project with a Store holding one event, and the directory its fault log is kept in. */
function workRepo(t) {
  const f = fixture(t, { remote: true });
  f.write();
  return { ...f, dir: path.join(f.repo, '.fgos') };
}

/** The fault records of a project's invocation-fault log, oldest first. */
function faultRecords(dir) {
  const file = path.join(dir, 'logs', 'invocation-faults.jsonl');
  return fs.existsSync(file) ? fs.readFileSync(file, 'utf8').trim().split('\n').filter(Boolean).map((line) => JSON.parse(line)) : [];
}
/** A database that is no database makes every seal and sync refuse. */
const refuseSeals = (repo) => {
  const database = path.join(repo, '.git/fgos/events/store.db');
  for (const beside of ['-wal', '-shm']) fs.rmSync(database + beside, { force: true });
  fs.writeFileSync(database, 'not a database');
};

test('a detached seal or sync child that fails leaves a record and exits non-zero', { skip: macosGap('git-wal') }, (t) => {
  const f = workRepo(t);
  refuseSeals(f.repo);
  for (const args of [['events', 'seal', '--stream', 'project'], ['events', 'sync', '--opportunistic']]) {
    assert.notEqual(f.run([...args, '--dir', f.repo]).status, 0, `${args.join(' ')} fails on a damaged database`);
  }
  const faults = faultRecords(f.dir).filter((record) => record.faultClass === 'store-child');
  assert.deepEqual(faults.map((record) => record.argv.slice(0, 2)), [['events', 'seal'], ['events', 'sync']]);
  for (const record of faults) assert.match(record.message, /store-integrity/);
});

test('the same detached child failing again within the interval leaves no second record', { skip: macosGap('git-wal') }, (t) => {
  const f = workRepo(t);
  refuseSeals(f.repo);
  for (let run = 0; run < 3; run += 1) {
    const result = f.run(['events', 'seal', '--stream', 'project', '--dir', f.repo]);
    assert.notEqual(result.status, 0, 'every run still fails; only the record is throttled');
  }
  const faults = faultRecords(f.dir).filter((record) => record.faultClass === 'store-child');
  assert.equal(faults.length, 1, 'three identical failures inside one interval write one record');
});
