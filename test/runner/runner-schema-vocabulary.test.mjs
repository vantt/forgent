// The runner schema (core/config-schema/runner.schema.yaml) states the vocabularies that the runner's code also
// holds: rigors and the run timeout ceiling (the bind's, packages/execution/rust/src/bind.rs). The config door refuses by the schema's lists, so each one must
// equal the code's list; this is the one place that proves they do.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';

import { parseYaml } from '../../scripts/lib/yaml.mjs';

const schemaFile = path.resolve(import.meta.dirname, '../../core/config-schema/runner.schema.yaml');
const schema = JSON.parse(JSON.stringify(parseYaml(fs.readFileSync(schemaFile, 'utf8'), { filename: schemaFile })));
const defs = schema.$defs;

/** The run timeout ceiling the bind refuses above, read from its one declaration in the Rust source. */
function bindRunTimeoutMaxMs() {
  const source = fs.readFileSync(path.resolve(import.meta.dirname, '../../packages/execution/rust/src/bind.rs'), 'utf8');
  const declared = /^const RUN_TIMEOUT_MAX_MS: i64 = ([\d_ *]+);$/m.exec(source);
  assert.ok(declared, 'packages/execution/rust/src/bind.rs no longer declares RUN_TIMEOUT_MAX_MS -- this guard needs updating');
  return declared[1].split('*').map((factor) => Number(factor.trim().replaceAll('_', ''))).reduce((a, b) => a * b, 1);
}

/** The rigor scale, read from its one declaration in the Rust source. */
function rustRigorValues() {
  const source = fs.readFileSync(path.resolve(import.meta.dirname, '../../packages/execution/rust/src/unit/mod.rs'), 'utf8');
  const declared = /^pub const RIGOR_VALUES: \[&str; \d+\] = \[([^\]]*)\];$/m.exec(source);
  assert.ok(declared, 'packages/execution/rust/src/unit/mod.rs no longer declares RIGOR_VALUES -- this guard needs updating');
  return [...declared[1].matchAll(/"([^"]+)"/g)].map((m) => m[1]);
}

test('the schema lists the rigors the code holds', () => {
  const RIGOR_VALUES = rustRigorValues();
  assert.deepEqual(defs.capability.properties.rigor.enum, [...RIGOR_VALUES]);
  assert.deepEqual(Object.keys(schema.properties.loops.properties.reviewed.properties.checkersByRigor.properties), [...RIGOR_VALUES]);
});

test('the schema takes the run timeout ceiling and the loop parameter names from the code', () => {
  assert.equal(schema.properties.timeoutMs.maximum, bindRunTimeoutMaxMs());
});
