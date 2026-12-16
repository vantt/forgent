import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { holdLockInChild, lockIsFree, takeLockHere } from '../helpers/hold-lock-in-child.mjs';
import { git, mkTempDir, initRepo, installHook, initRepoWithHook, commitAsSession, commitCount, sessionEnv, HOOK_TEST_SKIP } from '../helpers/main-checkout-hook-repo.mjs';
import { writeProjectConfig } from '../helpers/config-fixture.mjs';

// Borrowing the main-checkout mutex through real git and the real
// pre-commit hook: fgOS's own commit passes as a borrower, anybody else is
// refused while fgOS holds main, and the lock outlives its owner until git
// exits. Every test uses a disposable repo.

const skip = HOOK_TEST_SKIP;
const HOLDER_MOD = fileURLToPath(new URL('../helpers/hold-lock-in-child.mjs', import.meta.url));
const sleep = (ms) => new Promise((resolve) => { setTimeout(resolve, ms); });

function subjects(repoRoot) {
  return git(repoRoot, ['log', '--format=%s']);
}

test('two children with the same FGOS_LOCK_FD env: the borrower passes, the sibling that opened the file itself is refused', { skip }, () => {
  const repoRoot = initRepoWithHook();
  const fgosDir = path.join(repoRoot, '.fgos');
  const held = takeLockHere('main-checkout', { fgosDir });
  try {
    fs.writeFileSync(path.join(repoRoot, 'borrowed.txt'), 'b\n');
    git(repoRoot, ['add', 'borrowed.txt']);
    const borrowed = held.borrow('git', ['commit', '-q', '-m', 'borrowed'], { cwd: repoRoot, env: sessionEnv() });
    assert.equal(borrowed.status, 0, borrowed.stderr);

    fs.writeFileSync(path.join(repoRoot, 'sibling.txt'), 's\n');
    git(repoRoot, ['add', 'sibling.txt']);
    const lockPath = path.join(fgosDir, 'locks', 'main-checkout.lock');
    const ownFd = fs.openSync(lockPath, fs.constants.O_RDWR);
    let sibling;
    try {
      sibling = spawnSync('git', ['commit', '-q', '-m', 'sibling'], {
        cwd: repoRoot,
        encoding: 'utf8',
        env: sessionEnv({ FGOS_LOCK_FD: 'main-checkout:3' }),
        stdio: ['ignore', 'pipe', 'pipe', ownFd],
      });
    } finally {
      fs.closeSync(ownFd);
    }
    assert.notEqual(sibling.status, 0);
    assert.match(sibling.stderr, /fgOS is writing the main checkout right now/);
    assert.doesNotMatch(subjects(repoRoot), /sibling/);
  } finally {
    held.release();
  }
});

