import '../helpers/process-tmp-root.mjs';
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import crypto from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

import { PAYLOAD_ROOT, REPO_ROOT, buildRustDistribution, releaseOutputDir } from '../../scripts/build-rust-distribution.mjs';
import { canonicalJson, computeArtifactDigest, hashFile } from '../../scripts/lib/release-artifact.mjs';
import { releaseBinaryPath } from '../../scripts/lib/release-binary-path.mjs';
import { manifestTargetForHost } from '../../scripts/lib/release-targets.mjs';
import { macosGap } from '../helpers/macos-gaps.mjs';

import {
  generateCoverageFloorCases,
  runParitySuite,
} from './harness.mjs';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

// The pair a host sets for its own Node child; a staged release must not inherit the outer run's.
const ACTIVE_RELEASE_KEYS = ['FGOS_ACTIVE_RELEASE_PATH', 'FGOS_ACTIVE_MANIFEST_PATH'];

// One release tree staged from this checkout for the whole file; no case writes into it. The build
// reads the checkout through the host it just compiled, never an inherited one: a clean checkout
// outside an activated workspace has none, so an unusable FGOS_HOST_BIN must not matter (R1 & R2).
const staged = { dir: null, result: null };
before(() => {
  staged.dir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-rel-test-'));
  const inheritedHost = process.env.FGOS_HOST_BIN;
  process.env.FGOS_HOST_BIN = path.join(staged.dir, 'no-such-host');
  try {
    staged.result = buildRustDistribution({ outDir: staged.dir, repoRoot: REPO_ROOT });
  } finally {
    if (inheritedHost === undefined) delete process.env.FGOS_HOST_BIN;
    else process.env.FGOS_HOST_BIN = inheritedHost;
  }
});
after(() => {
  if (staged.dir) fs.rmSync(staged.dir, { recursive: true, force: true });
});

