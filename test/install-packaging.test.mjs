// test/install-packaging.test.mjs -- the source payload's `files` declaration in package.json.
//
// The release builder stages the source payload from the entries package.json declares in `files`
// (packages/distribution/rust/src/source_payload.rs). The npm install channel and its pack -> install -g
// end-to-end proof are retired: there is no npm channel, installs go through fgctl.
import './helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

test('the payload never declares generated per-machine hook files', () => {
  // .agents/hooks.json is written by `fgos setup` with absolute paths of the machine that ran it;
  // declaring the whole .agents directory would ship the builder's paths in every release.
  const pkg = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, 'package.json'), 'utf8'));
  for (const entry of pkg.files) {
    assert.notEqual(entry, '.agents', 'declare .agents/skills, not the whole .agents directory');
    assert.ok(
      !'.agents/hooks.json'.startsWith(entry.replace(/\/$/, '') + '/') && entry !== '.agents/hooks.json',
      `files entry "${entry}" would pack .agents/hooks.json`,
    );
  }
  assert.ok(pkg.files.includes('.agents/skills'), 'the rendered skills stay in the payload');
});
