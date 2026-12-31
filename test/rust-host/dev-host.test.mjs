import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { listPayloadSourceFiles } from '../../scripts/build-rust-distribution.mjs';
import { hashFile, computeArtifactDigest, contentPayloadDigest, nativeAddonLibraryName } from '../../scripts/lib/release-artifact.mjs';
import { DEV_ADDON_FILE, readDevAddon } from '../../scripts/lib/dev-host-manifest.mjs';
import { ensureGitAddon } from '../helpers/git-addon.mjs';
import { pruneRunDirs } from '../../scripts/run-rust-dev-host.mjs';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
// Prune finished run directories with no age floor and wait briefly until at most `expectedRunDirs` remain:
// the launcher removes its own run directory, and the loop prunes one that was left.
async function settledEntries(runtime, expectedRunDirs, timeoutMs = 20000) {
  const runDirs = () => fs.readdirSync(runtime).filter((name) => name.startsWith('run-'));
  const deadline = Date.now() + timeoutMs;
  for (;;) {
    pruneRunDirs(runtime, { staleMs: 0 });
    if (runDirs().length <= expectedRunDirs || Date.now() > deadline) return fs.readdirSync(runtime);
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
}

const binaryName = process.platform === 'win32' ? 'fgos.exe' : 'fgos';
const cleanEnv = () => {
  const env = { ...process.env };
  delete env.CLAUDE_CODE_SESSION_ID;
  delete env.CARGO_TARGET_DIR;
  delete env.INIT_CWD;
  delete env.FGOS_STATE_ROOT;
  delete env.FGOS_ACTIVE_RELEASE_PATH;
  delete env.FGOS_ACTIVE_MANIFEST_PATH;
  return env;
};

// Any call other than the two hook commands prints the stub host's physical working directory as JSON.
const WORKSPACE_READ = ['cwd'];
const workspaceValue = (stdout) => JSON.parse(stdout).cwd;
// A hook kind the host does not run: the stub refuses it with exit 1 and the expected stderr line.
const REFUSED_HOOK = ['hook', 'legacy-probe'];
// A call that holds the host alive until its stdin closes.
const STDIN_HELD_CALL = ['hook', 'dispatch-decide'];

// The addon the substituted Cargo hands the launcher: the checkout's real one without its debug symbols, made once.
// Every launcher run stages, copies and hashes it, and unstripped it is over 100 MB each time.
let smallAddon = null;
function devAddon() {
  if (smallAddon) return smallAddon;
  const source = ensureGitAddon().addon;
  const copy = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-dev-host-addon-')), 'fgos.node');
  const stripped = spawnSync('strip', ['-S', '-x', '-o', copy, source], { encoding: 'utf8' });
  assert.equal(stripped.status, 0, `${stripped.error ?? ''}\n${stripped.stderr}`);
  return (smallAddon = copy);
}

function fixture() {
  const addon = devAddon();
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-dev-host-'));
  const checkout = path.join(root, 'checkout');
  const workspace = path.join(root, 'workspace');
  const subdir = path.join(workspace, 'nested');
  fs.mkdirSync(subdir, { recursive: true });
  fs.mkdirSync(path.join(root, 'home'));
  for (const relative of listPayloadSourceFiles(repoRoot)) {
    const destination = path.join(checkout, relative);
    fs.mkdirSync(path.dirname(destination), { recursive: true });
    fs.copyFileSync(path.join(repoRoot, relative), destination);
  }
  fs.copyFileSync(path.join(repoRoot, 'Cargo.lock'), path.join(checkout, 'Cargo.lock'));
  // The payload carries no Node code: the dev door (scripts/run-rust-dev-host.mjs) and what it imports come from the
  // checkout's own trees.
  for (const tree of ['scripts', 'src']) {
    if (fs.existsSync(path.join(repoRoot, tree))) fs.cpSync(path.join(repoRoot, tree), path.join(checkout, tree), { recursive: true });
  }
  const stubHost = path.join(root, binaryName);
  fs.writeFileSync(stubHost, `#!/bin/sh
if [ "$1" = "hook" ] && [ "$2" = "legacy-probe" ]; then
  printf 'Unknown hook kind "legacy-probe"\\n' >&2
  exit 1
fi
if [ "$1" = "hook" ] && [ "$2" = "dispatch-decide" ]; then
  # Hold the run directory by working directory: the launcher checks executable, cwd, and FGOS_HOST_BIN,
  # and macOS may hide the environment of a system binary such as sh.
  cd "\${0%/*}" && cat >/dev/null
  exit 0
fi
printf '{"cwd":"%s"}\\n' "$(pwd -P)"
`, { mode: 0o755 });
  const builderDir = path.join(root, 'builder');
  fs.mkdirSync(builderDir);
  // Cargo is substituted: it links the stub host and the real addon into Cargo's target directory,
  // and the launcher reads through those links when staging each run's isolated artifacts.
  const builder = `#!${process.execPath}
import fs from 'node:fs';
import path from 'node:path';
if (process.env.DEV_TEST_BUILD_FAIL) process.exit(Number(process.env.DEV_TEST_BUILD_FAIL));
const target = path.resolve(process.cwd(), process.env.CARGO_TARGET_DIR ?? 'target');
const debugDir = path.join(target, 'debug');
fs.mkdirSync(debugDir, { recursive: true });
const link = (source, destination) => { fs.rmSync(destination, { force: true }); fs.symlinkSync(source, destination); };
link(process.env.DEV_TEST_NATIVE_BINARY, path.join(debugDir, ${JSON.stringify(binaryName)}));
link(process.env.DEV_TEST_NATIVE_ADDON, path.join(debugDir, ${JSON.stringify(nativeAddonLibraryName())}));
`;
  fs.writeFileSync(path.join(builderDir, 'cargo'), builder, { mode: 0o755 });
  fs.writeFileSync(path.join(builderDir, 'package.json'), '{"type":"module"}\n');
  const env = {
    ...cleanEnv(),
    PATH: `${builderDir}${path.delimiter}${process.env.PATH}`,
    DEV_TEST_NATIVE_BINARY: stubHost,
    DEV_TEST_NATIVE_ADDON: addon,
    HOME: path.join(root, 'home'),
  };
  const run = (args, extraEnv = {}, cwd = checkout) => spawnSync(process.execPath, [path.join(checkout, 'scripts/run-rust-dev-host.mjs'), ...args], {
    cwd, env: { ...env, ...extraEnv }, stdio: ['ignore', 'pipe', 'pipe'], encoding: 'utf8', timeout: 30000,
  });
  return { root, checkout, workspace, subdir, stubHost, env, run, cleanup: () => fs.rmSync(root, { recursive: true, force: true }) };
}

for (const layout of ['default', 'shared-default', 'relative', 'absolute']) {
  const title = layout === 'default'
    ? `dev door runs the host from INIT_CWD and hands back its exit and stderr with ${layout} Cargo output`
    : `dev door runs the host from INIT_CWD and cleans its artifacts with ${layout} Cargo output`;
  test(title, { skip: process.platform === 'win32' }, async () => {
    const f = fixture();
    try {
      const extraEnv = { INIT_CWD: f.subdir };
      if (layout === 'shared-default') {
        const sharedTarget = path.join(f.root, 'shared-target');
        fs.mkdirSync(sharedTarget);
        fs.symlinkSync(sharedTarget, path.join(f.checkout, 'target'), 'dir');
      }
      if (layout === 'relative' || layout === 'absolute') {
        extraEnv.CARGO_TARGET_DIR = layout === 'relative' ? 'custom-target' : path.join(f.root, 'external-target');
        const stale = path.join(f.checkout, 'target/debug', binaryName);
        fs.mkdirSync(path.dirname(stale), { recursive: true });
        fs.writeFileSync(stale, 'stale default is not executable');
      }
      const result = f.run(WORKSPACE_READ, extraEnv);
      assert.equal(result.status, 0, `${result.error ?? ''}\n${result.stderr}`);
      assert.equal(workspaceValue(result.stdout), fs.realpathSync(f.subdir));
      const runtime = path.join(f.checkout, '.fgos/runtime/dev-host');
      assert.deepEqual(await settledEntries(runtime, 0), [], 'completed invocation cleans its artifacts');
      if (layout === 'default' || layout === 'relative') {
        // No INIT_CWD falls back to the invoking process's actual cwd.
        const fallbackEnv = extraEnv.CARGO_TARGET_DIR === undefined ? {} : { CARGO_TARGET_DIR: extraEnv.CARGO_TARGET_DIR };
        const fallback = f.run(WORKSPACE_READ, fallbackEnv, f.subdir);
        assert.equal(fallback.status, 0, fallback.stderr);
        assert.equal(workspaceValue(fallback.stdout), fs.realpathSync(f.subdir));
      }
      if (layout === 'default') {
        // The door hands back the host's own refusal: its exit code and its stderr line.
        const refused = f.run(REFUSED_HOOK, extraEnv);
        assert.equal(refused.status, 1, refused.stderr);
        assert.match(refused.stderr, /Unknown hook kind "legacy-probe"/);
      }
    } finally { f.cleanup(); }
  });
}

for (const relative of ['.fgos', '.fgos/runtime', '.fgos/runtime/dev-host']) {
  test(`dev door refuses symlink segment ${relative} without modifying its target`, { skip: process.platform === 'win32' }, () => {
    const f = fixture();
    try {
      const destination = path.join(f.checkout, relative);
      fs.mkdirSync(path.dirname(destination), { recursive: true });
      const outside = path.join(f.root, 'outside');
      const isFile = relative.endsWith(binaryName) || relative.endsWith('.json') || relative.endsWith('.mjs');
      if (isFile) fs.writeFileSync(outside, 'untouched');
      else fs.mkdirSync(outside);
      fs.rmSync(destination, { recursive: true, force: true });
      fs.symlinkSync(outside, destination, isFile ? 'file' : 'dir');
      const result = f.run(WORKSPACE_READ, { INIT_CWD: f.subdir });
      assert.equal(result.status, 1);
      assert.match(result.stderr, /Symlink refused in development artifact path/);
      if (isFile) assert.equal(fs.readFileSync(outside, 'utf8'), 'untouched');
      else assert.deepEqual(fs.readdirSync(outside), []);
    } finally { f.cleanup(); }
  });
}

test('dev door propagates Cargo failure without materializing or executing a host', { skip: process.platform === 'win32' }, () => {
  const f = fixture();
  try {
    const result = f.run(WORKSPACE_READ, { DEV_TEST_BUILD_FAIL: '23', INIT_CWD: f.subdir });
    assert.equal(result.status, 23);
    assert.equal(fs.existsSync(path.join(f.checkout, '.fgos/runtime/dev-host')), false);
  } finally { f.cleanup(); }
});

test('concurrent dev consumers with distinct Cargo targets keep independent verified artifacts', { skip: process.platform === 'win32' }, async () => {
  const f = fixture();
  const runs = [];
  try {
    // Each host stays alive, its run directory in use, until the case closes its stdin.
    const runtime = path.join(f.checkout, '.fgos/runtime/dev-host');
    fs.mkdirSync(runtime, { recursive: true });
    const userFile = path.join(runtime, 'user-owned');
    fs.writeFileSync(userFile, 'preserve');
    for (const name of ['first', 'second']) {
      const child = spawn(process.execPath, [path.join(f.checkout, 'scripts/run-rust-dev-host.mjs'), ...STDIN_HELD_CALL], {
        cwd: f.checkout,
        env: {
          ...f.env,
          INIT_CWD: f.subdir,
          CARGO_TARGET_DIR: path.join(f.root, `${name}-target`),
        },
        stdio: ['pipe', 'pipe', 'pipe'],
        timeout: 30000,
      });
      let stdout = '';
      let stderr = '';
      child.stdout.setEncoding('utf8').on('data', (chunk) => { stdout += chunk; });
      child.stderr.setEncoding('utf8').on('data', (chunk) => { stderr += chunk; });
      const run = { ended: null };
      const done = new Promise((resolve) => {
        child.on('error', (error) => resolve((run.ended = { error, stdout, stderr })));
        child.on('close', (status, signal) => resolve((run.ended = { status, signal, stdout, stderr })));
      });
      // A host that already ended has closed its stdin: closing it again is a no-op, not a broken pipe.
      child.stdin.on('error', () => {});
      runs.push(Object.assign(run, { release: () => { if (!child.stdin.writableEnded) child.stdin.end('{}'); }, done }));
    }
    // `writeDevHostRelease` writes `manifest.json` before `DEV_ADDON_FILE`, so wait for both to land.
    const liveRuns = () => fs.readdirSync(runtime)
      .filter((name) => name.startsWith('run-')
        && fs.existsSync(path.join(runtime, name, 'manifest.json'))
        && fs.existsSync(path.join(runtime, name, DEV_ADDON_FILE)));
    const deadline = Date.now() + 20000;
    while (liveRuns().length < 2) {
      for (const run of runs) assert.equal(run.ended, null, `a host ended before its stdin closed: ${JSON.stringify(run.ended)}`);
      assert.ok(Date.now() < deadline, 'both hosts must be running from their staged artifacts');
      await new Promise((resolve) => setTimeout(resolve, 10));
    }
    const runDirs = liveRuns();
    assert.equal(runDirs.length, 2, 'concurrent consumers have distinct confined run directories');
    for (const runDir of runDirs) {
      const directory = path.join(runtime, runDir);
      const manifest = JSON.parse(fs.readFileSync(path.join(directory, 'manifest.json'), 'utf8'));
      assert.equal(manifest.schemaVersion, 2);
      assert.equal(manifest.components.payload.root, '.');
      assert.equal(manifest.components.payload.digest, contentPayloadDigest(manifest.files, '.'));
      const addon = readDevAddon(path.join(directory, 'manifest.json'));
      const stagedAddon = path.resolve(f.checkout, addon.path);
      assert.equal(hashFile(stagedAddon), hashFile(f.env.DEV_TEST_NATIVE_ADDON));
      assert.equal(addon.napiVersion, 8);
      const entry = manifest.entries.fgos;
      assert.equal(path.resolve(f.checkout, entry), path.join(directory, binaryName));
      assert.equal(hashFile(path.join(directory, binaryName)), hashFile(f.stubHost));
      assert.equal(manifest.files.find((file) => file.class === 'native-host').digest, hashFile(f.stubHost));
      const { artifactDigest, ...withoutDigest } = manifest;
      assert.equal(artifactDigest, computeArtifactDigest(withoutDigest));
    }
    runs[0].release();
    const first = await runs[0].done;
    assert.equal(first.status, 0, `${first.error ?? ''}\n${first.stderr}`);
    await settledEntries(runtime, 1);
    assert.equal(fs.readdirSync(runtime).filter((name) => name.startsWith('run-')).length, 1, 'one completed run never cleans the other live consumer');
    runs[1].release();
    const second = await runs[1].done;
    assert.equal(second.status, 0, `${second.error ?? ''}\n${second.stderr}`);
    assert.deepEqual(await settledEntries(runtime, 0), ['user-owned']);
    assert.equal(fs.readFileSync(userFile, 'utf8'), 'preserve');
  } finally {
    for (const run of runs) run.release();
    await Promise.all(runs.map((run) => run.done));
    f.cleanup();
  }
});
