// test/runner/execution/unit-run-result-fixtures.test.mjs -- the golden Unit run results cover every outcome a
// reader can meet and carry every field Execution writes. That their derived facts (evaluations, infrastructure, the
// scope rule) are the ones the outcome rules give is proved in Rust, over the same files, by
// packages/execution/rust/tests/core_loops.rs (`the_golden_unit_results_carry_the_facts_the_outcome_rules_derive`).

import '../../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

// The outcome vocabulary as Execution records it (packages/execution/rust/tests/core_loops.rs replays the same tables).
const OUTCOME_TABLES = JSON.parse(fs.readFileSync(fileURLToPath(new URL('../../../packages/execution/contracts/core-loops/outcome.v1.json', import.meta.url)), 'utf8')).tables;
const { validOutcomes: VALID_OUTCOMES, notStarted: NOT_STARTED_OUTCOME, undetermined: UNDETERMINED_OUTCOME } = OUTCOME_TABLES;

const DIR = fileURLToPath(new URL('../../../packages/run-result/contracts/fixtures/', import.meta.url));
const fixtures = fs.readdirSync(DIR).filter((name) => /^unit-result\..+\.v1\.json$/.test(name)).sort()
  .map((name) => ({ name, ...JSON.parse(fs.readFileSync(path.join(DIR, name), 'utf8')) }));

const OUTCOMES_COVERED = [...VALID_OUTCOMES, NOT_STARTED_OUTCOME, UNDETERMINED_OUTCOME];

test('every outcome a reader can meet has a golden file, and each file is named for its id', () => {
  assert.deepEqual(
    [...new Set(fixtures.map((f) => f.data.outcome))].sort(),
    [...OUTCOMES_COVERED].sort(),
  );
  for (const { id, name, why } of fixtures) {
    assert.equal(name, `unit-result.${id}.v1.json`);
    assert.ok(typeof why === 'string' && why.length > 0, `${name} says what it pins`);
  }
  assert.ok(fixtures.some((f) => f.id === 'crash-recovered'));
});

/** A seat's output: complete is never null, and a reason names exactly the incomplete reports. */
function assertOutputShape(output, where) {
  assert.deepEqual(Object.keys(output), ['report', 'claim', 'complete', 'incompleteReason'], where);
  assert.equal(typeof output.complete, 'boolean', where);
  assert.equal(output.incompleteReason, output.complete ? null : output.incompleteReason, where);
  if (!output.complete) assert.ok(['no-report', 'seat-did-not-finish'].includes(output.incompleteReason), where);
  if (output.incompleteReason === 'no-report') assert.equal(output.report, null, where);
  if (output.report) assert.deepEqual(Object.keys(output.report), ['path', 'bytes', 'sha256'], where);
}

test('every golden file carries every field Execution writes, with its shape', () => {
  for (const { name, data } of fixtures) {
    assert.equal(typeof data.unitRunId, 'string', name);
    assert.ok(Array.isArray(data.results) && Array.isArray(data.findings), name);
    assert.equal(typeof data.infrastructure, 'boolean', name);
    assert.ok(Array.isArray(data.outOfScope) && Array.isArray(data.outOfScopeOnBranch), name);
    assert.ok(Array.isArray(data.evaluations) && Array.isArray(data.warnings), name);
    assert.ok(typeof data.started?.value === 'boolean' && (data.started.reason === null || typeof data.started.reason === 'string'), name);
    assert.deepEqual(Object.keys(data.launches).sort(), ['ceiling', 'ceilingHit', 'used'], name);
    assert.ok(typeof data.settled?.unit === 'boolean', name);
    for (const result of data.results) {
      assert.equal(typeof result.infrastructure, 'boolean', `${name} ${result.seat}`);
      if (result.runResult) assert.deepEqual(Object.keys(result.runResult.activity), ['turns', 'toolUses', 'transcriptPath'], `${name} ${result.seat}`);
      if (result.runResult) assert.ok(result.runResult.durationMs === null || (Number.isInteger(result.runResult.durationMs) && result.runResult.durationMs >= 0), `${name} ${result.seat}: durationMs is a whole number of milliseconds or null`);
      if (result.binding) assert.equal(typeof result.binding.family, 'string', `${name} ${result.seat}: a bound seat names its provider family`);
      if (result.runResult) assertOutputShape(result.output, `${name} ${result.seat}`);
      else assert.equal(result.output, undefined, `${name} ${result.seat}: a verify round has no seat output`);
    }
  }
});

test('an outcome that is no verdict is never read as a pass, and only the infrastructure outcomes are infrastructure', () => {
  for (const { name, data } of fixtures) {
    const infra = [NOT_STARTED_OUTCOME, 'execution-failure'].includes(data.outcome);
    assert.equal(data.infrastructure, infra, name);
  }
  const undetermined = fixtures.find((f) => f.id === 'undetermined').data;
  assert.deepEqual([undetermined.infrastructure, undetermined.evaluations], [false, []]);
});
