// repo-locks.mjs — the one door to the runner's repo locks: the main
// checkout mutex (rank 50). The worktree-admin mutex (rank 40) belongs to the checkout door. The
// per-target merge slot (rank 20) belongs to Land's own session (Git spec
// §9). Each is a kernel lock on an open file
// description taken through the holder-lock facade: no TTL, no heartbeat, no
// pid self-recognition. A holder that dies releases by dying.
//
// This module knows nothing about the event log.

import { acquire, lockHolders, HolderLockError } from '../holder-lock/index.mjs';

const MAIN_CHECKOUT = 'main-checkout';

/** Hold the lock `name` across `fn(handle)`, release in `finally`. `held`
 * and `timeout` answers become one named error, `lock-held`, which carries
 * the pids the kernel shows on the lock file (diagnostic only). */
async function withRepoLock(scope, name, params, label, fn, { waitMs } = {}) {
  const res = await acquire(scope, name, params, { waitMs });
  if (res.result !== 'acquired') {
    const holders = lockHolders(name, params);
    const pids = holders.kind === 'list' ? holders.holders.map((h) => h.pid) : [];
    throw new HolderLockError(
      'lock-held',
      `${label} is held by another process${pids.length ? ` (pid ${pids.join(', ')})` : ''}${res.result === 'timeout' ? ` after waiting ${res.waitedMs} ms` : ''}`,
      { lock: name, label, holders: pids, timedOut: res.result === 'timeout' },
    );
  }
  const { handle } = res;
  let failed = false;
  try {
    return await fn(handle);
  } catch (err) {
    failed = true;
    throw err;
  } finally {
    try {
      handle.release();
    } catch (err) {
      // A borrowed child still running when fn threw must not hide fn's own error.
      if (!failed) throw err;
    }
  }
}

/**
 * withMainCheckout(scope, purpose, fn, { fgosDir, waitMs }) — `fn(mainHandle)`
 * runs while this process holds the main checkout mutex. `purpose` only
 * names the operation in the error and in `lock-status`. Git writes use a
 * typed port with this verified main handle.
 */
export function withMainCheckout(scope, purpose, fn, { fgosDir, waitMs } = {}) {
  return withRepoLock(scope, MAIN_CHECKOUT, { fgosDir }, `main checkout (${purpose})`, fn, { waitMs });
}
