import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import { fixture } from './land-fixture.mjs';
import { createGitPort } from '../../scripts/lib/git-ports.mjs';
import { macosGap } from '../helpers/macos-gaps.mjs';

test('Recovery lists and inspects an interrupted Land and delegates to its existing recovery', { skip: macosGap('git-wal') }, async () => {
  const f = fixture();
  try {
    const land = f.port();
    await land.prepare({operationId:'interrupted-land',request:f.request});
    land.close();
    const recovery = createGitPort('Recovery', f.options,f.loader);
    const listed = recovery.listPending();
    assert.equal(listed.complete,true);
    assert.deepEqual(listed.operations.map(o => [o.operationId,o.kind]),[['interrupted-land','Land']]);
    const inspected = recovery.inspectOperation({operationId:'interrupted-land'});
    assert.equal(inspected.terminal,false);
    assert.match(inspected.requestDigest,/^[a-f0-9]{64}$/);
    const reconciled = recovery.reconcile({operationId:'interrupted-land'});
    assert.deepEqual(reconciled,land.recover({operationId:'interrupted-land'}).receipt);
    assert.equal(recovery.listPending().operations.length,0);
    assert.equal(recovery.inspectOperation({operationId:'interrupted-land'}).terminal,true);
    // An id with no journal is no attempt at all: its own exact cause, so a
    // caller can start one instead of failing on any read error.
    assert.throws(() => recovery.inspectOperation({operationId:'never-journalled'}), err => JSON.parse(err.message).cause === 'git-operation-unknown');
  } finally { f.close(); }
});
test('Recovery terminal Restore replay delegates without changing its outcome', { skip: macosGap('git-wal') }, () => {
  const f = fixture();
  try {
    const restore = createGitPort('SafeRestore', f.options,f.loader);
    const request = {expectedHead:f.request.target,target:f.request.source,reason:'recovery contract'};
    const result = restore.apply({operationId:'restore',request});
    const recovery = createGitPort('Recovery', f.options,f.loader);
    assert.equal(recovery.inspectOperation({operationId:'restore'}).kind,'Restore');
    assert.deepEqual(recovery.reconcile({operationId:'restore'}),result);
    assert.deepEqual(recovery.listPending().operations,[]);
  } finally { f.close(); }
});
