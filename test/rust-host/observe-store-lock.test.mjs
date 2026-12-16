// The observe store lock is one kernel lock file shared by any holder process and the Rust
// `fgos` host: a holder in another process must make `fgos metrics case open` wait, then time out by name. That a
// killed holder frees the lock at once does not depend on the holder being Node; the Rust lock
// tests own it.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { holdLockInChild } from '../helpers/hold-lock-in-child.mjs';

const HOST = process.env.FGOS_HOST_BIN;

function runCaseOpen(root, name) {
  const env = { ...process.env };
  for (const key of ['CLAUDE_CODE_SESSION_ID', 'CODEX_THREAD_ID', 'FGOS_SESSION_ID']) delete env[key];
  const child = spawn(HOST, ['metrics', 'case', 'open', name, '--harness', 'plain', '--dir', root], {
    env,
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  let out = '';
  child.stdout.on('data', (d) => (out += d));
  child.stderr.on('data', (d) => (out += d));
  return new Promise((resolve) => child.once('exit', (code) => resolve({ code, out })));
}

function tempRoot() {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-observe-lock-'));
  fs.mkdirSync(path.join(root, '.fgos'), { recursive: true });
  return root;
}

test('a holder of observe in another process makes the Rust command wait, then time out by name', { skip: !HOST }, async () => {
  const root = tempRoot();
  const holder = await holdLockInChild('observe', { fgosDir: path.join(root, '.fgos') });
  try {
    const started = Date.now();
    const res = await runCaseOpen(root, 'held-case');
    const waited = Date.now() - started;
    assert.notEqual(res.code, 0, res.out);
    assert.match(res.out, /observe-lock-timeout/);
    assert.ok(waited >= 3500, `must wait for the kernel lock before giving up: ${waited} ms`);
  } finally {
    holder.child.kill('SIGKILL'); await holder.exited;
    fs.rmSync(root, { recursive: true, force: true });
  }
});
