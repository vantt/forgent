// Owning proof of the one lifecycle wrapper around a command (spec §16): which effects run, in which order, and which
// facts switch them off. It has its own file because the wrapper switches this process to hand-off sealing, which
// the inline-sealing cases of triggers.test.mjs cannot share. What a trigger seals and publishes is owned there.
import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { runWithEventStoreLifecycle } from '../../src/event-store/maintenance.mjs';

// A directory with no Event Store: every trigger against it ends with an error code instead of work.
function noStore(t) {
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-lifecycle-'));
  t.after(() => fs.rmSync(temp, { recursive: true, force: true }));
  return temp;
}

function harness(order) {
  return {
    recordFault: (faultClass, message) => { assert.equal(typeof message, 'string'); order.push(faultClass); },
  };
}

test('a dispatched worker runs the start trigger, the verb and the end trigger, and a start-trigger error is recorded', async (t) => {
  const cwd = noStore(t);
  const order = [];
  const result = await runWithEventStoreLifecycle({ cwd, dispatched: true, opensStore: true, ...harness(order) }, async () => { order.push('verb'); return 'answer'; });
  assert.equal(result, 'answer');
  assert.deepEqual(order, ['event-store-start-trigger', 'verb', 'event-store-end-trigger']);
});

test('the clone owner runs no start trigger; the verb and then the end trigger follow in that order', async (t) => {
  const cwd = noStore(t);
  const order = [];
  await runWithEventStoreLifecycle({ cwd, dispatched: false, opensStore: true, ...harness(order) }, async () => { order.push('verb'); });
  assert.deepEqual(order, ['verb', 'event-store-end-trigger'], 'a failed end trigger is recorded');
});

test('a verb that creates the store has no start trigger', async (t) => {
  const cwd = noStore(t);
  const plain = [];
  await runWithEventStoreLifecycle({ cwd, opensStore: true, ...harness(plain) }, async () => {});
  assert.deepEqual(plain, ['event-store-end-trigger']);
  const creating = [];
  await runWithEventStoreLifecycle({ cwd, dispatched: true, opensStore: true, creating: true, ...harness(creating) }, async () => {});
  assert.deepEqual(creating, ['event-store-end-trigger']);
});

test('a verb that does not open the store runs neither trigger', async (t) => {
  const cwd = noStore(t);
  const order = [];
  await runWithEventStoreLifecycle({ cwd, dispatched: true, opensStore: false, ...harness(order) }, async () => { order.push('verb'); });
  assert.deepEqual(order, ['verb']);
});

test('a verb that throws still gets its end trigger, and its error reaches the caller unchanged', async (t) => {
  const cwd = noStore(t);
  const order = [];
  const failure = new Error('verb refused');
  await assert.rejects(
    runWithEventStoreLifecycle({ cwd, opensStore: true, ...harness(order) }, async () => { throw failure; }),
    (error) => error === failure,
  );
  assert.deepEqual(order, ['event-store-end-trigger']);
});

test('a main checkout root that cannot be read is recorded and never replaced by the working directory', async (t) => {
  const cwd = noStore(t);
  const order = [];
  const unreadable = () => { throw Object.assign(new Error('git facts unreadable'), { code: 'git-facts-unreadable' }); };
  const faults = [];
  await runWithEventStoreLifecycle({
    cwd, trustedMain: unreadable, dispatched: true, opensStore: true,
    recordFault: (faultClass, message) => faults.push([faultClass, message]),
  }, async () => { order.push('verb'); });
  assert.deepEqual(faults, [['event-store-start-trigger', 'git-facts-unreadable'], ['event-store-end-trigger', 'git-facts-unreadable']]);
  assert.deepEqual(order, ['verb']);
});