test('R1 & R2: Release tree builder stages release tree and produces canonical manifest with reproducible artifactDigest', () => {
  const tempOut = staged.dir;

  {
    // 1. Refuse build if --out is inside checkout
    const insideOut = path.join(REPO_ROOT, 'disposable-release-tree');
    assert.throws(
      () => buildRustDistribution({ outDir: insideOut, repoRoot: REPO_ROOT }),
      /Refusing to stage release tree inside checkout directory/,
      'Must refuse to stage release tree inside the checkout directory'
    );

    // 2. The tree staged into a disposable directory, under an unusable FGOS_HOST_BIN (before()).
    const result = staged.result;
    assert.ok(result.artifactDigest.startsWith('sha256:'));
    assert.ok(result.fileCount > 500);

    // 3. Verify bin/fgos exists and is executable
    const fgosBin = path.join(tempOut, 'bin', 'fgos');
    assert.ok(fs.existsSync(fgosBin), 'bin/fgos must exist');
    const fgosStat = fs.statSync(fgosBin);
    if (process.platform !== 'win32') {
      assert.ok(Boolean(fgosStat.mode & 0o111), 'bin/fgos must be executable');
    }

    // 4. The content payload: the files package.json declares, and no Node code, dependency or addon.
    const payloadDir = path.join(tempOut, ...PAYLOAD_ROOT.split('/'));
    assert.equal(PAYLOAD_ROOT, 'share/fgos');
    assert.deepEqual(fs.readdirSync(tempOut).sort(), ['bin', 'manifest.json', 'share']);
    for (const kept of [
      'package.json',
      'core',
      'packages/convention/contracts/convention.rules.v1.json',
      'packages/holder-lock/contracts/lock-registry.v1.json',
      'packages/host-runtime/contracts/exit-codes.v1.json',
      'packages/run-supervisor/contracts/worker-env-allowlist.v1.json',
      'packages/semantic-search/third-party/pkm/LICENSE',
      'scripts/fgos-shell-integration.sh',
    ]) {
      assert.ok(fs.existsSync(path.join(payloadDir, kept)), `${kept} must be staged in the content payload`);
    }
    for (const gone of ['bin', 'src', 'node' + '_modules']) {
      assert.ok(!fs.existsSync(path.join(payloadDir, gone)), `${gone} must not ship: the release carries no Node code`);
    }
    assert.ok(!fs.existsSync(path.join(tempOut, 'libexec')), 'no Node payload and no native addon ship');

    // 6. Verify manifest.json and its required §5 fields
    const manifestPath = path.join(tempOut, 'manifest.json');
    assert.ok(fs.existsSync(manifestPath), 'manifest.json must exist');
    const manifest = JSON.parse(fs.readFileSync(manifestPath, 'utf8'));

    assert.equal(manifest.schemaVersion, 2);
    assert.equal(manifest.artifactDigest, result.artifactDigest);
    assert.equal(manifest.entries.fgos, 'bin/fgos');
    assert.equal(manifest.entries.fgosRunner, undefined);
    // The release ships the fgctl it was built with, its digest in files[], for `fgctl upgrade` to install.
    const fgctlName = process.platform === 'win32' ? 'fgctl.exe' : 'fgctl';
    assert.equal(manifest.entries.fgctl, `bin/${fgctlName}`);
    const fgctlFile = manifest.files.find((f) => f.path === manifest.entries.fgctl);
    assert.ok(fgctlFile, 'entries.fgctl must have a files[] entry');
    assert.equal(fgctlFile.mode, '755');
    assert.equal(fgctlFile.digest, hashFile(path.join(tempOut, manifest.entries.fgctl)));
    assert.equal(fgctlFile.digest, hashFile(releaseBinaryPath(releaseOutputDir(), 'fgctl')));
    // The release ships the machine daemon, at most 5 MB, its digest in files[].
    const fgosdPath = releaseBinaryPath(releaseOutputDir(), 'fgosd');
    assert.equal(manifest.entries.fgosd, `bin/${path.basename(fgosdPath)}`);
    const fgosdFile = manifest.files.find((f) => f.path === manifest.entries.fgosd);
    assert.ok(fgosdFile, 'entries.fgosd must have a files[] entry');
    assert.equal(fgosdFile.mode, '755');
    assert.equal(fgosdFile.digest, hashFile(path.join(tempOut, manifest.entries.fgosd)));
    assert.equal(fgosdFile.digest, hashFile(fgosdPath));
    assert.ok(fs.statSync(path.join(tempOut, manifest.entries.fgosd)).size <= 5 * 1024 * 1024, 'fgosd is at most 5 MB');
    const busPath = releaseBinaryPath(releaseOutputDir(), 'fgos-message-bus');
    assert.equal(manifest.entries.messageBus, `bin/${path.basename(busPath)}`);
    const busFile = manifest.files.find((f) => f.path === manifest.entries.messageBus);
    assert.ok(busFile, 'entries.messageBus must have a files[] entry');
    assert.equal(busFile.mode, '755');
    assert.equal(busFile.digest, hashFile(busPath));
    // The manifest says which commit was packaged and when that commit was made.
    const head = spawnSync('git', ['-C', REPO_ROOT, 'log', '-1', '--no-show-signature', '--format=%H %ct'], { encoding: 'utf8' });
    assert.equal(head.status, 0, head.stderr);
    const [revision, seconds] = head.stdout.trim().split(' ');
    assert.equal(manifest.sourceRevision, revision);
    assert.equal(manifest.createdAt, new Date(Number(seconds) * 1000).toISOString());
    // Exactly one payload entry, whose digest binds the files[] rows under its root (contract section 10).
    assert.deepEqual(Object.keys(manifest.components), ['payload']);
    assert.equal(manifest.components.payload.root, PAYLOAD_ROOT);
    const payloadRows = manifest.files
      .filter((f) => f.path.startsWith(`${PAYLOAD_ROOT}/`))
      .map(({ path: rel, digest, mode }) => ({ path: rel, digest, mode }));
    assert.equal(
      manifest.components.payload.digest,
      'sha256:' + crypto.createHash('sha256').update(canonicalJson(payloadRows)).digest('hex'),
    );
    assert.equal(manifest.requires, undefined, 'a release that ships no Node requires none');
    assert.deepEqual(manifest.target, manifestTargetForHost());

    // 7. Verify files[] canonicalization
    assert.ok(Array.isArray(manifest.files) && manifest.files.length > 0);
    const paths = manifest.files.map((f) => f.path);
    const sortedPaths = [...paths].sort();
    assert.deepEqual(paths, sortedPaths, 'files[] paths must be lexicographically sorted');

    const conventionRulesPath = `${PAYLOAD_ROOT}/packages/convention/contracts/convention.rules.v1.json`;
    assert.ok(paths.includes(conventionRulesPath), 'manifest files[] must cover the installed convention rule data');

    for (const file of manifest.files) {
      assert.ok(!file.path.startsWith('/'), `Path must not be absolute: ${file.path}`);
      assert.ok(!file.path.includes('\\'), `Path must use / separator: ${file.path}`);
      assert.equal(file.path, file.path.normalize('NFC'), `Path must be NFC-normalized: ${file.path}`);
      assert.equal(file.kind, 'file');
      assert.ok(file.digest.startsWith('sha256:'), `Digest must be sha256: ${file.digest}`);
      assert.ok(file.mode === '755' || file.mode === '644', `Mode must be 755 or 644: ${file.mode}`);
      assert.ok(
        ['immutable-entry', 'immutable-runtime', 'immutable-workshop-source', 'immutable-doc', 'metadata'].includes(file.class),
        `Valid class required: ${file.class}`
      );

      // Verify declared digest matches actual on-disk file bytes
      const diskPath = path.join(tempOut, file.path);
      assert.ok(fs.existsSync(diskPath), `Declared file must exist on disk: ${file.path}`);
      assert.equal(hashFile(diskPath), file.digest, `Digest mismatch for file: ${file.path}`);
    }

    // 8. Independently recompute artifactDigest and assert it matches manifest.artifactDigest
    const { artifactDigest: declaredDigest, ...withoutDigest } = manifest;
    const recomputedDigest = 'sha256:' + crypto.createHash('sha256').update(canonicalJson(withoutDigest)).digest('hex');
    assert.equal(
      recomputedDigest,
      declaredDigest,
      'Independently recomputed artifactDigest must match declared artifactDigest'
    );
  }
});

