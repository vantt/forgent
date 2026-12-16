import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

import { assetName, checksumLines, releaseAssetNames, writeChecksums } from '../../scripts/package-release-assets.mjs';
import { NATIVE_ADDON_BUILD_ARGS } from '../../scripts/build-rust-distribution.mjs';
import { hashFile, normalizeNativeAddon } from '../../scripts/lib/release-artifact.mjs';
import { RELEASE_TARGETS } from '../../scripts/lib/release-targets.mjs';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const workflows = path.join(repoRoot, '.github', 'workflows');
// Line endings are normalized: a Windows checkout may convert them.
const read = (...parts) => fs.readFileSync(path.join(repoRoot, ...parts), 'utf8').replace(/\r\n/g, '\n');

test('asset names follow <kind>-<tag>-<target>.tar.gz for every published target', () => {
  assert.equal(
    assetName('fgos', 'v0.2.0-rc.2', 'x86_64-pc-windows-msvc'),
    'fgos-v0.2.0-rc.2-x86_64-pc-windows-msvc.tar.gz',
  );
  assert.equal(
    assetName('fgctl', 'v0.2.0-rc.2', 'x86_64-unknown-linux-gnu'),
    'fgctl-v0.2.0-rc.2-x86_64-unknown-linux-gnu.tar.gz',
  );
  for (const { triple } of RELEASE_TARGETS) {
    assert.match(assetName('fgos', 'v1.0.0', triple), /^fgos-v1\.0\.0-[a-z0-9_]+-[a-z]+-[a-z]+(-[a-z]+)?\.tar\.gz$/);
  }
});

test('checksum lines are sha256sum-style, one per file, sorted by name', () => {
  const a = 'a'.repeat(64);
  const b = 'b'.repeat(64);
  assert.equal(
    checksumLines([
      { name: 'fgos-v1-t.tar.gz', sha256: b },
      { name: 'fgctl-v1-t.tar.gz', sha256: a },
    ]),
    `${a}  fgctl-v1-t.tar.gz\n${b}  fgos-v1-t.tar.gz\n`,
  );
});

