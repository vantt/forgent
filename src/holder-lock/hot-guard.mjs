// Shared critical-section depth and process guard; no consumer dependencies.
import childProcess from 'node:child_process';
import nodeModule from 'node:module';
import { nativeDoor } from '../native/door.mjs';

/** Error raised by hot-lock operations. `code` is the contract name; `category` feeds
 * the CLI's exit-code table and is decided by the holder-lock crate from
 * packages/holder-lock/contracts/hot-lock.v1.json, not here. */
export class HotLockError extends Error {
  constructor(code, message, details = {}) {
    super(message);
    this.name = 'HotLockError';
    this.code = code;
    Object.assign(this, details);
  }

  /** Read from the crate when asked, so building the error never touches the native door. */
  get category() {
    return nativeDoor().holderLock.hotErrorCategory(this.code);
  }
}

// --- critical-section depth and the child-process guard ------------------

// The depth counter is adapter state: the crate owns the refusal (code and message), this module
// only knows when a call is inside a critical section and throws what the crate returns.
let depth = 0;
export function enterHotLock() {
  depth += 1;
  let released = false;
  return () => {
    if (released) return;
    released = true;
    depth = Math.max(0, depth - 1);
  };
}

/** Whether this process is inside a hot critical section right now. */
export function hotLockDepth() {
  return depth;
}

export function failIfInside(what) {
  if (depth > 0) {
    const { code, message } = nativeDoor().holderLock.hotExecRefusal(what);
    throw new HotLockError(code, message);
  }
}

function guarded(name, original) {
  const wrapper = function guardedChildProcessCall(...args) {
    failIfInside(`child_process.${name}`);
    return Reflect.apply(original, this, args);
  };
  // util.promisify.custom and friends live on the original as symbols.
  for (const key of Reflect.ownKeys(original)) {
    if (!(key in wrapper) || typeof key === 'symbol') {
      Object.defineProperty(wrapper, key, Object.getOwnPropertyDescriptor(original, key));
    }
  }
  wrapper.__hotLockGuard = true;
  return wrapper;
}

/** Wrap every child-process entry once per process, then re-sync the ESM
 * namespace so `import { execFileSync } from 'node:child_process'` that was
 * linked before this module loaded sees the wrapper too. */
function installChildProcessGuard() {
  for (const name of ['spawn', 'spawnSync', 'exec', 'execSync', 'execFile', 'execFileSync', 'fork']) {
    if (typeof childProcess[name] === 'function' && !childProcess[name].__hotLockGuard) {
      childProcess[name] = guarded(name, childProcess[name]);
    }
  }
  const proto = childProcess.ChildProcess?.prototype;
  if (proto && !proto.spawn.__hotLockGuard) proto.spawn = guarded('ChildProcess.prototype.spawn', proto.spawn);
  nodeModule.syncBuiltinESMExports();
}

installChildProcessGuard();

