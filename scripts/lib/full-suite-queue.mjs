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
// exclusive try on a description this process opens, every POLL_MS. A run
// that dies releases it at once: there is no record to read and nothing stale
// to reclaim. The description is close-on-exec, so the suite's children never
// hold the queue; they get QUEUE_HELD_ENV instead, so a test that itself
// spawns the full-suite door never waits on the lock its own parent run holds.
//
// Run from a checkout, the addon comes with a host binary: FGOS_HOST_BIN (the
// run-tests door builds one first), or the activation above the checkout.
// Without one, or on Windows (whose lock lives in a helper process, not a
// shared description), the run stops with `lock-driver-unavailable` and the
// way to run unqueued.

import fs from 'node:fs';
import path from 'node:path';
import { nativeDoor } from './native-door.mjs';

export const QUEUE_HELD_ENV = 'FGOS_FULL_SUITE_QUEUE_HELD';
export const QUEUE_SWITCH_ENV = 'FGOS_FULL_SUITE_QUEUE';
export const POLL_MS = 2000;
/** From this many chosen test files a run is a suite-sized job, not a look at a file. */
export const HEAVY_NODE_FILES = 100;
/** From this many Rust crates a `cargo test -p ...` is a suite-sized job of its own. */
export const HEAVY_CRATES = 6;

/**
 * Whether a job is heavy enough to wait in the queue. `nodeFiles` is the count of test files the job will run (a
 * full run counts them all, so it is always heavy); `rustScope` is `'workspace'` for the whole workspace, an array of
 * the crates `cargo test -p` will run, or null for no Rust at all. This is the repository's own harness rule, not a
 * project setting: a config key for it would be a separate item.
 */
export function isHeavyRun({ nodeFiles = 0, rustScope = null } = {}) {
  if (nodeFiles >= HEAVY_NODE_FILES) return true;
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
  if (process.platform === 'win32') throw unavailable('Windows keeps a kernel lock in a helper process, which this queue does not run');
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

/** One exclusive try: a `release()` when this process now holds `lockPath`, else null (the description is closed). */
function tryLock(lockPath) {
  const { ns, capability } = door();
  fs.mkdirSync(path.dirname(lockPath), { recursive: true });
  const fd = fs.openSync(lockPath, fs.constants.O_RDWR | fs.constants.O_CREAT, 0o644);
  let answer;
  try {
    answer = ns.lockFd(capability, fd, 'ex', { kind: 'try' }, ns.killWaitMs(), []);
  } catch (err) {
    fs.closeSync(fd);
    throw err;
  }
  if (answer.result !== 'acquired') {
    fs.closeSync(fd);
    if (answer.result === 'unavailable') throw unavailable(answer.detail);
    return null;
  }
  return () => {
    fs.closeSync(fd);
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
 * (`FGOS_FULL_SUITE_QUEUE=off`) or a parent run already holds it
 * (QUEUE_HELD_ENV set). `lockRoot` defaults to this machine's
 * `<state root>/locks`.
 */
export function acquireFullSuiteQueue({
  env = process.env,
  lockRoot,
  sleep = sleepSync,
  log = (msg) => console.error(msg),
  now = () => Date.now(),
} = {}) {
  if (env[QUEUE_SWITCH_ENV] === 'off' || env[QUEUE_HELD_ENV] === '1') return () => {};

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
