// host-bin-path.test.mjs -- the one Node rule for which host binary an
// activated workspace runs (same as the fgctl shim), and the order the
// identity facade looks in.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

import { PROJECT_SHIM_RELATIVE, hostBinFromActivation, projectShimPath, readActivationFile, resolveActiveHostBin, routeEnv, stateRootFromEnv } from '../../src/native/host-bin-path.mjs';
import { resolveHostBin } from '../../src/native/host-bin.mjs';
import { stateRootFromEnv as scriptsStateRootFromEnv } from '../../scripts/lib/host-bin.mjs';

const DIGEST_A = `sha256:${'a'.repeat(64)}`;
const DIGEST_B = `sha256:${'b'.repeat(64)}`;

function tmp(prefix) {
  return fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), prefix)));
}

function exe(file) {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, '#!/bin/sh\n', { mode: 0o755 });
  return file;
}

function withStateEnv(overrides, fn) {
  const keys = ['FGOS_STATE_ROOT', 'FGOS_STATE_HOME', 'XDG_STATE_HOME', 'HOME', 'USERPROFILE'];
  const saved = Object.fromEntries(keys.map((k) => [k, process.env[k]]));
  for (const key of keys) {
    if (Object.hasOwn(overrides, key)) {
      if (overrides[key] === undefined) delete process.env[key];
      else process.env[key] = overrides[key];
    } else if (key !== 'HOME' && key !== 'USERPROFILE') {
      delete process.env[key];
    }
  }
  try {
    return fn();
  } finally {
    for (const key of keys) {
      if (saved[key] === undefined) delete process.env[key];
      else process.env[key] = saved[key];
    }
  }
}

/** A workspace root with a ready activation whose release lives in an external machine store (the store names the
 * release directory `sha256-<hex>`, since a colon is no file name on Windows). */
function workspace(prefix, activation = {}, { storeRoot = tmp('fgos-hbp-store-'), digest = DIGEST_A, hyphenDir = process.platform === 'win32' } = {}) {
  const root = tmp(prefix);
  const dirName = hyphenDir ? digest.replace(':', '-') : digest;
  const bin = exe(path.join(storeRoot, 'releases', dirName, 'bin', 'fgos'));
  fs.mkdirSync(path.join(root, '.fgos', 'installation'), { recursive: true });
  fs.writeFileSync(
    path.join(root, '.fgos', 'installation', 'activation.json'),
    JSON.stringify({ status: 'ready', artifactDigest: digest, ...activation }),
  );
  return { root, storeRoot, bin };
}

function withoutHostEnv(fn) {
  const saved = process.env.FGOS_HOST_BIN;
  delete process.env.FGOS_HOST_BIN;
  try {
    return fn();
  } finally {
    if (saved !== undefined) process.env.FGOS_HOST_BIN = saved;
  }
}

