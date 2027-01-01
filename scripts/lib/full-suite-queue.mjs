// full-suite-queue.mjs -- machine-wide one-at-a-time queue for full-suite
// runs. Each full run already fans out across (almost) every CPU core, so
// two or three of them started at once from different sessions/worktrees do
// not finish sooner than running back to back -- they all slow down together
// and timing-sensitive tests start flaking under the load. Queuing keeps
// each run at full speed and makes the wait visible instead of silent.
//
// Not every test job is a full suite: a look at one test file does not need
// the queue, and waiting for it would only delay the run behind it. `isHeavyRun`
// is the one place that draws the line, so every door that starts work too big
// to run beside another run (a chosen run of many files, the affected-test
// selector and its whole-workspace cargo test) queues by the same rule.
//
// The queue is the `full-suite` kernel lock at `<state root>/locks/full-suite.lock`
// (packages/holder-lock/contracts/lock-registry.v1.json), one per machine and
// user, taken through the holder-lock crate behind the combined addon: one
// exclusive try on a description this process opens (`tryLockFile`), every POLL_MS. A run
// that dies releases it at once: there is no record to read and nothing stale
// to reclaim. The description is close-on-exec, so the suite's children never
// hold the queue; they get QUEUE_HELD_ENV instead, so a test that itself
// spawns the full-suite door never waits on the lock its own parent run holds.
//
// Beside that lock are the machine's test seats (`test-seat-<k>.lock`), as many
// as `verify.machine.testsAtOnce`: the ceiling on tests running at once, all
// runs together. A run takes them after the queue and hands their number to its
// children in SEATS_ENV (a run inside takes none and keeps to it). A run that
// waits for one holds `test-seat-wait.lock` shared, so a run working in batches
// gives its seats back between two.
//
// Run from a checkout, the addon comes with a host binary: FGOS_HOST_BIN (the
// run-tests door builds one first), or the activation above the checkout.
// Without one the run stops with `lock-driver-unavailable` and the way to run
// unqueued. On Windows the addon opens and locks the file in this
// process, which is the process a `LockFileEx` lock belongs to, so the queue
// needs no helper there; the holder of a lock is not listable there, and the wait
// message says so.

import fs from 'node:fs';
import path from 'node:path';
import { nativeDoor, tryLockFile } from './native-door.mjs';

export const QUEUE_HELD_ENV = 'FGOS_FULL_SUITE_QUEUE_HELD';
export const QUEUE_SWITCH_ENV = 'FGOS_FULL_SUITE_QUEUE';
export const SEATS_ENV = 'FGOS_TEST_PARALLEL';

/** The number of test seats a parent run handed down; 0 for none, or for a value that is no number of tests. */
export function inheritedSeats(env) {
  const count = Number(env[SEATS_ENV]);
  return Number.isInteger(count) && count > 0 ? count : 0;
}
/** What a run that cannot open the seats (a sandbox) runs at once. */
export const UNOPENABLE_PARALLEL = 2;
export const POLL_MS = 2000;
/** How often a run waiting for a test seat tries again. */
export const SEAT_POLL_MS = 500;
/** From this many chosen test files a run is a suite-sized job, not a look at a file. */
export const HEAVY_NODE_FILES = 100;
/** From this many Rust crates a `cargo test -p ...` is a suite-sized job of its own. */
export const HEAVY_CRATES = 6;

/**
 * Whether a job is heavy enough to wait in the queue. `nodeFiles` is the count of test files the job will run (a
 * full run counts them all, so it is always heavy); `rustScope` is `'workspace'` for the whole workspace, an array of
 * the crates `cargo test -p` will run, or null for no Rust at all. `suiteSizedFrom` is the configured
 * `verify.tests.adapters.node.suiteSizedFrom`; null means no count of files is suite-sized.
 */
export function isHeavyRun({ nodeFiles = 0, rustScope = null, suiteSizedFrom = HEAVY_NODE_FILES } = {}) {
  if (suiteSizedFrom !== null && nodeFiles >= suiteSizedFrom) return true;
  if (rustScope === 'workspace') return true;
  return Array.isArray(rustScope) && rustScope.length >= HEAVY_CRATES;
}

function sleepSync(ms) {
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
}

const LOCK_NAME = 'full-suite';
const unavailable = (detail) => Object.assign(
  new Error(`lock-driver-unavailable: ${detail} -- the full-suite queue needs it; set ${QUEUE_SWITCH_ENV}=off to run without queuing.`),
  { code: 'lock-driver-unavailable' },
);

let lockDoor = null; // { ns, capability }: the holder-lock capability is taken once per process
function door() {
  if (lockDoor) return lockDoor;
  let addon;
  try {
    addon = nativeDoor();
  } catch (err) {
    throw unavailable(err.message);
  }
  lockDoor = { ns: addon.holderLock, capability: addon.holderLock.take() };
  return lockDoor;
}

/** `<state root>/locks` of `env`: a non-blank FGOS_STATE_ROOT verbatim, else the holder-lock crate's formula. */
function lockRootOf(env) {
  const pinned = env.FGOS_STATE_ROOT;
  if (typeof pinned === 'string' && pinned.trim() !== '') return path.join(pinned, 'locks');
  return door().ns.stateRoot({ ...env }).lockRoot;
}

