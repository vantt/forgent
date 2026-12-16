// The login stores of the committed project config (test/fixtures/committed-config.yaml): an invocation that declares
// one is confined, keys the store by its own CLI and does not point its env at the real store, and an id never names
// the account it is leased. How a seat binds over that config (each executor confined, the tier walk, the CLIs a
// machine has) is proved in Rust by packages/execution/rust/tests/golden_bind.rs over
// packages/execution/contracts/bind.v1.json; the Node bind this file once drove was retired in harden 5n.

import '../../helpers/process-tmp-root.mjs';
import { committedRunnerConfig } from '../../helpers/committed-config.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import path from 'node:path';

const executors = committedRunnerConfig().executors;

test('every invocation that declares a login store reads the store its command logs in', () => {
  for (const [executorId, entry] of Object.entries(executors)) {
    for (const inv of entry.invocations ?? []) {
      const store = inv.credentialStore;
      if (!store) continue;
      const label = `${executorId}/${inv.id}`;
      assert.equal(inv.confinement?.backend, 'bwrap', `${label}: only a confined invocation reads a store through a private home`);
      assert.equal(store.use, path.basename(inv.command), `${label}: the store key is the command's CLI`);
      assert.equal(inv.env?.[store.homeEnv], undefined, `${label}: the driver sets ${store.homeEnv}; env does not point at the real store`);
    }
  }
});

test('every confined invocation with a login account declares its store, and the id of one names no account', () => {
  const named = /-(fgovn|tetnu|tetcu72|vantt|openrouter|gemini-tetcu72)$/;
  for (const [executorId, entry] of Object.entries(executors)) {
    for (const inv of entry.invocations ?? []) {
      if (inv.credentialStore) assert.doesNotMatch(inv.id, named, `${executorId}/${inv.id}: an account is leased at launch, so the id does not carry its name`);
    }
  }
});
