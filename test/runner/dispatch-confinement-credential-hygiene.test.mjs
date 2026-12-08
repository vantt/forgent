import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import {
  resolveConfinementTempRoot,
  ensurePrivateDir,
} from '../../src/runner/dispatch/confinement/cleanup.mjs';

// The private-home directory rules of the Node cleanup module: owner-only levels under a named root and a shared
// root name that another user owns is never reused. The launch that allocates a home, copies a login into it and
// removes it is the Rust driver's (packages/execution/engine/tests/confinement_driver.rs).

const modeOf = (p) => fs.statSync(p).mode & 0o777;

function fixture() {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-cred-hygiene-'));
  const tempRoot = path.join(tmp, 'fgos-confinement');
  return { tmp, tempRoot, cleanup: () => fs.rmSync(tmp, { recursive: true, force: true }) };
}

test('ensurePrivateDir refuses a path outside its root and never touches levels above it', () => {
  const f = fixture();
  try {
    fs.chmodSync(f.tmp, 0o755);
    ensurePrivateDir(path.join(f.tempRoot, 'a', 'b'), { root: f.tempRoot });
    assert.equal(modeOf(f.tmp), 0o755, 'parent of the root is left alone');
    assert.equal(modeOf(path.join(f.tempRoot, 'a')), 0o700);
    assert.throws(() => ensurePrivateDir(path.join(f.tmp, 'elsewhere'), { root: f.tempRoot }), /not inside/);
  } finally { f.cleanup(); }
});

test('a link under the shared root name owned by another user is not followed into a directory of this user', () => {
  if (typeof process.getuid !== 'function' || process.getuid() === 0) return;
  const base = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-root-link-'));
  try {
    const mine = path.join(base, 'mine');
    fs.mkdirSync(mine);
    const link = path.join(base, 'fgos-confinement');
    fs.symlinkSync(mine, link);
    const realLstat = fs.lstatSync;
    fs.lstatSync = (p, ...rest) => {
      const st = realLstat(p, ...rest);
      return p === link ? Object.assign(Object.create(Object.getPrototypeOf(st)), st, { uid: process.getuid() + 1 }) : st;
    };
    try {
      assert.equal(resolveConfinementTempRoot(base), `${link}-${process.getuid()}`);
    } finally { fs.lstatSync = realLstat; }
  } finally { fs.rmSync(base, { recursive: true, force: true }); }
});

test('a root owned by another user is not reused: a per-uid root is chosen', () => {
  if (typeof process.getuid !== 'function') return;
  const base = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-root-owner-'));
  try {
    assert.equal(resolveConfinementTempRoot(base), path.join(base, 'fgos-confinement'));
    // `/` is root-owned and exists: stands in for a shared name someone else created.
    if (process.getuid() !== 0) {
      const foreign = path.join(base, 'fgos-confinement');
      fs.mkdirSync(foreign);
      const realLstat = fs.lstatSync;
      fs.lstatSync = (p, ...rest) => {
        const st = realLstat(p, ...rest);
        return p === foreign ? Object.assign(Object.create(Object.getPrototypeOf(st)), st, { uid: process.getuid() + 1 }) : st;
      };
      try {
        assert.equal(resolveConfinementTempRoot(base), `${foreign}-${process.getuid()}`);
      } finally { fs.lstatSync = realLstat; }
    }
  } finally { fs.rmSync(base, { recursive: true, force: true }); }
});
