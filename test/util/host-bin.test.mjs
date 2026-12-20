import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';
import { resolveHostBin, invokeHost } from '../../scripts/lib/host-bin.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, '../..');
const BUILT_HOST = process.env.FGOS_HOST_BIN || path.join(REPO_ROOT, 'target', 'debug', 'fgos');

test('resolveHostBin prioritizes process.env.FGOS_HOST_BIN', () => {
  const original = process.env.FGOS_HOST_BIN;
  try {
    process.env.FGOS_HOST_BIN = BUILT_HOST;
    const resolved = resolveHostBin(REPO_ROOT);
    assert.equal(resolved, BUILT_HOST);
  } finally {
    if (original !== undefined) {
      process.env.FGOS_HOST_BIN = original;
    } else {
      delete process.env.FGOS_HOST_BIN;
    }
  }
});

test('resolveHostBin returns null for a project with no activation, never another checkout\'s host', () => {
  const original = process.env.FGOS_HOST_BIN;
  const project = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-host-bin-none-'));
  try {
    delete process.env.FGOS_HOST_BIN;
    // process.cwd() is a checkout that may well have an active release; a directory elsewhere must not borrow it.
    assert.equal(resolveHostBin(project), null);
  } finally {
    if (original !== undefined) process.env.FGOS_HOST_BIN = original;
    fs.rmSync(project, { recursive: true, force: true });
  }
});

test('resolveHostBin returns the host of the project\'s own active release', {
  skip: process.platform === 'win32',
}, () => {
  const original = process.env.FGOS_HOST_BIN;
  const originalStore = process.env.FGOS_STATE_ROOT;
  const project = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-host-bin-active-'));
  const store = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-host-bin-store-'));
  try {
    delete process.env.FGOS_HOST_BIN;
    process.env.FGOS_STATE_ROOT = store;
    const artifactDigest = `sha256:${'c'.repeat(64)}`;
    const release = path.join(store, 'releases', artifactDigest);
    fs.mkdirSync(path.join(release, 'bin'), { recursive: true });
    fs.writeFileSync(path.join(release, 'bin', 'fgos'), '#!/bin/sh\n', { mode: 0o755 });
    fs.mkdirSync(path.join(project, '.fgos', 'installation'), { recursive: true });
    fs.writeFileSync(path.join(project, '.fgos', 'installation', 'activation.json'), JSON.stringify({ status: 'ready', artifactDigest }));
    assert.equal(resolveHostBin(project), path.join(release, 'bin', 'fgos'));
    assert.equal(resolveHostBin(path.join(project, '.fgos')), path.join(release, 'bin', 'fgos'), 'a .fgos path names its project');
    const below = path.join(project, 'a', 'b');
    fs.mkdirSync(below, { recursive: true });
    assert.equal(resolveHostBin(below), path.join(release, 'bin', 'fgos'), 'from below an activated project the walk finds it');
  } finally {
    if (original !== undefined) process.env.FGOS_HOST_BIN = original;
    if (originalStore === undefined) delete process.env.FGOS_STATE_ROOT;
    else process.env.FGOS_STATE_ROOT = originalStore;
    fs.rmSync(project, { recursive: true, force: true });
    fs.rmSync(store, { recursive: true, force: true });
  }
});