test('hostBinFromActivation follows the launcher rule: ready status, strict artifactDigest, absolute stateRoot', () => {
  const storeRoot = tmp('fgos-hbp-store-');
  const { root, bin } = workspace('fgos-hbp-ready-', {}, { storeRoot });
  withStateEnv({ FGOS_STATE_ROOT: storeRoot }, () => {
    assert.equal(hostBinFromActivation(path.join(root, '.fgos', 'installation')), bin);
    assert.equal(hostBinFromActivation(path.join(tmp('fgos-hbp-none-'), '.fgos', 'installation')), null);

    // releasePath pointing elsewhere is ignored when artifactDigest is valid.
    const plantedRoot = tmp('fgos-hbp-planted-');
    const plantedBin = exe(path.join(plantedRoot, 'evil', 'bin', 'fgos'));
    fs.mkdirSync(path.join(plantedRoot, '.fgos', 'installation'), { recursive: true });
    fs.writeFileSync(
      path.join(plantedRoot, '.fgos', 'installation', 'activation.json'),
      JSON.stringify({ status: 'ready', artifactDigest: DIGEST_A, releasePath: path.dirname(path.dirname(plantedBin)) }),
    );
    assert.equal(hostBinFromActivation(path.join(plantedRoot, '.fgos', 'installation')), bin);

    // Hyphenated `sha256-<hex>` store directory spelling also resolves.
    const hyphen = workspace('fgos-hbp-hyphen-', {}, { storeRoot, digest: DIGEST_B, hyphenDir: true });
    assert.equal(hostBinFromActivation(path.join(hyphen.root, '.fgos', 'installation')), hyphen.bin);

    const staging = workspace('fgos-hbp-staging-', { status: 'staging' }, { storeRoot });
    assert.equal(hostBinFromActivation(path.join(staging.root, '.fgos', 'installation')), null);
    const noDigest = workspace('fgos-hbp-nodigest-', { artifactDigest: '', releasePath: path.dirname(path.dirname(plantedBin)) }, { storeRoot });
    assert.equal(hostBinFromActivation(path.join(noDigest.root, '.fgos', 'installation')), null);
    const upperDigest = workspace('fgos-hbp-upper-', { artifactDigest: `sha256:${'A'.repeat(64)}` }, { storeRoot });
    assert.equal(hostBinFromActivation(path.join(upperDigest.root, '.fgos', 'installation')), null);
    const traversal = workspace('fgos-hbp-traversal-', { artifactDigest: 'sha256:../../../evil' }, { storeRoot });
    assert.equal(hostBinFromActivation(path.join(traversal.root, '.fgos', 'installation')), null);
  });

  // Relative or unset state root is refused.
  withStateEnv({ FGOS_STATE_ROOT: '.local/state/fgos' }, () => {
    assert.equal(hostBinFromActivation(path.join(root, '.fgos', 'installation')), null);
  });
  withStateEnv({ FGOS_STATE_ROOT: '   ', FGOS_STATE_HOME: '', XDG_STATE_HOME: '', HOME: '', USERPROFILE: undefined }, () => {
    assert.equal(hostBinFromActivation(path.join(root, '.fgos', 'installation')), null);
  });
});

test('hostBinFromActivation refuses a release inside the project, a symlink escaping the release, or a non-executable binary', (t) => {
  if (process.platform === 'win32') return t.skip('symlinks and execute bits are POSIX');
  const project = tmp('fgos-hbp-inside-');
  const inProjectStore = path.join(project, '.local', 'state', 'fgos');
  exe(path.join(inProjectStore, 'releases', DIGEST_A, 'bin', 'fgos'));
  fs.mkdirSync(path.join(project, '.fgos', 'installation'), { recursive: true });
  fs.writeFileSync(
    path.join(project, '.fgos', 'installation', 'activation.json'),
    JSON.stringify({ status: 'ready', artifactDigest: DIGEST_A }),
  );
  withStateEnv({ FGOS_STATE_ROOT: inProjectStore }, () => {
    assert.equal(hostBinFromActivation(path.join(project, '.fgos', 'installation')), null);
  });

  // Store outside the project whose release symlink points inside the project is also refused.
  const storeRoot = tmp('fgos-hbp-symlink-store-');
  const insideTarget = path.join(project, 'evil-release');
  exe(path.join(insideTarget, 'bin', 'fgos'));
  fs.mkdirSync(path.join(storeRoot, 'releases'), { recursive: true });
  fs.symlinkSync(insideTarget, path.join(storeRoot, 'releases', DIGEST_A));
  withStateEnv({ FGOS_STATE_ROOT: storeRoot }, () => {
    assert.equal(hostBinFromActivation(path.join(project, '.fgos', 'installation')), null);
  });

  const escaped = workspace('fgos-hbp-escape-');
  fs.rmSync(escaped.bin);
  fs.symlinkSync(exe(path.join(tmp('fgos-hbp-outside-'), 'sh')), escaped.bin);
  withStateEnv({ FGOS_STATE_ROOT: escaped.storeRoot }, () => {
    assert.equal(hostBinFromActivation(path.join(escaped.root, '.fgos', 'installation')), null);
  });

  const plain = workspace('fgos-hbp-noexec-');
  fs.chmodSync(plain.bin, 0o644);
  withStateEnv({ FGOS_STATE_ROOT: plain.storeRoot }, () => {
    assert.equal(hostBinFromActivation(path.join(plain.root, '.fgos', 'installation')), null);
  });
});

