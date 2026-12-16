// A hot critical section for a test: what a store write under the hot mutex used to open, without the record. The
// depth and the child-process guard are src/holder-lock/hot-guard.mjs's; this only enters and leaves around `fn`.
import { enterHotLock } from '../../src/holder-lock/hot-guard.mjs';

/** Runs `fn` inside one hot critical section and leaves it however `fn` ends. */
export function inHotSection(fn) {
  const leave = enterHotLock();
  try {
    return fn();
  } finally {
    leave();
  }
}
