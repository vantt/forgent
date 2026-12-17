import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import {
  RELEASE_TARGETS,
  releaseTargetForHost,
  releaseTargetByTriple,
  manifestTargetForHost,
} from '../../scripts/lib/release-targets.mjs';
import { REPO_ROOT, buildRustDistribution } from '../../scripts/build-rust-distribution.mjs';

test('the release target table names exactly the Linux, Windows and macOS (Apple silicon) triples', () => {
  assert.deepEqual(
    RELEASE_TARGETS.map((t) => t.triple),
    ['x86_64-unknown-linux-gnu', 'x86_64-pc-windows-msvc', 'aarch64-apple-darwin'],
  );
  assert.equal(releaseTargetForHost('linux', 'x64').triple, 'x86_64-unknown-linux-gnu');
  assert.equal(releaseTargetForHost('win32', 'x64').triple, 'x86_64-pc-windows-msvc');
  assert.equal(releaseTargetForHost('darwin', 'arm64').triple, 'aarch64-apple-darwin');
  assert.equal(releaseTargetForHost('darwin', 'x64'), null);
  assert.equal(releaseTargetForHost('win32', 'arm64'), null);
  assert.equal(releaseTargetByTriple('x86_64-pc-windows-msvc').exeSuffix, '.exe');
  assert.equal(releaseTargetByTriple('nope'), null);
});

test('a release tree declares the manifest target of the host that built it', () => {
  assert.deepEqual(manifestTargetForHost('linux', 'x64'), { os: 'linux', arch: 'x64', libc: 'glibc' });
  assert.deepEqual(manifestTargetForHost('win32', 'x64'), { os: 'windows', arch: 'x64' });
  assert.deepEqual(manifestTargetForHost('darwin', 'arm64'), { os: 'macos', arch: 'arm64' });
  // A host with no published release still builds a tree, declared as Linux as before.
  assert.deepEqual(manifestTargetForHost('darwin', 'x64'), { os: 'linux', arch: 'x64', libc: 'glibc' });
  // Callers cannot corrupt the table through the returned object.
  manifestTargetForHost('linux', 'x64').os = 'changed';
  assert.equal(manifestTargetForHost('linux', 'x64').os, 'linux');
});

test('only a Windows-built release tree carries the .exe host entry, and no tree carries the retired runner launcher', (t) => {
  const out = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-rel-targets-'));
  try {
    buildRustDistribution({ outDir: path.join(out, 'tree'), repoRoot: REPO_ROOT });
    const bin = path.join(out, 'tree', 'bin');
    const hasExe = fs.existsSync(path.join(bin, 'fgos.exe'));
    assert.equal(hasExe, process.platform === 'win32');
    assert.ok(fs.existsSync(path.join(bin, 'fgos')), 'bin/fgos stays the manifest entry on every host');
    assert.equal(fs.existsSync(path.join(bin, 'fgos-runner')), false);
    assert.equal(fs.existsSync(path.join(bin, 'fgos-runner.cmd')), false);
    const manifest = JSON.parse(fs.readFileSync(path.join(out, 'tree', 'manifest.json'), 'utf8'));
    assert.equal(manifest.entries.fgosRunner, undefined, 'the manifest names no runner entry');
    const files = manifest.files.map((f) => f.path);
    assert.equal(files.includes('bin/fgos.exe'), hasExe);
  } finally {
    fs.rmSync(out, { recursive: true, force: true });
  }
});
