// fs-safe.mjs -- file-system safety helpers of repository tooling: refuse a symbolic link instead of following it,
// and name a temporary file no other process or thread can name.
import crypto from 'node:crypto';
import fs from 'node:fs';
import { threadId } from 'node:worker_threads';

/**
 * The one symlink-refusal rule of the scripts: lstat the path and refuse a symbolic link by name, never follow it
 * (a followed link copies foreign bytes or writes outside the root). Returns the lstat result. A missing path throws
 * the lstat error, or returns null when `optional` is set.
 */
export function refuseSymlink(entryPath, context, { optional = false } = {}) {
  let stat;
  try {
    stat = fs.lstatSync(entryPath);
  } catch (error) {
    if (optional && error.code === 'ENOENT') return null;
    throw error;
  }
  if (stat.isSymbolicLink()) {
    throw new Error(`Symlink refused in ${context}: ${entryPath}`);
  }
  return stat;
}

/**
 * The suffix of a write-then-rename temporary file. `pid` and a timestamp alone repeat: worker threads share one
 * pid, so the thread id and random bytes make every call distinct across processes and threads.
 */
export function uniqueTmpTag() {
  return `${process.pid}-${threadId}-${Date.now()}-${crypto.randomBytes(4).toString('hex')}`;
}
