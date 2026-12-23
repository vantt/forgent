// test/helpers/compile-workflows.mjs — puts the workflow files a test wrote in force: the engine reads only the
// compiled form, so a fixture that writes YAML or JSON compiles it before the first call that loads a workflow.

import assert from 'node:assert/strict';
import { spawnFgos } from './cli-entry.mjs';

export function compileWorkflows(root) {
  const run = spawnFgos(['workflow', 'compile', '--dir', root], { cwd: root, encoding: 'utf8' });
  assert.equal(run.status, 0, run.stderr);
}