// A failed build leaves nothing behind: an absent out dir stays absent, an empty one stays empty and is as good as
// virgin for the next attempt, and a non-empty one is refused untouched.
test('a failed build removes what it staged and a non-empty output directory is refused untouched', () => {
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-release-cleanup-'));
  try {
    const repo = path.join(temp, 'repo');
    fs.mkdirSync(path.join(repo, 'core'), { recursive: true });
    fs.writeFileSync(path.join(repo, 'core', 'skill.md'), 'fixture\n');
    const declare = () => fs.writeFileSync(path.join(repo, 'package.json'), JSON.stringify({ type: 'module', files: ['core'] }));
    const output = path.join(temp, 'cargo');
    fs.mkdirSync(path.join(output, 'release'), { recursive: true });
    // The builder asks this host for the source payload (`fgos internal source-payload`), so it is the suite's real host.
    fs.copyFileSync(releaseBinaryPath(releaseOutputDir(), 'fgos'), releaseBinaryPath(path.join(output, 'release'), 'fgos'));
    fs.writeFileSync(releaseBinaryPath(path.join(output, 'release'), 'fgctl'), 'fixture fgctl');
    fs.writeFileSync(releaseBinaryPath(path.join(output, 'release'), 'fgosd'), 'fixture daemon');
    fs.writeFileSync(releaseBinaryPath(path.join(output, 'release'), 'fgos-message-bus'), 'fixture bus');
    fs.writeFileSync(releaseBinaryPath(path.join(output, 'release'), 'fgos-coding'), 'fixture pack');
    const env = { ...process.env, CARGO_TARGET_DIR: output };
    const build = (outDir) => buildRustDistribution({ repoRoot: repo, outDir, env });

    const absent = path.join(temp, 'failed-absent');
    assert.throws(() => build(absent));
    assert.equal(fs.existsSync(absent), false, 'a failed build leaves no staging directory');
    const empty = path.join(temp, 'failed-empty');
    fs.mkdirSync(empty);
    assert.throws(() => build(empty));
    assert.deepEqual(fs.readdirSync(empty), [], 'a failed build empties a pre-created out dir again');
    declare();
    assert.ok(build(empty).fileCount > 0, 'a second stage into the emptied directory succeeds');
    const manifestOf = (dir) => JSON.parse(fs.readFileSync(path.join(dir, 'manifest.json'), 'utf8'));
    const outsideGit = manifestOf(empty);
    assert.ok(!('createdAt' in outsideGit) && !('sourceRevision' in outsideGit), 'outside a git checkout both are omitted');
    // One commit, one manifest: the time is the commit's, not the build's.
    const git = (...args) => spawnSync('git', ['-C', repo, '-c', 'user.name=t', '-c', 'user.email=t@example.invalid', ...args], {
      env: { ...process.env, GIT_AUTHOR_DATE: '2026-01-02T03:04:05+07:00', GIT_COMMITTER_DATE: '2026-01-02T03:04:05+07:00' },
      encoding: 'utf8',
    });
    for (const args of [['init', '-q'], ['add', '-A'], ['commit', '-q', '-m', 'fixture']]) assert.equal(git(...args).status, 0, args[0]);
    const [first, second] = ['commit-a', 'commit-b'].map((name) => {
      build(path.join(temp, name));
      return manifestOf(path.join(temp, name));
    });
    assert.equal(first.createdAt, '2026-01-01T20:04:05.000Z');
    assert.equal(first.sourceRevision, git('rev-parse', 'HEAD').stdout.trim());
    assert.deepEqual(second, first);
    const occupied = path.join(temp, 'failed-occupied');
    fs.mkdirSync(occupied);
    fs.writeFileSync(path.join(occupied, 'keep'), 'mine');
    assert.throws(() => build(occupied), /non-empty/);
    assert.deepEqual(fs.readdirSync(occupied), ['keep']);
  } finally {
    fs.rmSync(temp, { recursive: true, force: true });
  }
});

