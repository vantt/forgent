// Registry locks as a test sees them from outside: where a lock file lives, whether it is free, and a real
// child process that holds one. The holder is the host's own `probe-holder` role
// (`fgos internal holder-lock-helper probe-holder`, packages/holder-lock/rust/src/helper.rs), so the lock is
// taken by the holder-lock crate exactly as an fgOS process takes it.

import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { nativeDoor } from '../../scripts/lib/native-door.mjs';
import { resolveActiveHostBin } from '../../scripts/lib/host-bin.mjs';
import { holdLock, lockPath } from '../../scripts/lib/git-ports.mjs';

export { lockPath };

/** Whether nobody holds lock `name` right now (a lock file that was never created is free). */
export function lockIsFree(name, params = {}) {
  const file = lockPath(name, params);
  if (!fs.existsSync(file)) return true;
  return nativeDoor().holderLock.probe(file).result === 'free';
}

/** The processes holding lock `name` as the kernel shows them: `{ kind: 'list', holders }` or `{ kind: 'unlistable', reason }`. */
export function lockHolders(name, params = {}) {
  return nativeDoor().holderLock.holders(path.resolve(lockPath(name, params)), name);
}

/**
 * Takes lock `name` in this process through the addon, as an fgOS process does: the held lock of
 * `scripts/lib/git-ports.mjs` (`fd`, `release`, lendable to a Git port call) plus `borrow`, which runs a command
 * as the lock's borrower: the description at slot 3 and `FGOS_LOCK_FD=<name>:3`, so a hook in it can prove it runs
 * under the holder.
 */
export function takeLockHere(name, params = {}) {
  const held = holdLock(lockPath(name, params), name);
  held.borrow = (command, args, { cwd, env = process.env } = {}) =>
    spawnSync(command, args, { cwd, encoding: 'utf8', env: { ...env, FGOS_LOCK_FD: `${name}:3` }, stdio: ['ignore', 'pipe', 'pipe', held.fd] });
  return held;
}

/** `takeLockHere` in the answer shape of an acquisition: `{ result: 'acquired', handle }`. */
export const acquireHere = (name, params = {}) => ({ result: 'acquired', handle: takeLockHere(name, params) });

/**
 * Starts a child that takes lock `name` (`params` fill its path) and holds it until it is killed, for at most the
 * role's lifetime bound (60 s). Resolves once the lock is held: `{ child, exited }`, where `exited` resolves when the
 * child is gone. A holder that must outlive a command of unknown length is `holdLockUntilKilled`.
 */
export async function holdLockInChild(name, params, { readyTimeoutMs = 10000 } = {}) {
  const file = lockPath(name, params);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  const { bin } = resolveActiveHostBin({ cwd: process.cwd() });
  assert.ok(bin, 'holding a lock in a child needs the host binary (FGOS_HOST_BIN)');
  const child = spawn(bin, ['internal', 'holder-lock-helper', 'probe-holder', '--path', file], { stdio: ['ignore', 'pipe', 'pipe'] });
  return heldChild(name, child, readyTimeoutMs);
}

/**
 * `holdLockInChild` with no lifetime bound: a Node child that takes the lock through the addon (`takeLockHere`) and
 * holds it until it is killed, however long the command under test runs. Its stdin is the leash: it ends with the
 * process that started it.
 */
export async function holdLockUntilKilled(name, params, { readyTimeoutMs = 10000 } = {}) {
  fs.mkdirSync(path.dirname(lockPath(name, params)), { recursive: true });
  const script = `const { takeLockHere } = await import(${JSON.stringify(import.meta.url)});
takeLockHere(${JSON.stringify(name)}, ${JSON.stringify(params)});
process.stdin.on('end', () => process.exit(0)).resume();
process.stdout.write('R\\n');`;
  const child = spawn(process.execPath, ['--input-type=module', '-e', script], { stdio: ['pipe', 'pipe', 'pipe'] });
  return heldChild(name, child, readyTimeoutMs);
}

/** Waits until a holder child says it holds lock `name`. */
async function heldChild(name, child, readyTimeoutMs) {
  const exited = new Promise((resolve) => child.once('exit', resolve));
  let stderr = '';
  child.stderr.on('data', (chunk) => { stderr += chunk; });
  const ready = new Promise((resolve, reject) => {
    child.stdout.once('data', resolve);
    child.once('exit', (code) => reject(new Error(`the holder child exited (${code}) without taking ${name}: ${stderr}`)));
  });
  let timer;
  try {
    await Promise.race([ready, new Promise((_, reject) => { timer = setTimeout(() => reject(new Error(`the holder child never took ${name}`)), readyTimeoutMs); })]);
  } catch (err) {
    child.kill('SIGKILL');
    assert.fail(err.message);
  } finally {
    clearTimeout(timer);
  }
  return { child, exited };
}
