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

test('explain-command-route explains native and legacy selectors and rejects unknown', () => {
  const versionInfo = explainCommandRoute('version');
  assert.equal(versionInfo.selector, 'version');
  assert.equal(versionInfo.route_kind, 'native');
  assert.equal(versionInfo.operation_id, 'distribution.build.show');
  assert.equal(versionInfo.owner_path, 'packages/distribution/rust');
  assert.deepEqual(versionInfo.compatibility_tests, ['test/rust-host/command-routes.test.mjs']);

  const gateBypassInfo = explainCommandRoute('gate-bypass');
  assert.equal(gateBypassInfo.selector, 'gate-bypass');
  assert.equal(gateBypassInfo.route_kind, 'native');
  assert.equal(gateBypassInfo.operation_id, 'gate.level.show');
  assert.equal(gateBypassInfo.owner_path, 'packages/human-gate/rust');
  assert.deepEqual(gateBypassInfo.compatibility_tests, ['test/rust-host/command-routes.test.mjs']);

  const rebuildInfo = explainCommandRoute('rebuild');
  assert.equal(rebuildInfo.selector, 'rebuild');
  assert.equal(rebuildInfo.route_kind, 'legacy-cli');
  assert.equal(rebuildInfo.legacy_payload, 'legacy-node');
  assert.equal(rebuildInfo.owner_path, 'src/cli/command-registry.mjs');
  assert.deepEqual(rebuildInfo.compatibility_tests, ['test/rust-host/command-routes.test.mjs']);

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
  assert.match(versionOutput, /route_kind: native/);
  assert.match(versionOutput, /operation_id: distribution\.build\.show/);
  assert.match(versionOutput, /owner_path: packages\/distribution\/rust/);

  const gateBypassOutput = execFileSync('node', [EXPLAIN_SCRIPT, 'gate-bypass'], {
    cwd: REPO_ROOT,
    encoding: 'utf8',
  });
  assert.match(gateBypassOutput, /route_kind: native/);
  assert.match(gateBypassOutput, /operation_id: gate\.level\.show/);
  assert.match(gateBypassOutput, /owner_path: packages\/human-gate\/rust/);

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