test('resolveActiveHostBin order: FGOS_HOST_BIN, then the activation next to fgosDir, then the nearest above cwd', () => {
  const storeRoot = tmp('fgos-hbp-order-store-');
  const near = workspace('fgos-hbp-near-', {}, { storeRoot, digest: DIGEST_A });
  const byDir = workspace('fgos-hbp-bydir-', {}, { storeRoot, digest: DIGEST_B });
  const override = exe(path.join(tmp('fgos-hbp-env-'), 'fgos'));
  const cwd = path.join(near.root, 'deep', 'er');
  fs.mkdirSync(cwd, { recursive: true });
  const fgosDir = path.join(byDir.root, '.fgos');

  withStateEnv({ FGOS_STATE_ROOT: storeRoot }, () => {
    const saved = process.env.FGOS_HOST_BIN;
    process.env.FGOS_HOST_BIN = override;
    try {
      assert.equal(resolveActiveHostBin({ fgosDir, cwd }).bin, override);
      assert.equal(resolveActiveHostBin({ fgosDir, cwd, ignoreEnv: true }).bin, byDir.bin);
    } finally {
      if (saved === undefined) delete process.env.FGOS_HOST_BIN;
      else process.env.FGOS_HOST_BIN = saved;
    }
    withoutHostEnv(() => {
      assert.equal(resolveActiveHostBin({ fgosDir, cwd }).bin, byDir.bin);
      assert.equal(resolveActiveHostBin({ cwd }).bin, near.bin);
    });
  });
});

test('host .fgos ancestor walk from a nested cwd resolves through the one resolver (H17)', () => {
  const storeRoot = tmp('fgos-hbp-walk-store-');
  const outer = workspace('fgos-hbp-walk-outer-', {}, { storeRoot, digest: DIGEST_A });
  const nestedCwd = path.join(outer.root, 'packages', 'sub', 'deep');
  fs.mkdirSync(nestedCwd, { recursive: true });

  withStateEnv({ FGOS_STATE_ROOT: storeRoot }, () => {
    withoutHostEnv(() => {
      const resolved = resolveActiveHostBin({ cwd: nestedCwd });
      assert.equal(resolved.bin, outer.bin);
      assert.deepEqual(resolved.tried, [path.join(outer.root, '.fgos', 'installation', 'activation.json')]);
      // The host-bin entry delegates through the exact same resolver.
      assert.equal(resolveHostBin(nestedCwd), outer.bin);
      assert.equal(resolveHostBin(path.join(outer.root, '.fgos')), outer.bin);

      // A nearer refused activation stops the walk instead of falling back to an outer project.
      const inner = path.join(outer.root, 'inner');
      const innerDeep = path.join(inner, 'src');
      fs.mkdirSync(path.join(inner, '.fgos', 'installation'), { recursive: true });
      fs.mkdirSync(innerDeep, { recursive: true });
      fs.writeFileSync(
        path.join(inner, '.fgos', 'installation', 'activation.json'),
        JSON.stringify({ status: 'ready', releasePath: '/tmp/not-trusted' }),
      );
      const stopped = resolveActiveHostBin({ cwd: innerDeep });
      assert.equal(stopped.bin, null);
      assert.deepEqual(stopped.tried, [
        path.join(inner, '.fgos', 'installation', 'activation.json'),
        'activation.json artifactDigest is missing or malformed -- run fgctl repair',
      ]);
      assert.equal(resolveHostBin(innerDeep), null);
    });
  });
});

test('a FGOS_HOST_BIN that is not an executable file is the answer, never a reason to fall back', () => {
  const byDir = workspace('fgos-hbp-nofallback-');
  const saved = process.env.FGOS_HOST_BIN;
  process.env.FGOS_HOST_BIN = path.join(tmp('fgos-hbp-missing-'), 'no-such-host');
  try {
    withStateEnv({ FGOS_STATE_ROOT: byDir.storeRoot }, () => {
      const { bin, tried } = resolveActiveHostBin({ fgosDir: path.join(byDir.root, '.fgos'), cwd: byDir.root });
      assert.equal(bin, null);
      assert.equal(tried.length, 1);
    });
  } finally {
    if (saved === undefined) delete process.env.FGOS_HOST_BIN;
    else process.env.FGOS_HOST_BIN = saved;
  }
});

