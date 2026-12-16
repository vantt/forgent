import '../helpers/process-tmp-root.mjs';
import { activateGitFixture } from './worktree-native-fixture.helper.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { acquire, createLockScope, probe } from '../../src/holder-lock/index.mjs';
import { createCheckout, createClaimWorktree, createWorktree, removeWorktree } from '../../src/runner/worktree.mjs';
import { holdLockInChild } from '../helpers/hold-lock-in-child.mjs';
import { HOOK_TEST_SKIP } from '../helpers/main-checkout-hook-repo.mjs';

// `git worktree add` serialized by the worktree-admin mutex across real
// processes, with no checkpoint adapter anywhere.

const skip = HOOK_TEST_SKIP;
const WORKTREE_DOOR = fileURLToPath(new URL('../../src/runner/worktree.mjs', import.meta.url));
const HOLDER = fileURLToPath(new URL('../../src/holder-lock/index.mjs', import.meta.url));

function tempRepo() {
  const root = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-wt-admin-')));
  fs.mkdirSync(path.join(root, '.fgos'), { recursive: true });
  const git = (...args) => spawnSync('git', args, { cwd: root, encoding: 'utf8' });
  git('init', '-q', '-b', 'main');
  git('-c', 'user.email=t@example.com', '-c', 'user.name=T', 'commit', '-q', '--allow-empty', '-m', 'seed');
  activateGitFixture(root);
  return { root, fgosDir: path.join(root, '.fgos'), git };
}

/** A child that adds `count` worktrees, one `git worktree add` each, named after `tag`. */
function addingChild(root, base, tag, count, children) {
  const script = `
    import { createLockScope } from ${JSON.stringify(HOLDER)};
    import { createCheckout } from ${JSON.stringify(WORKTREE_DOOR)};
    for (let i = 0; i < ${count}; i += 1) {
      const dir = ${JSON.stringify(base)} + '/${tag}-' + i;
      createCheckout(${JSON.stringify(root)}, { path: dir, branch: 'fgw/${tag}-' + i, waitMs: ${CHILD_WAIT_MS}, scope: createLockScope('child') });
    }
  `;
  const child = spawn(process.execPath, ['--input-type=module', '-e', script], { stdio: ['ignore', 'ignore', 'pipe'] });
  children.push(child);
  let stderr = '';
  child.stderr.on('data', (chunk) => { stderr += chunk; });
  return new Promise((resolve) => child.once('exit', (code) => resolve({ code, stderr })));
}

/** `fn()` runs while `scope` holds the main checkout mutex (rank 50) of `fgosDir`; the mutex is released after. */
async function holdingMain(scope, fgosDir, fn, { waitMs } = {}) {
  const taken = await acquire(scope, 'main-checkout', { fgosDir }, { waitMs });
  assert.equal(taken.result, 'acquired', 'the main checkout mutex is free');
  try {
    return await fn();
  } finally {
    taken.handle.release();
  }
}

// 8 real processes race for the worktree-admin lock 20 times each (160 contained adds, about 35 s).
const ROUNDS = 20;
const TEST_TIMEOUT_MS = 240000;
// A child waits at least as long as the test itself may run, so contention under load waits instead of failing.
const CHILD_WAIT_MS = TEST_TIMEOUT_MS;

test(`8 processes adding worktrees for ${ROUNDS} rounds leave every worktree registered and intact`, { skip, timeout: TEST_TIMEOUT_MS }, async (t) => {
  const { root, git } = tempRepo();
  const children = [];
  // A failed or timed-out run must not leave adding children running.
  t.after(() => { for (const child of children) child.kill('SIGKILL'); });
  const base = path.join(root, 'wts');
  fs.mkdirSync(base);
  const results = await Promise.all(Array.from({ length: 8 }, (_, n) => addingChild(root, base, `p${n}`, ROUNDS, children)));
  for (const r of results) assert.equal(r.code, 0, r.stderr);
  const listed = git('worktree', 'list', '--porcelain').stdout.split('\n').filter((l) => l.startsWith('worktree '));
  assert.equal(listed.length, 1 + 8 * ROUNDS);
  const fsck = git('worktree', 'list');
  assert.equal(fsck.status, 0, fsck.stderr);
  assert.equal(fs.readdirSync(path.join(root, '.git', 'worktrees')).length, 8 * ROUNDS);
  assert.equal(git('branch', '--list', 'fgw/*').stdout.trim().split('\n').length, 8 * ROUNDS);
});

test('a process holding main does not block createCheckout, and worktree-admin does not block main', { skip }, async () => {
  const { root, fgosDir, git } = tempRepo();
  const mainHolder = await holdLockInChild('main-checkout', { fgosDir });
  try {
    const target = path.join(root, 'wt-while-main-held');
    createCheckout(root, { path: target, branch: 'fgw/a', waitMs: 2000, scope: createLockScope('add-while-main') });
    assert.equal(fs.existsSync(target), true);
    assert.equal(git('worktree', 'list').status, 0);
  } finally {
    mainHolder.child.kill('SIGKILL');
    await mainHolder.exited;
  }

  const adminHolder = await holdLockInChild('worktree-admin', { fgosDir });
  try {
    const entered = await holdingMain(createLockScope('main-while-admin'), fgosDir, () => 'in', { waitMs: 2000 });
    assert.equal(entered, 'in');
  } finally {
    adminHolder.child.kill('SIGKILL');
    await adminHolder.exited;
  }
});

test('createCheckout while the scope holds main is a lock-order-violation, nothing is created', { skip }, async () => {
  const { root, fgosDir } = tempRepo();
  const scope = createLockScope('holds-main');
  await holdingMain(scope, fgosDir, async () => {
    const target = path.join(root, 'wt-under-main');
    assert.throws(() => createCheckout(root, { path: target, branch: 'fgw/y', scope }), (err) => err.code === 'lock-order-violation');
    assert.equal(fs.existsSync(target), false);
  });
  assert.equal(probe('worktree-admin', { fgosDir }).result, 'free');
});

test('createClaimWorktree forks from startSha, not from the HEAD it would read now', { skip }, () => {
  const { root, git } = tempRepo();
  const startSha = git('rev-parse', 'HEAD').stdout.trim();
  git('-c', 'user.email=t@example.com', '-c', 'user.name=T', 'commit', '-q', '--allow-empty', '-m', 'moved');
  const worktreeDir = path.join(root, 'claims');
  const wt = createClaimWorktree(root, 'tsk-start', { worktreeDir, startSha, scope: createLockScope('claim-wt') });
  try {
    assert.equal(wt.reused, false);
    const head = spawnSync('git', ['rev-parse', 'HEAD'], { cwd: wt.path, encoding: 'utf8' }).stdout.trim();
    assert.equal(head, startSha);
  } finally {
    removeWorktree(root, wt.path, { force: true });
  }
});

test('createWorktree surfaces a held worktree-admin as lock-held, not a generic worktree failure', { skip }, async () => {
  const { root, fgosDir } = tempRepo();
  const holder = await holdLockInChild('worktree-admin', { fgosDir });
  try {
    const worktreeDir = path.join(root, 'claims');
    const scope = createLockScope('blocked-claim');
    assert.throws(
      () => createWorktree(root, 'tsk-blocked', { worktreeDir, scope, waitMs: 150 }),
      (err) => err.code === 'lock-held' && err.holders.includes(holder.child.pid),
    );
  } finally {
    holder.child.kill('SIGKILL');
    await holder.exited;
  }
});
