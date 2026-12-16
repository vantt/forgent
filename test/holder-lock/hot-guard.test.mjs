// The child-process guard of src/holder-lock/hot-guard.mjs: every way to start a child throws inside a hot critical
// section, including a named ESM import linked before hot-guard.mjs loaded, and nothing throws outside it.

import '../helpers/process-tmp-root.mjs';
import { execFileSync, spawnSync, fork, exec } from 'node:child_process';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { promisify } from 'node:util';
import { hotLockDepth } from '../../src/holder-lock/hot-guard.mjs';
import { inHotSection } from '../helpers/hot-section.mjs';

const isExecUnderHotLock = (err) => err.code === 'exec-under-hot-lock' && /child_process\./.test(err.message);

test('a named execFileSync import throws inside the critical section and works outside', () => {
  assert.equal(execFileSync(process.execPath, ['-e', 'process.stdout.write("out")'], { encoding: 'utf8' }), 'out');
  inHotSection(() => {
    assert.equal(hotLockDepth(), 1);
    assert.throws(() => execFileSync(process.execPath, ['-e', '0']), isExecUnderHotLock);
  });
  assert.equal(hotLockDepth(), 0);
  assert.equal(execFileSync(process.execPath, ['-e', 'process.stdout.write("again")'], { encoding: 'utf8' }), 'again');
});

test('spawnSync, fork and exec throw inside the critical section', () => {
  inHotSection(() => {
    assert.throws(() => spawnSync(process.execPath, ['-e', '0']), isExecUnderHotLock);
    assert.throws(() => fork('no-such-script.mjs'), isExecUnderHotLock);
    assert.throws(() => exec('true'), isExecUnderHotLock);
  });
  const result = spawnSync(process.execPath, ['-e', '0']);
  assert.equal(result.status, 0);
});

test('the guard keeps util.promisify working on exec outside the critical section', async () => {
  const { stdout } = await promisify(exec)('printf ok');
  assert.equal(stdout, 'ok');
});

test('the error carries the call site stack', () => {
  inHotSection(() => {
    try {
      execFileSync(process.execPath, ['-e', '0']);
      assert.fail('expected the guard to throw');
    } catch (err) {
      assert.match(err.stack, /hot-guard\.test\.mjs/);
    }
  });
});