test('the owner is SIGKILLed right after spawning a borrowed git commit: a contender stays out while git runs, then gets in', { skip }, async () => {
  const repoRoot = initRepoWithHook();
  const fgosDir = path.join(repoRoot, '.fgos');
  // The commit finishes slowly: a hook in the same hooks dir keeps git alive after the commit object exists.
  const slow = path.join(repoRoot, '.githooks', 'post-commit');
  fs.writeFileSync(slow, '#!/bin/sh\nsleep 2\n');
  fs.chmodSync(slow, 0o755);
  fs.writeFileSync(path.join(repoRoot, 'late.txt'), 'late\n');
  git(repoRoot, ['add', 'late.txt']);
  const marker = path.join(mkTempDir('fgos-owner-marker-'), 'spawned');
  const owner = spawn(process.execPath, ['--input-type=module', '-e', `
    import fs from 'node:fs';
    import { spawn } from 'node:child_process';
    import { takeLockHere } from ${JSON.stringify(HOLDER_MOD)};
    const held = takeLockHere('main-checkout', { fgosDir: ${JSON.stringify(fgosDir)} });
    const child = spawn('git', ['commit', '-q', '-m', 'orphaned'], { cwd: ${JSON.stringify(repoRoot)}, env: { ...process.env, FGOS_LOCK_FD: 'main-checkout:3' }, stdio: ['ignore', 'ignore', 'ignore', held.fd], detached: true });
    fs.writeFileSync(${JSON.stringify(marker)}, String(child.pid));
    setInterval(() => {}, 1000);
  `], { stdio: 'ignore', env: sessionEnv() });
  const deadline = Date.now() + 15_000;
  while (!fs.existsSync(marker)) {
    assert.ok(Date.now() < deadline, 'the owner never spawned git');
    await sleep(10);
  }
  const killedAt = Date.now();
  owner.kill('SIGKILL');
  await new Promise((resolve) => owner.once('exit', resolve));

  let blockedFor = 0;
  while (!lockIsFree('main-checkout', { fgosDir })) {
    assert.ok(Date.now() - killedAt < 30_000, 'the contender never got in');
    blockedFor = Date.now() - killedAt;
    await sleep(25);
  }
  // The contender gets in once git, the last holder of the description, is gone.
  takeLockHere('main-checkout', { fgosDir }).release();
  assert.ok(blockedFor >= 500, `the contender was held off only ${blockedFor} ms after the owner died while git was still running`);
  assert.match(subjects(repoRoot), /orphaned/, 'git finished its commit after its owner died');
});

test('a commit in another worktree never touches the main lock, even while fgOS holds main', { skip }, async () => {
  const mainRoot = initRepo('fgos-hook-away-main-');
  installHook(mainRoot, { absolute: true });
  const worktreeRoot = path.join(mkTempDir('fgos-hook-away-parent-'), 'worktree');
  git(mainRoot, ['worktree', 'add', '-b', 'fgw/away', worktreeRoot]);
  const holder = await holdLockInChild('main-checkout', { fgosDir: path.join(mainRoot, '.fgos') });
  try {
    const result = commitAsSession(worktreeRoot, { FGOS_SESSION_ID: 'session-away' });
    assert.equal(result.status, 0, result.stderr);
  } finally {
    holder.child.kill('SIGKILL');
    await holder.exited;
  }
});

test('a stale FGOS_LOCK_FD with no descriptor open falls through to the probe: free passes, held refuses', { skip }, async () => {
  const repoRoot = initRepoWithHook();
  const fgosDir = path.join(repoRoot, '.fgos');
  const stale = { FGOS_SESSION_ID: 'session-stale', FGOS_LOCK_FD: 'main-checkout:3' };
  const free = commitAsSession(repoRoot, stale);
  assert.equal(free.status, 0, free.stderr);

  const holder = await holdLockInChild('main-checkout', { fgosDir });
  try {
    const refused = commitAsSession(repoRoot, stale);
    assert.notEqual(refused.status, 0);
    assert.match(refused.stderr, /fgOS is writing the main checkout right now/);
  } finally {
    holder.child.kill('SIGKILL');
    await holder.exited;
  }
});

test('with no usable host binary the hook refuses the commit at the writer identity step, whether or not a holder keeps the lock', { skip }, async () => {
  const repoRoot = initRepoWithHook();
  const fgosDir = path.join(repoRoot, '.fgos');
  const holder = await holdLockInChild('main-checkout', { fgosDir });
  try {
    const refused = commitAsSession(repoRoot, { FGOS_SESSION_ID: 'session-nohost', FGOS_HOST_BIN: path.join(repoRoot, 'no-such-host') });
    assert.notEqual(refused.status, 0);
    // The lock cannot be asked of a host that is not there (no fgOS process can hold it either); the identity step is what stops the commit.
    assert.match(refused.stderr, /commit refused: cannot resolve the writer identity \(host-missing\)/);
    assert.match(refused.stderr, /FGOS_HOST_BIN=.*no-such-host/);
    assert.doesNotMatch(refused.stderr, /fgOS is writing the main checkout right now/);
  } finally {
    holder.child.kill('SIGKILL');
    await holder.exited;
  }
});