test('the builder script needs an output directory, from --out or FGOS_RELEASE_STAGE_DIR, and compiles before it packages', () => {
  const script = path.join(REPO_ROOT, 'scripts', 'build-rust-distribution.mjs');
  const env = { ...process.env };
  delete env.FGOS_RELEASE_STAGE_DIR;
  const run = (extra) => spawnSync(process.execPath, [script], { env: { ...env, ...extra }, encoding: 'utf8' });

  const none = run({});
  assert.equal(none.status, 1, `${none.stdout}${none.stderr}`);
  assert.match(none.stderr, /Usage: node scripts\/build-rust-distribution\.mjs --out/);

  // A directory inside the checkout is refused before any build, which shows the variable reached the builder.
  const named = run({ FGOS_RELEASE_STAGE_DIR: path.join(REPO_ROOT, 'disposable-release-tree') });
  assert.equal(named.status, 1, `${named.stdout}${named.stderr}`);
  assert.match(named.stderr, /Refusing to stage release tree inside checkout directory/);

  // Binaries already in the target directory are never packaged without a build: a failing cargo stops the script.
  if (process.platform === 'win32') return;
  const bin = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-failing-cargo-'));
  fs.writeFileSync(path.join(bin, 'cargo'), '#!/bin/sh\nexit 1\n', { mode: 0o755 });
  const out = path.join(bin, 'out');
  const stale = run({ FGOS_RELEASE_STAGE_DIR: out, PATH: bin });
  assert.equal(stale.status, 1, `${stale.stdout}${stale.stderr}`);
  assert.match(stale.stderr, /cargo build --release failed/);
  assert.equal(fs.existsSync(out), false);
  fs.rmSync(bin, { recursive: true, force: true });
});

