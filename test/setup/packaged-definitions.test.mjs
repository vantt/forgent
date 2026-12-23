// packaged-definitions.test.mjs - the release's own definition tiers are judged here, by npm test,
// and never by `fgos doctor`: a shipped release cannot change after build. Doctor rows judge only the
// tiers a project supplies.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';

import { INSTALL_ROOT, checkAgentClaimsResolve, checkTaskSpecsResolve } from '../helpers/packaged-definitions.mjs';

test('every task-spec file a packaged domain operation or core skill names exists in the release source', () => {
  const result = checkTaskSpecsResolve();
  assert.equal(result.passed, true, result.message);
});

test('every packaged task-spec names agents and skills that the release source defines', () => {
  const result = checkAgentClaimsResolve(INSTALL_ROOT);
  assert.equal(result.passed, true, result.message);
});

test('every packaged domain has a compiled.json in step with its YAML', () => {
  const host = process.env.FGOS_HOST_BIN;
  assert.ok(host, 'FGOS_HOST_BIN is not set: run this file through node scripts/run-tests.mjs');
  const run = spawnSync(host, ['workflow', 'compile', '--check', '--dir', INSTALL_ROOT], { cwd: INSTALL_ROOT, encoding: 'utf8', env: process.env });
  assert.equal(run.status, 0, run.stdout + run.stderr);
});

// The listing is the host's (`fgos agents list`, the Rust reader behind the agent-type-names-unique doctor row); the
// doctor row itself does not judge the installed release's tiers, so this test does.
test('agent-type names are unique in every tier of the release source, including its own fgos/agents, and every definition has its shape', () => {
  const host = process.env.FGOS_HOST_BIN;
  assert.ok(host, 'FGOS_HOST_BIN is not set: run this file through node scripts/run-tests.mjs');
  const run = spawnSync(host, ['agents', 'list', '--json', '--dir', INSTALL_ROOT], { cwd: INSTALL_ROOT, encoding: 'utf8', env: process.env });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  const body = JSON.parse(run.stdout);
  const listing = body.data ?? body;
  assert.ok(listing.agents.length > 0, 'the release ships agent definitions');
  assert.deepEqual(listing.duplicates, []);
  assert.deepEqual(listing.ignored, []);
  assert.deepEqual(listing.agents.filter((agent) => agent.problems.length > 0).map((agent) => `${agent.source}: ${agent.problems.join('; ')}`), []);
});

// Packaged operation prompt templates: owned by packages/execution/engine/tests/contract.rs
// (`template_discovery_and_lookup_answer_as_node_did_over_every_tier_and_refusal`) over
// packages/execution/contracts/execution-contract/templates.json.

