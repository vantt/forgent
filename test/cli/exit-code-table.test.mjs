// The error-category exit codes live in one versioned JSON table (packages/host-runtime/contracts/exit-codes.v1.json). The Rust
// host embeds it (packages/host-runtime/rust/src/exit_codes.rs, whose own test reads every category back); the payload entry
// bin/fgos.mjs reads its validation code from the same file. This file owns the table's shape and the rule that the host
// names no literal error exit status of its own.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const table = JSON.parse(fs.readFileSync(path.join(ROOT, 'packages', 'host-runtime', 'contracts', 'exit-codes.v1.json'), 'utf8'));

test('the table is version 1 and no category code collides with ok, unexpected or the runner\'s busy code', () => {
  assert.equal(table.version, 1);
  assert.equal(table.ok, 0);
  assert.equal(table.unexpected, 1);
  assert.ok(Object.keys(table.categories).length > 0);
  for (const code of Object.values(table.categories)) {
    assert.ok(code > 1 && code !== 6, `category code ${code} collides with ok, unexpected or the runner's busy code`);
  }
});

test('the Rust host names no literal exit status: main.rs and the mailbox verbs read the table', () => {
  const sources = [
    'apps/fgos/src/main.rs',
    'apps/fgos/src/wiring/mailbox_verbs.rs',
    'apps/fgos/src/wiring/mailbox_verbs_unsupported.rs',
  ];
  for (const file of sources) {
    const source = fs.readFileSync(path.join(ROOT, file), 'utf8');
    assert.doesNotMatch(source, /process::exit\(\s*\d+\s*\)/, `${file} exits with a literal status`);
    assert.doesNotMatch(source, /const EXIT_\w+:\s*i32\s*=\s*\d/, `${file} declares a literal exit status`);
  }
});