test('resolveHostBin finds the main checkout\'s active release from a linked worktree beside it, and from no other checkout', {
  skip: process.platform === 'win32',
}, () => {
  const original = process.env.FGOS_HOST_BIN;
  const originalStore = process.env.FGOS_STATE_ROOT;
  const base = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-host-bin-linked-'));
  const store = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-host-bin-linked-store-'));
  const git = (cwd, ...args) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@example.invalid', ...args], { cwd, stdio: 'ignore' });
  try {
    delete process.env.FGOS_HOST_BIN;
    process.env.FGOS_STATE_ROOT = store;
    const artifactDigest = `sha256:${'d'.repeat(64)}`;
    const release = path.join(store, 'releases', artifactDigest);
    fs.mkdirSync(path.join(release, 'bin'), { recursive: true });
    fs.writeFileSync(path.join(release, 'bin', 'fgos'), '#!/bin/sh\n', { mode: 0o755 });
    const activate = (root) => {
      fs.mkdirSync(path.join(root, '.fgos', 'installation'), { recursive: true });
      fs.writeFileSync(path.join(root, '.fgos', 'installation', 'activation.json'), JSON.stringify({ status: 'ready', artifactDigest }));
    };
    const repo = (name) => {
      const root = path.join(base, name);
      fs.mkdirSync(root);
      git(root, 'init', '-q');
      git(root, 'commit', '-q', '--allow-empty', '-m', 'init');
      return root;
    };
    const main = repo('main');
    const beside = path.join(base, 'main-worktrees', 'linked');
    git(main, 'worktree', 'add', '-q', beside, '-b', 'linked');
    assert.equal(resolveHostBin(beside), null, 'a main checkout with no activation gives a linked worktree no host');
    activate(main);
    assert.equal(resolveHostBin(beside), path.join(release, 'bin', 'fgos'), 'the linked worktree uses the main checkout\'s active release');
    const below = path.join(beside, 'a', 'b');
    fs.mkdirSync(below, { recursive: true });
    assert.equal(resolveHostBin(below), path.join(release, 'bin', 'fgos'), 'from below the linked worktree too');
    const other = repo('other');
    assert.equal(resolveHostBin(other), null, 'another checkout of another repository never borrows the host');
  } finally {
    if (original !== undefined) process.env.FGOS_HOST_BIN = original;
    if (originalStore === undefined) delete process.env.FGOS_STATE_ROOT;
    else process.env.FGOS_STATE_ROOT = originalStore;
    fs.rmSync(base, { recursive: true, force: true });
    fs.rmSync(store, { recursive: true, force: true });
  }
});

test('invokeHost runs metrics ping and returns envelope data', () => {
  const original = process.env.FGOS_HOST_BIN;
  try {
    process.env.FGOS_HOST_BIN = BUILT_HOST;
    const data = invokeHost(['metrics', 'ping'], { dir: REPO_ROOT });
    assert.equal(data.ok, true);
    assert.ok(typeof data.root === 'string');
  } finally {
    if (original !== undefined) {
      process.env.FGOS_HOST_BIN = original;
    } else {
      delete process.env.FGOS_HOST_BIN;
    }
  }
});

test('invokeHost throws host-unavailable when host cannot be resolved', () => {
  const original = process.env.FGOS_HOST_BIN;
  const project = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-host-bin-unavailable-'));
  try {
    delete process.env.FGOS_HOST_BIN;
    assert.throws(
      () => invokeHost(['metrics', 'ping'], { dir: project }),
      (err) => err.code === 'host-unavailable'
    );
  } finally {
    if (original !== undefined) process.env.FGOS_HOST_BIN = original;
    fs.rmSync(project, { recursive: true, force: true });
  }
});

test('invokeHost passes 64 KB payload with newlines and brackets through stdin intact', () => {
  const original = process.env.FGOS_HOST_BIN;
  try {
    process.env.FGOS_HOST_BIN = BUILT_HOST;
    // Generate 64 KB of text containing newlines, braces, brackets, quotes
    const chunk = 'Line with [brackets] and {braces} and "quotes"\n';
    const targetSize = 64 * 1024;
    const repeats = Math.ceil(targetSize / chunk.length);
    const payload = chunk.repeat(repeats).slice(0, targetSize);

    const data = invokeHost(['metrics', 'ping'], { input: payload, dir: REPO_ROOT });
    assert.equal(data.ok, true);
    assert.equal(data.stdin_len, targetSize);
    assert.equal(data.stdin_text, payload);
  } finally {
    if (original !== undefined) {
      process.env.FGOS_HOST_BIN = original;
    } else {
      delete process.env.FGOS_HOST_BIN;
    }
  }
});