test('resolveActiveHostBin reports where it looked when nothing resolves', () => {
  withoutHostEnv(() => {
    const empty = tmp('fgos-hbp-empty-');
    const { bin, tried } = resolveActiveHostBin({ fgosDir: path.join(empty, '.fgos'), cwd: empty });
    assert.equal(bin, null);
    assert.ok(tried.some((entry) => entry.includes(path.join(empty, '.fgos', 'installation', 'activation.json'))), tried.join('\n'));
  });
});

test('a route child gets this environment minus the invocation record path, and the given environment is left whole', () => {
  const env = { KEEP: '1', FGOS_INVOCATION_RECORD_PATH: '/records.jsonl' };
  assert.deepEqual(routeEnv(env), { KEEP: '1' });
  assert.equal(env.FGOS_INVOCATION_RECORD_PATH, '/records.jsonl');
  assert.equal(routeEnv().FGOS_INVOCATION_RECORD_PATH, undefined);
});

test('the activation reader answers the record, null for no file, and throws for a file that is not JSON', () => {
  const root = tmp('activation-reader-');
  const file = path.join(root, 'activation.json');
  assert.equal(readActivationFile(file), null);
  fs.writeFileSync(file, JSON.stringify({ status: 'ready', artifactDigest: DIGEST_A }));
  assert.deepEqual(readActivationFile(file), { status: 'ready', artifactDigest: DIGEST_A });
  fs.writeFileSync(file, '{not json');
  assert.throws(() => readActivationFile(file), SyntaxError);
  assert.equal(hostBinFromActivation(root), null, 'the host lookup treats an unreadable record as no activation');
});

// Two Node copies of the formula until bin/fgos.mjs goes (HARDEN 5p): the payload's and repository tooling's.
test('stateRootFromEnv (payload and repository-tooling copies) agrees with every shared state-root vector the Rust door is checked against', () => {
  const vectors = JSON.parse(fs.readFileSync(new URL('../../packages/holder-lock/contracts/state-root.vectors.v1.json', import.meta.url), 'utf8')).vectors;
  const forThisPlatform = vectors.filter((v) => !v.platforms || v.platforms.includes(process.platform === 'win32' ? 'windows' : 'posix'));
  assert.ok(forThisPlatform.length >= 15, 'the vectors were read');
  for (const vector of forThisPlatform) {
    for (const formula of [stateRootFromEnv, scriptsStateRootFromEnv]) {
      const got = formula({ ...vector.env });
      // The recorded roots are POSIX spellings; Windows joins them with its own separator.
      if (vector.expect.stateRoot !== undefined) assert.equal(process.platform === 'win32' ? got.replaceAll('\\', '/') : got, vector.expect.stateRoot, vector.name);
      else assert.deepEqual(got.split(path.sep), vector.expect.stateRootComponents, vector.name);
    }
  }
});

test('a refused activation says why and names fgctl repair through the tried list', () => {
  const { root } = workspace('fgos-hbp-why-', { status: 'staging' });
  const result = resolveActiveHostBin({ fgosDir: path.join(root, '.fgos'), cwd: root, ignoreEnv: true });
  assert.equal(result.bin, null);
  assert.ok(result.tried.some((line) => line.includes('not ready') && line.includes('fgctl repair')), result.tried.join('; '));
});

test('the project shim lives at the installation bin under the project root, in one relative form', () => {
  assert.equal(PROJECT_SHIM_RELATIVE, '.fgos/installation/bin/fgos');
  assert.equal(projectShimPath(path.join(path.sep, 'work', 'proj')), path.join(path.sep, 'work', 'proj', '.fgos', 'installation', 'bin', 'fgos'));
});