/** One try: a `release()` when this process now holds `lockPath`, else null (nothing is left open). */
function tryLock(lockPath, mode = 'ex') {
  const { ns, capability } = door();
  const { fd, answer } = tryLockFile(ns, capability, lockPath, mode);
  if (answer.result === 'unavailable') throw unavailable(answer.detail);
  if (answer.result !== 'acquired') return null;
  return () => {
    if (fd !== null) fs.closeSync(fd);
    ns.releaseFd(capability, answer.lock);
  };
}

function holderText(holders) {
  if (holders.kind !== 'list') return `holder not listable: ${holders.reason}`;
  return holders.holders.length > 0 ? `pid ${holders.holders.map((h) => h.pid).join(', ')}` : 'holder just left';
}

/**
 * Blocks until this process holds the full-suite lock, then returns a
 * `release()` function (idempotent, also run on process exit). Returns a
 * no-op release without locking when the queue is switched off
 * (`FGOS_FULL_SUITE_QUEUE=off`), a parent run already holds it
 * (QUEUE_HELD_ENV set) or holds test seats (SEATS_ENV set). `lockRoot` defaults to this machine's
 * `<state root>/locks`.
 */
export function acquireFullSuiteQueue({
  env = process.env,
  lockRoot,
  sleep = sleepSync,
  log = (msg) => console.error(msg),
  now = () => Date.now(),
} = {}) {
  if (env[QUEUE_SWITCH_ENV] === 'off' || env[QUEUE_HELD_ENV] === '1' || inheritedSeats(env)) return () => {};

  let unlock;
  let announced = null;
  const waitStart = now();
  const lockPath = path.join(lockRoot ?? lockRootOf(env), `${LOCK_NAME}.lock`);
  for (;;) {
    unlock = tryLock(lockPath);
    if (unlock) break;
    const holder = holderText(door().ns.holders(path.resolve(lockPath), LOCK_NAME));
    if (announced !== holder) {
      log(`run-tests: another full-suite run holds the machine-wide queue (${holder}) -- waiting. Set ${QUEUE_SWITCH_ENV}=off to skip the queue.`);
      announced = holder;
    }
    sleep(POLL_MS);
  }
  if (announced !== null) log(`run-tests: queue acquired after ${Math.round((now() - waitStart) / 1000)}s.`);

  let released = false;
  const release = () => {
    if (released) return;
    released = true;
    process.removeListener('exit', release);
    unlock();
  };
  process.on('exit', release);
  return release;
}

/**
 * Takes up to `wanted` of the machine's `ceiling` test seats, waiting while none is free and naming who holds them.
 * Answers `{ count, handDown, release }`: how many tests to run at once, whether the run's children must keep to it,
 * and the release (idempotent, also run on process exit). A run inside another takes none and keeps its number; the
 * queue switched off takes none and keeps `wanted`; a run that cannot open the seats runs UNOPENABLE_PARALLEL.
 */
export function acquireTestSeats({
  wanted,
  ceiling,
  env = process.env,
  lockRoot,
  sleep = sleepSync,
  log = (msg) => console.error(msg),
} = {}) {
  const none = (count, handDown) => ({ count, handDown, release: () => {} });
  const inherited = inheritedSeats(env);
  if (inherited) return none(inherited, true);
  if (env[QUEUE_SWITCH_ENV] === 'off') return none(wanted, false);

  const held = [];
  let waiting = null;
  let announced = null;
  const giveBack = () => {
    for (const unlock of held.splice(0)) unlock();
  };
  try {
    const root = lockRoot ?? lockRootOf(env);
    const seat = (name) => path.join(root, `test-seat-${name}.lock`);
    for (;;) {
      for (let k = 0; k < ceiling && held.length < wanted; k += 1) {
        const unlock = tryLock(seat(k));
        if (unlock) held.push(unlock);
      }
      if (held.length > 0) break;
      // Held shared while waiting, so a run between two batches sees it.
      waiting ??= tryLock(seat('wait'), 'sh');
      const pids = new Set();
      for (let k = 0; k < ceiling; k += 1) {
        const found = door().ns.holders(path.resolve(seat(k)), 'test-seat');
        if (found.kind === 'list') for (const holder of found.holders) pids.add(holder.pid);
      }
      const holders = pids.size > 0 ? `pid ${[...pids].join(', ')}` : 'holders not listable or just left';
      if (announced !== holders) {
        log(`run-tests: all ${ceiling} test seats of this machine are held (${holders}) -- waiting. Set ${QUEUE_SWITCH_ENV}=off to skip the queue.`);
        announced = holders;
      }
      sleep(SEAT_POLL_MS);
    }
  } catch (err) {
    giveBack();
    log(`run-tests: the test seats cannot be opened (${err.message}) -- running ${UNOPENABLE_PARALLEL} tests at once.`);
    return none(Math.min(UNOPENABLE_PARALLEL, ceiling), true);
  } finally {
    waiting?.();
  }

  const count = held.length;
  const release = () => {
    process.removeListener('exit', release);
    giveBack();
  };
  process.on('exit', release);
  return { count, handDown: true, release };
}