test('invokeHost recognizes only supported old-host diagnostics', {
  skip: process.platform === 'win32',
}, () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-host-bin-old-'));
  const host = path.join(root, 'fgos');
  const original = process.env.FGOS_HOST_BIN;
  try {
    fs.writeFileSync(host, '#!/bin/sh\nprintf \'%s\\n\' \'fgos: unknown verb "convention". Usage: fgos <command> [args...]\' >&2\nexit 4\n', { mode: 0o755 });
    process.env.FGOS_HOST_BIN = host;
    assert.throws(
      () => invokeHost(['convention', 'check', '--all'], { dir: root }),
      (error) => error.code === 'host-version-mismatch' && error.status === 4,
    );

    fs.writeFileSync(host, '#!/bin/sh\nprintf \'%s\\n\' \'fgos: unknown convention subcommand "wat"\' >&2\nexit 4\n', { mode: 0o755 });
    assert.throws(
      () => invokeHost(['convention', 'wat'], { dir: root }),
      (error) => error.code === 'host-exec-error' && error.status === 4,
    );

    fs.writeFileSync(host, '#!/bin/sh\nprintf \'%s\\n\' \'fgos: unknown metrics subcommand "coverage". Available: ping\' >&2\nexit 4\n', { mode: 0o755 });
    assert.throws(
      () => invokeHost(['metrics', 'coverage'], { dir: root }),
      (error) => error.code === 'host-version-mismatch' && error.status === 4,
    );

    fs.writeFileSync(host, '#!/bin/sh\nprintf \'%s\\n\' \'{}\'\n', { mode: 0o755 });
    assert.throws(
      () => invokeHost(['convention', 'check', '--all'], { dir: root }),
      (error) => error.code === 'host-invalid-envelope',
    );
  } finally {
    if (original === undefined) delete process.env.FGOS_HOST_BIN;
    else process.env.FGOS_HOST_BIN = original;
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test('invokeHost bounds a hung host at five seconds', {
  skip: process.platform === 'win32',
}, () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-host-bin-timeout-'));
  const host = path.join(root, 'fgos');
  const original = process.env.FGOS_HOST_BIN;
  try {
    fs.writeFileSync(host, '#!/bin/sh\nexec sleep 10\n', { mode: 0o755 });
    process.env.FGOS_HOST_BIN = host;
    assert.throws(
      () => invokeHost(['convention', 'check', '--all'], { dir: root }),
      (error) => error.code === 'host-exec-error' && error.timedOut === true,
    );
  } finally {
    if (original === undefined) delete process.env.FGOS_HOST_BIN;
    else process.env.FGOS_HOST_BIN = original;
    fs.rmSync(root, { recursive: true, force: true });
  }
});

test('invokeHost starts the host in the cwd it is given and in this process\'s cwd by default', {
  skip: process.platform === 'win32',
}, () => {
  const original = process.env.FGOS_HOST_BIN;
  const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-host-bin-cwd-'));
  try {
    const host = path.join(scratch, 'host.sh');
    fs.writeFileSync(host, '#!/bin/sh\nprintf \'{"contract":"fgos.v1","data":{"cwd":"%s"}}\' "$PWD"\n', { mode: 0o755 });
    const where = path.join(scratch, 'where');
    fs.mkdirSync(where);
    process.env.FGOS_HOST_BIN = host;
    assert.equal(invokeHost(['events', 'status'], { dir: where, cwd: where }).cwd, fs.realpathSync(where));
    assert.equal(invokeHost(['events', 'status'], { dir: where }).cwd, fs.realpathSync(process.cwd()));
  } finally {
    if (original !== undefined) process.env.FGOS_HOST_BIN = original;
    else delete process.env.FGOS_HOST_BIN;
    fs.rmSync(scratch, { recursive: true, force: true });
  }
});
