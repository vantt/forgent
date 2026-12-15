// test/setup/yaml-parse-failures.test.mjs — a Workflow file that cannot be parsed never stops `fgos doctor`: every row
// still runs. What each row says of the file is the Rust doctor's own test (apps/fgos/src/wiring/doctor/workflow.rs).

import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';

import { registryEntries, runHostDoctor } from './helpers/setup-checks-harness.mjs';

function makeProject(t) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-yaml-failures-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  execFileSync('git', ['init', '-q'], { cwd: root });
  return {
    root,
    write(rel, text) {
      fs.mkdirSync(path.dirname(path.join(root, rel)), { recursive: true });
      fs.writeFileSync(path.join(root, rel), text);
    },
  };
}

const MALFORMED_WORKFLOW = 'id: broken\nsteps:\n  - id: a\n   units: [\n';

test('fgos doctor still runs and lists every check when a workflow file is malformed', (t) => {
  const { root, write } = makeProject(t);
  write('core/workflows/broken.yaml', MALFORMED_WORKFLOW);
  // boundary: the loop that runs every registered row and survives a failing one belongs to the doctor verb; no lower layer runs the whole list.
  const run = runHostDoctor(['--json'], { cwd: root });
  assert.equal(run.status, 0, run.stderr);
  const checks = JSON.parse(run.stdout).data.checks;
  assert.deepEqual(checks.map((c) => c.id), registryEntries().rows.map((row) => row.id), 'every row of the registry ran');
  const byId = Object.fromEntries(checks.map((c) => [c.id, c]));
  assert.match(byId['workflow-capabilities-configured'].message, /core\/workflows\/broken\.yaml: cannot be parsed/);
});