test('SHA256SUMS covers both installers beside the archives, once each', () => {
  const names = releaseAssetNames({ fgosAsset: 'fgos-v1-t.tar.gz', fgctlAsset: 'fgctl-v1-t.tar.gz' });
  assert.deepEqual(names, ['fgos-v1-t.tar.gz', 'fgctl-v1-t.tar.gz', 'install.sh', 'install.ps1']);
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-sums-'));
  try {
    for (const name of names) fs.writeFileSync(path.join(dir, name), `bytes of ${name}`);
    writeChecksums(dir, names);
    const lines = fs.readFileSync(path.join(dir, 'SHA256SUMS'), 'utf8').trim().split('\n');
    assert.deepEqual(lines.map((l) => l.split('  ')[1]).sort(), [...names].sort());
    // Each listed hash is the hash of the file's bytes, so `sha256sum --check` passes.
    if (process.platform !== 'win32') {
      const check = spawnSync('sha256sum', ['--check', 'SHA256SUMS'], { cwd: dir, encoding: 'utf8' });
      assert.equal(check.status, 0, check.stdout + check.stderr);
    }
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('the release assembly keeps one SHA256SUMS entry per file when every target lists the shared installers', () => {
  const release = read('.github', 'workflows', 'release.yml');
  assert.match(release, /sort -k2 \| uniq > dist\/SHA256SUMS/);
  assert.match(release, /uniq -d/, 'a file name listed twice with different hashes must stop the release');
  assert.ok(release.includes('grep -q "  $installer\\$" dist/SHA256SUMS'), 'both installers must have an entry before publishing');
});

// The release run calls the assets workflow twice (its own assets and the suite's reproducibility proof); both used
// to upload the same artifact names, and publish shipped the suite's assets-check build under the tag.
test('a release publishes only assets named for its tag, and the suite assets carry a prefix of their own', { skip: process.platform === 'win32' }, () => {
  const release = read('.github', 'workflows', 'release.yml');
  assert.match(release, /pattern: release-assets-\*/);
  const ci = read('.github', 'workflows', 'ci.yml');
  assert.match(ci, /addon-reproducibility:\n(?:.*\n)*?\s+uses: \.\/\.github\/workflows\/release-assets\.yml\n(?:\s+#.*\n)*\s+with:\n\s+artifact-prefix: suite\n/);
  const assets = read('.github', 'workflows', 'release-assets.yml');
  assert.match(assets, /name: \$\{\{ inputs\.artifact-prefix \}\}-assets-\$\{\{ matrix\.target \}\}/);
  assert.match(assets, /artifact-prefix:\n(?:.*\n)*?\s+default: release\n/);
  // Run publish's own name check on a dist holding one asset of the tag and one of an assets-check build.
  const start = release.indexOf('          # Every asset carries the tag');
  const end = release.indexOf('          done\n', start) + '          done\n'.length;
  assert.ok(start > 0 && end > start, 'publish has the tag-name check');
  const check = release.slice(start, end).replace(/^ {10}/gm, '');
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-publish-names-'));
  try {
    fs.mkdirSync(path.join(dir, 'dist'));
    const run = (names) => {
      for (const name of fs.readdirSync(path.join(dir, 'dist'))) fs.rmSync(path.join(dir, 'dist', name));
      for (const name of names) fs.writeFileSync(path.join(dir, 'dist', name), '');
      return spawnSync('bash', ['-euc', check], { cwd: dir, env: { ...process.env, GITHUB_REF_NAME: 'v0.2.0-rc.8' }, encoding: 'utf8' });
    };
    const own = ['fgos-v0.2.0-rc.8-x86_64-unknown-linux-gnu.tar.gz', 'fgctl-v0.2.0-rc.8-x86_64-pc-windows-msvc.tar.gz'];
    assert.equal(run(own).status, 0);
    const mixed = run([...own, 'fgos-v0.2.0-assets-check-x86_64-pc-windows-msvc.tar.gz']);
    assert.notEqual(mixed.status, 0);
    assert.match(mixed.stderr, /fgos-v0\.2\.0-assets-check-x86_64-pc-windows-msvc\.tar\.gz is not named for v0\.2\.0-rc\.8/);
    assert.notEqual(run(['fgctl-v0.2.0-rc.80-x86_64-unknown-linux-gnu.tar.gz']).status, 0, 'a longer tag is another tag');
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('release workflows: publishing lives only in release.yml under the tag trigger', () => {
  const release = read('.github', 'workflows', 'release.yml');
  assert.match(release, /tags:\s*\n\s*- "v\*"/);
  assert.match(release, /gh release create/);
  assert.match(release, /uses: \.\/\.github\/workflows\/release-assets\.yml/);

  for (const file of fs.readdirSync(workflows)) {
    if (file === 'release.yml') continue;
    const text = fs.readFileSync(path.join(workflows, file), 'utf8').replace(/\r\n/g, '\n');
    assert.doesNotMatch(text, /gh release (create|upload|edit)/, `${file} must not publish`);
    assert.doesNotMatch(text, /contents:\s*write/, `${file} must not hold write permission`);
    assert.doesNotMatch(text, /tags:/, `${file} must not run on tags`);
  }
});

test('a release publishes only after the whole suite: publish needs the suite, which calls ci.yml with the release gate', () => {
  const release = read('.github', 'workflows', 'release.yml');
  assert.match(release, /suite:\n(?:.*\n)*?\s+uses: \.\/\.github\/workflows\/ci\.yml\n\s+with:\n\s+release-gate: true/);
  assert.match(release, /publish:\n\s+name: publish\n\s+needs: \[assets, suite\]/);
  const ci = read('.github', 'workflows', 'ci.yml');
  assert.match(ci, /workflow_call:\n\s+inputs:\n\s+release-gate:/);
  // The suite itself always runs on a release; the only thing it skips is one cache step, checked below.
  // A shard job may skip only its Rust cache on a release, which stays on a clean runner; the pinned
  // toolchain install and every other step, the suite above all, run on a release too.
  const shardJob = ci.slice(ci.indexOf('\n  test-shard:'), ci.indexOf('\n  test:'));
  const gatedSteps = shardJob.split(/\n(?=      - )/).filter((step) => step.includes('release-gate'));
  assert.equal(gatedSteps.length, 1, 'the shard job gates exactly its rust-cache step');
  for (const step of gatedSteps) {
    assert.match(step, /^      - if: \$\{\{ !inputs\.release-gate \}\}\n/, 'a gated step carries only the plain release-gate skip');
    assert.match(step, /uses: Swatinem\/rust-cache@/, 'only the rust-cache step may be gated');
  }
  assert.match(shardJob, /\n      - name: Rust toolchain\n        run: \|\n          rustup toolchain install\n/, 'the toolchain install runs on a release too');
});

test('the release suite runs every shard and one aggregate check fails when any shard fails or never reports', () => {
  const ci = read('.github', 'workflows', 'ci.yml');
  const shardJob = ci.slice(ci.indexOf('\n  test-shard:'), ci.indexOf('\n  test:'));
  const aggregate = ci.slice(ci.indexOf('\n  test:'), ci.indexOf('\n  herdr-plugin:'));
  const jobHeader = (job) => job.split(/\n    steps:/)[0];

  // The matrix is the contiguous shard list 1..N and every place that names N agrees with it.
  const matrix = /matrix:\n\s+shard: \[([\d, ]+)\]/.exec(shardJob);
  assert.ok(matrix, 'the shard job has a shard matrix');
  const shards = matrix[1].split(',').map((n) => Number(n.trim()));
  const total = shards.length;
  assert.deepEqual(shards, Array.from({ length: total }, (_, i) => i + 1), 'shards are 1..N with no gap');
  assert.ok(total >= 2, 'the suite is split');
  const named = [...shardJob.matchAll(/matrix\.shard \}\}\/(\d+)|shard-\$\{\{ matrix\.shard \}\}-of-(\d+)\.xml/g)].map((m) => Number(m[1] ?? m[2]));
  assert.ok(named.length >= 4, 'the name, run line, junit name and marker all carry N');
  assert.ok(named.every((n) => n === total), `every N in the shard job equals the matrix size ${total}`);
  assert.match(shardJob, /name: test shard \(\$\{\{ matrix\.shard \}\}\/\d+\)/);
  assert.match(shardJob, /--shard=\$\{\{ matrix\.shard \}\}\/\d+/);
  // The report the run writes, the one the marker reads and the name the merge expects are one file name.
  const junit = `test-results/shard-\${{ matrix.shard }}-of-${total}.xml`;
  assert.ok(shardJob.includes(`--test-reporter=junit --test-reporter-destination=${junit}`), 'the run writes the shard junit under the merge name');
  assert.ok(shardJob.includes(`--type full --xml ${junit} `), 'the marker reads that same junit');
  assert.ok(shardJob.includes(`--manifest \${{ matrix.shard }}/${total} --out test-results/shard-\${{ matrix.shard }}-of-${total}.files.json`), 'the shard records its files under the merge name before the tests run');
  assert.ok(shardJob.indexOf('--manifest') < shardJob.indexOf('npm test --'), 'the manifest is written before the suite can crash');
  assert.match(shardJob, /fail-fast: false/);
  assert.match(shardJob, /name: test-shard-\$\{\{ matrix\.shard \}\}\n\s+path: test-results\//);

  // The aggregate keeps the identity compare and the base-run download rely on.
  const header = jobHeader(aggregate);
  assert.match(header, /^\n  test:\n    name: test \(ubuntu-latest\)\n    needs: test-shard\n/);
  assert.match(header, /\n    if: \$\{\{ !cancelled\(\) \}\}\n/, 'it runs after a failed shard and is skipped only when the run is cancelled');
  assert.doesNotMatch(header, /always\(\)/);
  assert.match(aggregate, /node scripts\/merge-test-shards\.mjs --dir shards --out test-results/);
  assert.match(aggregate, /pattern: test-shard-\*/);
  assert.match(aggregate, /name: full-results-ubuntu-latest\n\s+path: test-results\//);
  const lastStep = aggregate.split(/\n(?=      - )/).pop();
  assert.match(lastStep, /if: always\(\)/);
  assert.match(lastStep, /needs\.test-shard\.result \}\}" = "success"/, 'it fails unless every shard job succeeded');
  assert.match(lastStep, /steps\.merge\.outcome \}\}" = "success"/, 'and unless the exact-set merge passed');

  // Neither job is skipped on a release: only the toolchain and cache steps are gated, never a job.
  assert.doesNotMatch(jobHeader(shardJob), /release-gate/);
  assert.doesNotMatch(header, /release-gate/);
});

test('release assets workflow builds Linux on ubuntu-22.04 and Windows on windows-latest, never newer Linux', () => {
  const assets = read('.github', 'workflows', 'release-assets.yml');
  assert.match(assets, /os: ubuntu-22\.04\n\s+target: x86_64-unknown-linux-gnu/);
  assert.match(assets, /os: windows-latest\n\s+target: x86_64-pc-windows-msvc/);
  assert.doesNotMatch(assets, /ubuntu-latest/);
  assert.match(assets, /scripts\/check-glibc-ceiling\.sh target\/release\/fgos target\/release\/fgctl/);
  assert.match(assets, /ci-external-consumer\.ps1/);
  // Every matrix (the release build and the independent addon rebuild) covers exactly the release targets.
  const matrices = assets.split(/\n\s+include:\n/).slice(1).map((block) => block.split(/\n\s+runs-on:/)[0]);
  assert.ok(matrices.length >= 1, 'the workflow has a target matrix');
  for (const matrix of matrices) {
    const targetsInMatrix = [...matrix.matchAll(/target: ([a-z0-9_-]+)/g)].map((m) => m[1]).sort();
    assert.deepEqual(targetsInMatrix, RELEASE_TARGETS.map((t) => t.triple).sort());
  }
});

test('the check workflow runs the shared assets workflow on main pushes and pull requests and publishes nothing', () => {
  const check = read('.github', 'workflows', 'release-assets-check.yml');
  assert.match(check, /push:\s+branches: \[main\]/);
  assert.match(check, /pull_request:\s+branches: \[main\]/);
  assert.doesNotMatch(check, /gh release create/);
  assert.match(check, /uses: \.\/\.github\/workflows\/release-assets\.yml/);
});

test('glibc ceiling check passes at the ceiling and fails above it, per binary', { skip: process.platform === 'win32' }, () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-glibc-ceiling-'));
  try {
    const binDir = path.join(dir, 'bin');
    fs.mkdirSync(binDir);
    // A stand-in objdump: prints the dynamic symbols recorded next to the "binary".
    fs.writeFileSync(
      path.join(binDir, 'objdump'),
      '#!/bin/sh\n[ "$1" = "-T" ] || exit 2\ncat "$2.symbols"\n',
      { mode: 0o755 },
    );
    const fixture = (name, symbols) => {
      const bin = path.join(dir, name);
      fs.writeFileSync(bin, 'binary');
      fs.writeFileSync(`${bin}.symbols`, symbols);
      return bin;
    };
    const ok = fixture('ok', '0 DF *UND* 0 (GLIBC_2.17) memcpy\n0 DF *UND* 0 (GLIBC_2.35) pthread_x\n0 DF *UND* 0 (GLIBC_2.2.5) read\n');
    const tooNew = fixture('too-new', '0 DF *UND* 0 (GLIBC_2.34) a\n0 DF *UND* 0 (GLIBC_2.39) b\n');
    const none = fixture('none', 'no versioned symbols here\n');
    const env = { ...process.env, PATH: `${binDir}${path.delimiter}${process.env.PATH}` };
    const script = path.join(repoRoot, 'scripts', 'check-glibc-ceiling.sh');
    const run = (args, extra = {}) => spawnSync('sh', [script, ...args], { encoding: 'utf8', env: { ...env, ...extra } });

    const pass = run([ok, none]);
    assert.equal(pass.status, 0, pass.stderr);
    assert.match(pass.stdout, /needs at most GLIBC_2\.35/);

    const fail = run([ok, tooNew]);
    assert.equal(fail.status, 1);
    assert.match(fail.stderr, /too-new needs GLIBC_2\.39, above the ceiling GLIBC_2\.35/);

    // 2.9 < 2.35 under a version sort, not a string sort.
    const versionSort = fixture('version-sort', '0 DF *UND* 0 (GLIBC_2.9) a\n');
    assert.equal(run([versionSort]).status, 0);
    // The ceiling is a parameter.
    assert.equal(run([tooNew], { GLIBC_CEILING: '2.39' }).status, 0);
    assert.equal(run([]).status, 1);
    assert.equal(run([path.join(dir, 'missing')]).status, 1);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

// The publish gate's own step text runs here against recorded job lists (names and conclusions as the
// run-jobs API reports them for a release run), so the refusal rules are proven, not restated.
const LINUX_JOBS = [
  'check version',
  'assets / audit locked dependencies',
  'assets / independent addon (x86_64-unknown-linux-gnu)',
  'assets / assets (x86_64-unknown-linux-gnu)',
  'assets / compare addon digests (x86_64-unknown-linux-gnu)',
  'suite / test shard (1/5)',
  'suite / test (ubuntu-latest)',
  'suite / addon reproducibility / assets (x86_64-unknown-linux-gnu)',
  'suite / addon reproducibility / compare addon digests (x86_64-unknown-linux-gnu)',
];
const WINDOWS_JOBS = [
  'assets / independent addon (x86_64-pc-windows-msvc)',
  'assets / assets (x86_64-pc-windows-msvc)',
  'assets / compare addon digests (x86_64-pc-windows-msvc)',
  'suite / addon reproducibility / assets (x86_64-pc-windows-msvc)',
  'suite / cross-os (windows-latest)',
];
const MACOS_JOBS = ['suite / cross-os (macos-latest)'];

function runGate(conclusions, tag = 'v0.2.0-rc.32') {
  const release = read('.github', 'workflows', 'release.yml');
  const start = release.indexOf('      - name: Refuse unless every deciding job is green');
  const runAt = release.indexOf('        run: |\n', start);
  const end = release.indexOf('\n      - name: ', runAt);
  assert.ok(start > 0 && runAt > start && end > runAt, 'publish has the deciding-jobs gate step');
  const script = release.slice(runAt + '        run: |\n'.length, end).replace(/^ {10}/gm, '');
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-publish-gate-'));
  try {
    const jobs = [...LINUX_JOBS, ...WINDOWS_JOBS, ...MACOS_JOBS, 'publish'];
    const rows = jobs.map((name) => `${name}\t${conclusions[name] ?? (name === 'publish' ? 'in_progress' : 'success')}`);
    fs.writeFileSync(path.join(dir, 'jobs.tsv'), `${rows.join('\n')}\n`);
    const result = spawnSync('bash', ['-c', script], {
      encoding: 'utf8',
      env: {
        ...process.env,
        JOBS_FILE: path.join(dir, 'jobs.tsv'),
        NOTES_FILE: path.join(dir, 'notes.md'),
        GITHUB_OUTPUT: path.join(dir, 'output'),
        GITHUB_REF_NAME: tag,
      },
    });
    const read1 = (file) => (fs.existsSync(path.join(dir, file)) ? fs.readFileSync(path.join(dir, file), 'utf8') : '');
    return { status: result.status, stderr: result.stderr, output: read1('output'), notes: read1('notes.md') };
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

const redJobs = (names, conclusion = 'failure') => Object.fromEntries(names.map((name) => [name, conclusion]));

test('publish gate: all green publishes every platform and names none as missing', { skip: process.platform === 'win32' }, () => {
  const result = runGate({});
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.output, /windows=ship/);
  assert.equal(result.notes.trim(), '');
});

test('publish gate: a red Windows or macOS leg still publishes a release candidate from Linux, naming each missing platform', { skip: process.platform === 'win32' }, () => {
  const result = runGate({ ...redJobs(WINDOWS_JOBS.slice(1, 2)), ...redJobs(MACOS_JOBS), ...redJobs(WINDOWS_JOBS.slice(2, 3), 'skipped') });
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.output, /windows=drop/);
  assert.match(result.notes, /Windows \(x86_64-pc-windows-msvc\) is not published/);
  assert.match(result.notes, /macOS is not published/);
  // Windows is dropped, not demoted, when only the macOS leg fails: its assets stay.
  const macOnly = runGate(redJobs(MACOS_JOBS));
  assert.equal(macOnly.status, 0, macOnly.stderr);
  assert.match(macOnly.output, /windows=ship/);
  assert.doesNotMatch(macOnly.notes, /Windows/);
});

test('publish gate: a red or skipped Linux deciding job refuses the release', { skip: process.platform === 'win32' }, () => {
  for (const conclusion of ['failure', 'skipped', 'unknown']) {
    const result = runGate(redJobs(['suite / test shard (1/5)'], conclusion));
    assert.notEqual(result.status, 0, `a ${conclusion} Linux job must refuse`);
    assert.match(result.stderr, /suite \/ test shard \(1\/5\): /);
  }
  const linuxAssets = runGate(redJobs(['assets / assets (x86_64-unknown-linux-gnu)']));
  assert.notEqual(linuxAssets.status, 0, 'Linux assets are mandatory');
});

test('publish gate: a skipped Linux addon comparison refuses the release even when Windows is green', { skip: process.platform === 'win32' }, () => {
  const result = runGate(redJobs(['assets / compare addon digests (x86_64-unknown-linux-gnu)'], 'skipped'));
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /compare addon digests \(x86_64-unknown-linux-gnu\): skipped/);
});

test('publish gate: a tag without a pre-release suffix still needs every target green', { skip: process.platform === 'win32' }, () => {
  const windowsRed = runGate(redJobs(WINDOWS_JOBS.slice(1, 2)), 'v0.2.0');
  assert.notEqual(windowsRed.status, 0);
  assert.match(windowsRed.stderr, /every job green/);
  const macRed = runGate(redJobs(MACOS_JOBS), 'v0.2.0');
  assert.notEqual(macRed.status, 0);
  assert.equal(runGate({}, 'v0.2.0').status, 0);
});

test('publish waits for the suite and assets but decides from the run jobs, dropping Windows assets before assembly', () => {
  const release = read('.github', 'workflows', 'release.yml');
  assert.match(release, /publish:\n\s+name: publish\n\s+needs: \[assets, suite\]\n\s+if: \$\{\{ !cancelled\(\) \}\}/);
  assert.match(release, /permissions:\n\s+contents: write\n\s+actions: read\n/);
  assert.ok(release.indexOf('Read this run\'s jobs') < release.indexOf('Download per-target assets'), 'the gate runs first');
  assert.match(release, /rm -rf parts\/release-assets-x86_64-pc-windows-msvc/);
  assert.match(release, /--notes-file "\$NOTES_FILE" \\\n\s+--generate-notes/);
  const assets = read('.github', 'workflows', 'release-assets.yml');
  const compare = assets.slice(assets.indexOf('\n  compare-addon:'));
  assert.match(compare, /if: \$\{\{ !cancelled\(\) \}\}/, 'the Linux comparison runs when Windows fails');
  assert.match(compare, /target: \[x86_64-unknown-linux-gnu, x86_64-pc-windows-msvc\]/);
});

test('the shipped addon is built with the same workspace selection as the independent rebuild, so their bytes match', () => {
  // A package-scoped build resolves a smaller feature graph and yields a different library than `--workspace`.
  assert.ok(NATIVE_ADDON_BUILD_ARGS.includes('--workspace'));
  assert.ok(!NATIVE_ADDON_BUILD_ARGS.some((arg) => arg === '-p' || arg === '--package'));
  const assets = read('.github', 'workflows', 'release-assets.yml');
  assert.match(assets, /- run: cargo build --locked --release --workspace\n\s+- name: Record independent digest/);
});

test('the Linux addon digest does not depend on the runner image: build-host provenance is stripped and a mismatch keeps both files', () => {
  const assets = read('.github', 'workflows', 'release-assets.yml');
  // The independent rebuild digests the same normalized bytes the staged addon carries.
  assert.match(assets, /normalizeNativeAddon\(file\); fs\.writeFileSync\('addon-digest\.txt'/);
  assert.doesNotMatch(assets, /Upload (windows-msvc )?(staged|independent) addon file\n\s+if:/, 'both files are kept for every target');
  assert.match(assets, /path: addon-mismatch-\$\{\{ matrix\.target \}\}\//);
});

test('normalizing an ELF library drops the compiler strings that differ between runner images', { skip: process.platform !== 'linux' }, () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'addon-normalize-'));
  try {
    const libraryWith = (name, gccVersion) => {
      const file = path.join(dir, name);
      fs.copyFileSync('/bin/sh', file);
      spawnSync('objcopy', ['--remove-section=.comment', file]);
      const note = path.join(dir, `${name}.note`);
      fs.writeFileSync(note, `GCC: (Ubuntu ${gccVersion}) 11.4.0\0`);
      assert.equal(spawnSync('objcopy', ['--add-section', `.comment=${note}`, file]).status, 0);
      return file;
    };
    const a = libraryWith('a.so', '11.4.0-1ubuntu1~22.04.2');
    const b = libraryWith('b.so', '11.4.0-1ubuntu1~22.04.3');
    assert.notEqual(hashFile(a), hashFile(b));
    normalizeNativeAddon(a);
    normalizeNativeAddon(b);
    assert.equal(hashFile(a), hashFile(b));
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});
