// `main-checkout-reset` under the main checkout mutex: the holder is a real process holding a real kernel
// lock, and the verb runs as a real CLI child. The fence of a lock's holders is the holder-lock crate's
// (`packages/holder-lock/rust/src/fence.rs`, with `apps/fgos/tests/cli_tests.rs` for the verb).
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { spawn, execFileSync } from 'node:child_process';
import { holdLockInChild } from '../helpers/hold-lock-in-child.mjs';
import { fgosProcess } from '../helpers/cli-entry.mjs';
import { macosGap } from '../helpers/macos-gaps.mjs';
import { commitFile, envelopeData, gitHead, initGitCwdFast, run } from './helpers/fgos-cli-harness.mjs';

function lockStatus(cwd) {
  const result = run(cwd, ['lock-status']);
  assert.equal(result.status, 0, result.stderr);
  return envelopeData(result.stdout);
}

function runAsync(cwd, args) {
  return new Promise((resolve) => {
    const entry = fgosProcess(args, { ...process.env, FGOS_SESSION_ID: 'fgos-lock-fence-test' });
    const child = spawn(entry.command, entry.args, { cwd, env: entry.env, stdio: ['ignore', 'pipe', 'pipe'] });
    let stdout = '';
    let stderr = '';
    child.stdout.on('data', (d) => { stdout += d; });
    child.stderr.on('data', (d) => { stderr += d; });
    child.on('exit', (status) => resolve({ status, stdout, stderr }));
  });
}

test('main-checkout-reset while another process holds main: refuses with the lock and the holder pid, touches no file', { skip: macosGap('lock-driver') }, async () => {
  const cwd = initGitCwdFast();
  commitFile(cwd, 'second.txt');
  const target = gitHead(cwd);
  commitFile(cwd, 'third.txt');
  const head = gitHead(cwd);
  fs.writeFileSync(path.join(cwd, 'untracked-work.txt'), 'in flight\n');
  execFileSync('git', ['add', 'untracked-work.txt'], { cwd });
  const stagedBefore = execFileSync('git', ['diff', '--cached', '--name-only'], { cwd, encoding: 'utf8' });

  const holder = await holdLockInChild('main-checkout', { fgosDir: path.join(cwd, '.fgos') });
  try {
    const result = await runAsync(cwd, ['main-checkout-reset', '--sha', target, '--confirm']);
    assert.equal(result.status, 7, result.stderr);
    // Windows cannot list another process's holder, so the refusal names the lock without a pid there.
    const holderPid = process.platform === 'win32' ? '' : ` \\(pid ${holder.child.pid}\\)`;
    assert.match(result.stderr, new RegExp(`main checkout \\(reset\\) is held by another process${holderPid}`));
    assert.equal(gitHead(cwd), head, 'HEAD did not move');
    assert.equal(execFileSync('git', ['diff', '--cached', '--name-only'], { cwd, encoding: 'utf8' }), stagedBefore, 'the index is untouched');
    assert.equal(fs.readFileSync(path.join(cwd, 'untracked-work.txt'), 'utf8'), 'in flight\n');
  } finally {
    holder.child.kill('SIGKILL');
    await holder.exited;
  }

  const after = run(cwd, ['main-checkout-reset', '--sha', target, '--confirm']);
  assert.equal(after.status, 0, after.stderr);
  assert.equal(gitHead(cwd), target, 'once main is free the reset runs');
  assert.equal(lockStatus(cwd).mainCheckout.outcome, 'free', 'the reset released main');
});