test('R3: Staged release tree runs P02 harness from outside checkout with cleaned PATH/NODE_PATH', { skip: macosGap('event-store') }, async () => {
  const stagedDir = staged.dir;
  const outsideWorkDir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-outside-workdir-'));

  try {
    const stagedBinary = path.join(stagedDir, 'bin', 'fgos');
    assert.ok(fs.existsSync(stagedBinary));

    // Clean PATH and NODE_PATH to remove all paths inside REPO_ROOT
    const cleanPath = (process.env.PATH || '')
      .split(path.delimiter)
      .filter((p) => p && !p.startsWith(REPO_ROOT))
      .join(path.delimiter);

    const cleanNodePath = (process.env.NODE_PATH || '')
      .split(path.delimiter)
      .filter((p) => p && !p.startsWith(REPO_ROOT))
      .join(path.delimiter);

    const origPath = process.env.PATH;
    const origNodePath = process.env.NODE_PATH;
    const origHarness = process.env.FGOS_HARNESS_ENTRY;
    const origActiveRelease = ACTIVE_RELEASE_KEYS.map((key) => [key, process.env[key]]);

    try {
      process.env.PATH = cleanPath;
      if (cleanNodePath) {
        process.env.NODE_PATH = cleanNodePath;
      } else {
        delete process.env.NODE_PATH;
      }
      process.env.FGOS_HARNESS_ENTRY = `bin:${stagedBinary}`;
      for (const key of ACTIVE_RELEASE_KEYS) delete process.env[key];

      // Generate the coverage-floor cases: the staged binary answers every exit category and input channel
      // the same on both sides, from outside the checkout. Help for every selector is proven in help-routes.
      const cases = generateCoverageFloorCases();

      const reportPath = path.join(os.tmpdir(), `harness-report-staged-${Date.now()}.json`);
      const suiteResult = await runParitySuite(cases, {
        entryA: `bin:${stagedBinary}`,
        entryB: `bin:${stagedBinary}`,
        repoRoot: outsideWorkDir,
        reportPath,
        concurrency: 8,
      });

      assert.equal(
        suiteResult.failedCount,
        0,
        `Staged binary harness run had ${suiteResult.failedCount} failures: ${JSON.stringify(suiteResult.failedResults)}`
      );
      assert.equal(suiteResult.passed, true, 'Harness suite must pass');
      assert.equal(suiteResult.total, cases.length, 'every coverage-floor case ran');
      assert.ok(suiteResult.total >= 10, `Expected the coverage-floor cases, ran ${suiteResult.total}`);

      if (fs.existsSync(reportPath)) {
        fs.unlinkSync(reportPath);
      }
    } finally {
      process.env.PATH = origPath;
      if (origNodePath !== undefined) {
        process.env.NODE_PATH = origNodePath;
      } else {
        delete process.env.NODE_PATH;
      }
      if (origHarness !== undefined) {
        process.env.FGOS_HARNESS_ENTRY = origHarness;
      } else {
        delete process.env.FGOS_HARNESS_ENTRY;
      }
      for (const [key, value] of origActiveRelease) if (value !== undefined) process.env[key] = value;
    }
  } finally {
    fs.rmSync(outsideWorkDir, { recursive: true, force: true });
  }
});

// The pack lane end to end: the staged host finds the pack binary its own manifest names (`entries.packs`) and runs
// `fgos coding authority` against this checkout's model. Why no other test proves it: apps/fgos/tests/pack_route.rs
// runs a stub pack, and the pack's own tests run its binary without the host.
test('the staged release runs the coding pack it ships: coding authority model and check --diff answer from the model', () => {
  const stagedBinary = path.join(staged.dir, 'bin', 'fgos');
  const manifest = JSON.parse(fs.readFileSync(path.join(staged.dir, 'manifest.json'), 'utf8'));
  assert.equal(manifest.entries.packs?.coding, `bin/${path.basename(releaseBinaryPath(staged.dir, 'fgos-coding'))}`);
  const env = { ...process.env };
  for (const key of ACTIVE_RELEASE_KEYS) delete env[key];
  const run = (args) => spawnSync(stagedBinary, args, { cwd: REPO_ROOT, encoding: 'utf8', env, maxBuffer: 64 * 1024 * 1024, timeout: 120000 });

  const model = run(['coding', 'authority', 'model', '--json']);
  assert.equal(model.status, 0, model.stderr);
  assert.ok(JSON.parse(model.stdout).data.components.some((c) => c.id === 'component-authority'), model.stdout.slice(0, 200));

  const check = run(['coding', 'authority', 'check', '--diff', 'HEAD', '--json']);
  assert.equal(check.status, 0, check.stderr);
  const answer = JSON.parse(check.stdout).data;
  assert.equal(answer.authority, 'active');
  assert.equal(answer.mode, 'diff');
});
