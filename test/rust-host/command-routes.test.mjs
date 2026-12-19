import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

import { explainCommandRoute } from '../../scripts/explain-command-route.mjs';

// The route table and the verb manifest are hand-edited data; apps/fgos/src/routing.rs and help.rs prove they agree.
const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, '../..');
const EXPLAIN_SCRIPT = path.join(REPO_ROOT, 'scripts/explain-command-route.mjs');

test('explain-command-route explains a verb, hook and a pack and rejects unknown', () => {
  const versionInfo = explainCommandRoute('version');
  assert.equal(versionInfo.selector, 'version');
  assert.equal(versionInfo.operation_id, 'distribution.build.show');
  assert.equal(versionInfo.owner_path, 'packages/distribution/rust');
  assert.deepEqual(versionInfo.compatibility_tests, ['test/rust-host/command-routes.test.mjs']);

  const gateBypassInfo = explainCommandRoute('gate-bypass');
  assert.equal(gateBypassInfo.selector, 'gate-bypass');
  assert.equal(gateBypassInfo.operation_id, 'gate.level.show');
  assert.equal(gateBypassInfo.owner_path, 'packages/human-gate/rust');
  assert.deepEqual(gateBypassInfo.compatibility_tests, ['test/rust-host/command-routes.test.mjs']);

  const hookInfo = explainCommandRoute('hook');
  assert.equal(hookInfo.selector, 'hook');
  assert.equal(hookInfo.operation_id, undefined);
  assert.equal(hookInfo.owner_path, 'apps/fgos/src/routing.rs');
  assert.deepEqual(hookInfo.compatibility_tests, ['test/rust-host/command-routes.test.mjs']);

  const packInfo = explainCommandRoute('coding');
  assert.equal(packInfo.pack, 'coding');
  assert.equal(packInfo.operation_id, undefined);
  assert.equal(packInfo.owner_path, 'domains/coding/pack.yaml');

  const canIInfo = explainCommandRoute('can-i');
  assert.equal(canIInfo.operation_id, 'can-i.decide');
  assert.equal(canIInfo.argv_tail, true);

  assert.throws(
    () => {
      explainCommandRoute('bogus-selector');
    },
    /Unknown command selector: "bogus-selector"/
  );

  // CLI execution checks
  const versionOutput = execFileSync('node', [EXPLAIN_SCRIPT, 'version'], {
    cwd: REPO_ROOT,
    encoding: 'utf8',
  });
  assert.match(versionOutput, /operation_id: distribution\.build\.show/);
  assert.match(versionOutput, /owner_path: packages\/distribution\/rust/);

  const gateBypassOutput = execFileSync('node', [EXPLAIN_SCRIPT, 'gate-bypass'], {
    cwd: REPO_ROOT,
    encoding: 'utf8',
  });
  assert.match(gateBypassOutput, /operation_id: gate\.level\.show/);
  assert.match(gateBypassOutput, /owner_path: packages\/human-gate\/rust/);

  const packOutput = execFileSync('node', [EXPLAIN_SCRIPT, 'coding'], {
    cwd: REPO_ROOT,
    encoding: 'utf8',
  });
  assert.match(packOutput, /pack: coding \(verbs, sub-commands and flags in domains\/coding\/pack\.yaml\)/);
  assert.doesNotMatch(packOutput, /operation_id/);

  assert.throws(
    () => {
      execFileSync('node', [EXPLAIN_SCRIPT, 'bogus-selector'], {
        cwd: REPO_ROOT,
        encoding: 'utf8',
        stdio: ['pipe', 'pipe', 'pipe'],
      });
    },
    (err) => {
      assert.notEqual(err.status, 0);
      assert.match(err.stderr, /Unknown command selector: "bogus-selector"/);
      return true;
    }
  );
});
