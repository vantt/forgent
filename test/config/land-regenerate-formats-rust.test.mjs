// The land's regeneration formats Rust, so a branch whose only fault is unformatted Rust lands instead of being refused by the
// `cargo fmt --all --check` gate. This file proves the committed `land.regenerate` carries the format step and rewrites every
// path that gate watches, and that the step changes whitespace only; how the land runs the command and settles a regenerated file
// is owned by the supervision crate's land tests.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { readProjectConfig } from '../helpers/config-fixture.mjs';

const REPO_ROOT = path.join(import.meta.dirname, '..', '..');
const { regenerate, gates } = readProjectConfig(REPO_ROOT).land;
const FORMAT = 'cargo fmt --all';
const formatGate = gates.find((gate) => gate.run === `${FORMAT} --check`);

test('the land regeneration runs the format step and rewrites every path the format gate watches', () => {
  assert.ok(formatGate, 'the format gate is still the backstop');
  assert.ok(regenerate.run.split(' && ').includes(FORMAT), 'the regeneration command runs cargo fmt --all');
  for (const glob of formatGate.when) {
    assert.ok(regenerate.files.includes(glob), `${glob} is a file the regeneration rewrites, so its formatting is not a footprint violation`);
    assert.ok(regenerate.when.includes(glob) || regenerate.when.some((w) => glob.startsWith(w.replace('**', ''))), `a landed path under ${glob} triggers the regeneration`);
  }
});

test('the format step of the regeneration changes only the whitespace of an unformatted Rust file', () => {
  const crate = fs.mkdtempSync(path.join(os.tmpdir(), 'land-format-'));
  try {
    fs.mkdirSync(path.join(crate, 'src'));
    fs.writeFileSync(path.join(crate, 'Cargo.toml'), '[package]\nname = "fixture"\nversion = "0.0.0"\nedition = "2021"\n');
    const messy = 'pub fn add(a:u32,b:u32)->u32{\na+b\n}\n\n\n\npub fn sub(a: u32,   b: u32) -> u32 { a - b }\n';
    const file = path.join(crate, 'src', 'lib.rs');
    fs.writeFileSync(file, messy);
    execFileSync('sh', ['-c', FORMAT], { cwd: crate, stdio: 'pipe' });
    const formatted = fs.readFileSync(file, 'utf8');
    assert.notEqual(formatted, messy, 'the unformatted file was rewritten');
    assert.equal(formatted.replace(/\s+/g, ''), messy.replace(/\s+/g, ''), 'only whitespace changed');
    execFileSync('sh', ['-c', `${FORMAT} --check`], { cwd: crate, stdio: 'pipe' });
  } finally {
    fs.rmSync(crate, { recursive: true, force: true });
  }
});
