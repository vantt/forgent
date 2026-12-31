// Shared fixture for the fgctl init test files: the fgctl binary, process helpers, and one
// staged release tree per test file. Split across files so the runner executes them in parallel;
// every `fgctl init` runs the real runtime tail (init, doctor --fix, doctor), which is the cost.
import { before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync, execFileSync } from 'node:child_process';
import crypto from 'node:crypto';
import { globalConfigPath, projectConfigExists, writeGlobalConfig, writeProjectConfig } from '../helpers/config-fixture.mjs';
import { waitForSealChildrenOf } from '../helpers/process-tmp-root.mjs';
import { linkReleaseTree, replaceFile } from '../helpers/link-release-tree.mjs';
import { releaseBinaryPath } from '../../scripts/lib/release-binary-path.mjs';
import { releaseTargetForHost } from '../../scripts/lib/release-targets.mjs';
import { REPO_ROOT, buildRustDistribution, releaseOutputDir } from '../../scripts/build-rust-distribution.mjs';
import { computeArtifactDigest } from '../../scripts/lib/release-artifact.mjs';

export const FGCTL_BIN = releaseBinaryPath(releaseOutputDir(), 'fgctl');

export const releaseDirName = (digest) => (process.platform === 'win32' ? digest.replace(':', '-') : digest);

/**
 * Removes a fixture tree. On Windows a release `bin` whose executables just ran can stay
 * delete-pending for a moment after the process exits (a closing image handle or an on-access
 * scan), so the removal of its directory fails with ENOTEMPTY or EBUSY; the removal is retried
 * and still throws when the tree cannot be removed.
 */
export function removeTree(dir) {
  fs.rmSync(dir, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
}

/**
 * Removes a state home (or a root holding one) that an `fgctl init`, upgrade or repair ran against. Its runtime tail
 * hands the store publish to a detached `fgos store sync` child that outlives the command and keeps writing
 * into the state home, so the removal first waits for that child, through the process door's bounded wait.
 */
export function removeStateHome(dir) {
  waitForSealChildrenOf(dir);
  removeTree(dir);
}

// Filled by the before() hook that useReleaseFixture() registers.
export const fixture = { releaseDir: null, digest: null };

/**
 * `env` without the variable pair that names the outer run's active release. A staged release
 * runs its own payload; handed that pair, its host would run the checkout's payload instead.
 */
export function withoutActiveRelease(env) {
  const { FGOS_ACTIVE_RELEASE_PATH, FGOS_ACTIVE_MANIFEST_PATH, ...rest } = env;
  return rest;
}

// The one line init, upgrade and repair end with when the activation went through but `fgos doctor` still lists
// checks that need the user.
const NOT_READY = /not ready: the checks listed above need you/;

/** True when an init, upgrade or repair run activated its release: it exited 0, or ended on "not ready". Takes a spawn result (`status`) or a waitForProcess result (`code`). */
export function activated(run) {
  return (run.status ?? run.code) === 0 || NOT_READY.test(run.stderr);
}

/**
 * Restamps a release directory into a new temp directory (files hard-linked, the manifest its own) with a new digest computed
 * under the digest of the edited manifest, as the build computes it. Returns its dir and digest. An `edit` that
 * changes another file of the tree does it through `replaceFile`.
 */
export function restampRelease(fromDir, prefix, edit) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), prefix));
  linkReleaseTree(fromDir, dir);
  const manifestPath = path.join(dir, 'manifest.json');
  const manifest = JSON.parse(fs.readFileSync(manifestPath, 'utf8'));
  if (edit) edit(manifest, dir);
  delete manifest.artifactDigest;
  manifest.artifactDigest = computeArtifactDigest(manifest);
  replaceFile(manifestPath, JSON.stringify(manifest, null, 2) + '\n');
  return { dir, digest: manifest.artifactDigest };
}

/**
 * Writes an invalid machine-id into stateHome so that post-publish fgos init
 * in the runtime tail refuses on every platform.
 */
export function injectTailFailure(stateHome) {
  if (!stateHome) return;
  fs.mkdirSync(stateHome, { recursive: true });
  fs.writeFileSync(path.join(stateHome, 'machine-id'), 'INVALID_MACHINE_ID\n');
}

/**
 * Runs fgctl (`runFgctlRaw` is the unadjusted run). These suites prove activation (stage, verify, publish, shims, pin, tail), which does not depend on
 * whether the machine running them has agent CLIs, a trust store or a sandbox. An init, upgrade or repair that
 * activated but ended on "not ready" is therefore reported with status 0 and `notReady: true`; the closing block and
 * its exit code have their own proofs (the closing_block unit tests and `closing-block.test.mjs`). Every other
 * failure keeps its real status.
 */
// `fgctl init` runs `fgos doctor --fix`, whose semantic-search-model-fetch fix fetches the embedding model into
// `<stateHome>/models/` when it is missing. Every test's state home is new, so a run that found nothing seeded
// downloaded the model from huggingface.co, and the files hit the 600 s watchdog whenever the network was slow.
// Two layers keep these runs off the network:
//  1. the machine's own verified copy is hard-linked into the state home (a copy when linking fails), which makes
//     the fix a no-op; the fix still checks every file's size and sha256;
//  2. the run's global config names a local folder as `semanticSearch.modelSource`, so a missing or corrupt seed is
//     imported from that folder or reported missing, and is never fetched from a remote host. A folder source is
//     read as `<folder>/<file.path>`, so it names the model's own subdirectory under the machine copy.
// The test process's HOME is a temporary directory (process-tmp-root.mjs), so the machine copy is found from
// the account's home in the password database.
// FGCTL_TEST_MODEL_SOURCE names another source for one run (an unreachable `https://` root proves no test waits on
// a remote host); the seed is skipped then, so the fix has to use that source.
const MACHINE_MODELS = path.join(os.userInfo().homedir, '.local', 'state', 'fgos', 'models');
const SOURCE_OVERRIDE = process.env.FGCTL_TEST_MODEL_SOURCE;

// The model's own subdirectory under the machine copy (its name carries the revision, so it is read, not written
// here), or null when this machine has none.
function machineModelFolder() {
  if (!fs.existsSync(MACHINE_MODELS)) return null;
  const dir = fs.readdirSync(MACHINE_MODELS, { withFileTypes: true }).find((entry) => entry.isDirectory());
  return dir ? path.join(MACHINE_MODELS, dir.name) : null;
}

// The model source of every run: the machine copy's model folder when this machine has one, otherwise an empty
// folder in the test process's private temp root (removed with it), so the fix reports the model missing instead of
// fetching it.
let localModelSource = null;
function modelSource() {
  if (SOURCE_OVERRIDE) return SOURCE_OVERRIDE;
  const machine = machineModelFolder();
  if (machine) return machine;
  localModelSource ??= fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-no-model-'));
  return localModelSource;
}

// The run's global config as a plain object: `{}` when absent, `null` when it is not the JSON this fixture writes.
function readGlobalConfig(home) {
  const file = globalConfigPath(home);
  if (!fs.existsSync(file)) return {};
  try {
    const body = fs.readFileSync(file, 'utf8').split('\n').filter((line) => !line.startsWith('#')).join('\n');
    return JSON.parse(body);
  } catch {
    return null;
  }
}

// Pins the model source and turns the watcher off in the run's global config (`watcher.enabled` is global-only, so
// a project config cannot carry it). A config the run's HOME already holds is merged, never overwritten, and a
// value it already sets stays; one this fixture cannot read is left alone.
function pinGlobalConfig(home) {
  if (!home) return;
  const current = readGlobalConfig(home);
  if (current === null) return;
  const pinned = {
    ...current,
    semanticSearch: { modelSource: modelSource(), ...current.semanticSearch },
    watcher: { enabled: false, ...current.watcher },
  };
  writeGlobalConfig(home, pinned);
}

function seedModels(stateHome) {
  if (SOURCE_OVERRIDE || !stateHome || !fs.existsSync(MACHINE_MODELS)) return;
  const target = path.join(stateHome, 'models');
  if (fs.existsSync(target)) return;
  const link = (from, to) => {
    for (const entry of fs.readdirSync(from, { withFileTypes: true })) {
      const src = path.join(from, entry.name);
      const dst = path.join(to, entry.name);
      if (entry.isDirectory()) {
        fs.mkdirSync(dst, { recursive: true });
        link(src, dst);
      } else if (entry.isFile()) {
        try { fs.linkSync(src, dst); } catch { fs.copyFileSync(src, dst); }
      }
    }
  };
  fs.mkdirSync(target, { recursive: true });
  link(MACHINE_MODELS, target);
}

/** Pins what an `fgctl init` run arms off, for a test that spawns fgctl itself instead of going through runFgctl. */
export function pinInitTimers({ cwd, home }) {
  pinTimersOff(cwd);
  pinGlobalConfig(home);
}

// A scratch clone onboarded by an init must arm no OS timer: the machine's own config can turn cross-machine mail
// on, and a unit armed for a directory the test removes keeps waking heads afterwards. The watcher is pinned off in
// the run's global config (pinGlobalConfig); this pins the mail in the clone's project config.
function pinTimersOff(cwd) {
  if (!cwd || projectConfigExists(cwd)) return;
  writeProjectConfig(cwd, { mailbox: { crossMachine: { enabled: false } } });
}

export function runFgctlRaw(args, { cwd, stateHome, env = {} } = {}) {
  if (args[0] === 'init') pinTimersOff(cwd);
  seedModels(stateHome);
  const runEnv = {
    ...withoutActiveRelease(process.env),
    FGOS_STATE_HOME: stateHome,
    ...env,
  };
  pinGlobalConfig(runEnv.HOME);
  const res = spawnSync(FGCTL_BIN, args, {
    cwd,
    env: runEnv,
    encoding: 'utf8',
  });
  // A run that never started or was killed has no status and often no output; say which, or the red names no cause.
  if (res.status === null) {
    throw new Error(`fgctl ${args.join(' ')} gave no exit status: ${res.error?.message ?? `signal ${res.signal}`}\n${res.stderr ?? ''}`);
  }
  return res;
}

export function runFgctl(args, opts = {}) {
  const res = runFgctlRaw(args, opts);
  if (res.status === 2 && ['init', 'upgrade', 'repair'].includes(args[0]) && NOT_READY.test(res.stderr)) {
    return { ...res, status: 0, notReady: true };
  }
  return res;
}

export function runShim(shimPath, args, opts = {}) {
  if (process.platform === 'win32') {
    const clean = shimPath.replace(/^\\\\\?\\/, '').replace(/\\/g, '/');
    return spawnSync('sh', [clean, ...args], opts);
  }
  return spawnSync(shimPath, args, opts);
}

/** Stages one release tree for the calling test file and removes it afterwards. */
export function useReleaseFixture() {
  before(() => {
    assert.ok(fs.existsSync(FGCTL_BIN), `fgctl binary must exist at ${FGCTL_BIN}`);
    fixture.releaseDir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-init-fixture-'));
    const res = buildRustDistribution({ outDir: fixture.releaseDir, repoRoot: REPO_ROOT });
    fixture.digest = res.artifactDigest;
  });

  after(() => {
    if (fixture.releaseDir && fs.existsSync(fixture.releaseDir)) {
      removeTree(fixture.releaseDir);
    }
  });
}

/**
 * Copies a tree as init wrote it. `fs.cpSync` gives every directory it makes the umask's default mode, so a 0700
 * directory the Git WAL trusts comes back 0775 under umask 002 and a 0500 hooks directory loses its mode; each
 * directory's mode is copied after the files.
 */
function copyTreeKeepingModes(from, to) {
  fs.cpSync(from, to, { recursive: true, preserveTimestamps: true, verbatimSymlinks: true });
  const walk = (src, dst) => {
    const stat = fs.lstatSync(src);
    if (!stat.isDirectory()) return;
    for (const entry of fs.readdirSync(src)) walk(path.join(src, entry), path.join(dst, entry));
    fs.chmodSync(dst, stat.mode & 0o7777);
  };
  walk(from, to);
}

// What a shared initialized workspace keeps a copy of.
const savedNames = (ws) => (ws.home ? ['proj', 'state', 'home'] : ['proj', 'state']);

/**
 * One real `fgctl init --from <release>` per test file, replayed for each case at the same
 * absolute paths. A case whose starting point is an initialized workspace calls `restore()` and
 * gets the exact files that init wrote, instead of paying for its own init (a full runtime tail
 * each time). Cases inside one file run one after another, so no two live cases share the paths.
 * `releaseDir` is a function: the release it names is built by an earlier `before()` hook.
 * `prepare(ws)` runs before the init, in the fresh project (a pin or a leftover file the init must meet);
 * `ws.result` keeps the init's own run for a case that asserts on what it printed.
 */
export function useInitializedWorkspace(releaseDir, { tag = 'initialized', ownHome = false, prepare = null } = {}) {
  const ws = { root: null, proj: null, state: null, home: null, result: null, restore: null };
  let saved = null;
  before(() => {
    ws.root = fs.mkdtempSync(path.join(os.tmpdir(), `fgctl-${tag}-`));
    ws.proj = path.join(ws.root, 'proj');
    ws.state = path.join(ws.root, 'state');
    saved = path.join(ws.root, 'saved');
    fs.mkdirSync(ws.proj);
    fs.mkdirSync(ws.state, { mode: 0o700 });
    // ownHome: the init runs with HOME at a directory of its own (ws.home), as the cases do.
    if (ownHome) fs.mkdirSync((ws.home = path.join(ws.root, 'home')));
    execFileSync('git', ['init'], { cwd: ws.proj });
    execFileSync('git', ['config', 'user.name', 'Test User'], { cwd: ws.proj });
    execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: ws.proj });
    if (prepare) prepare(ws);
    const res = runFgctl(['init', '--from', releaseDir()], { cwd: ws.proj, stateHome: ws.state, env: ws.home ? { HOME: ws.home } : {} });
    assert.equal(res.status, 0, `fgctl init of the shared workspace must succeed: ${res.stderr}`);
    ws.result = res;
    for (const name of savedNames(ws)) {
      copyTreeKeepingModes(path.join(ws.root, name), path.join(saved, name));
    }
  });
  ws.restore = () => {
    for (const name of savedNames(ws)) {
      removeStateHome(path.join(ws.root, name));
      copyTreeKeepingModes(path.join(saved, name), path.join(ws.root, name));
    }
    return ws;
  };
  after(() => {
    if (ws.root) removeStateHome(ws.root);
  });
  return ws;
}

// A PATH whose first `git` drops the `-c gc.auto=0` and `-c maintenance.auto=false` switches a
// borrowed git runs with, then runs the real git: a git that can start a background gc while it
// borrows a lock. An environment fixture for the activation gate's escaped-holder case, not a code
// branch: the gc that escapes the borrow still holds the description and the drain must end it.
export function pathWithGcLeakingGit(dir) {
  const real = execFileSync('sh', ['-c', 'command -v git'], { encoding: 'utf8' }).trim();
  const bin = path.join(dir, 'gc-leaking-git');
  fs.mkdirSync(bin, { recursive: true });
  fs.writeFileSync(
    path.join(bin, 'git'),
    [
      '#!/bin/sh',
      'n=$#',
      'while [ $n -gt 0 ]; do',
      '  a=$1; shift; n=$((n-1))',
      '  if [ "$a" = -c ] && { [ "$1" = gc.auto=0 ] || [ "$1" = maintenance.auto=false ]; }; then shift; n=$((n-1)); continue; fi',
      '  set -- "$@" "$a"',
      'done',
      `exec '${real}' "$@"`,
      '',
    ].join('\n'),
    { mode: 0o755 },
  );
  return `${bin}${path.delimiter}${process.env.PATH}`;
}

export function waitForProcess(proc) {
  return new Promise((resolve) => {
    let stdout = '';
    let stderr = '';
    proc.stdout.on('data', (d) => (stdout += d));
    proc.stderr.on('data', (d) => (stderr += d));
    proc.on('close', (code) => {
      resolve({ code, stdout, stderr });
    });
  });
}

// The target this host downloads; a host with no published release (a developer's macOS machine)
// still exercises the download path against the Linux-named fixture through FGCTL_TARGET.
export const RELEASE_TARGET = releaseTargetForHost()?.triple ?? 'x86_64-unknown-linux-gnu';

export function makeDownloadProject(tag) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), `fgctl-${tag}-`));
  const proj = path.join(root, 'proj');
  fs.mkdirSync(proj);
  execFileSync('git', ['init'], { cwd: proj });
  execFileSync('git', ['config', 'user.name', 'Test User'], { cwd: proj });
  execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: proj });
  const home = path.join(root, 'home');
  const state = path.join(root, 'state');
  fs.mkdirSync(home);
  fs.mkdirSync(state, { mode: 0o700 });
  return { root, proj, home, state };
}

// Writes fgos-<tag>-<target>.tar.gz of the fixture release plus SHA256SUMS.
export function makeReleaseAssets(dir, tag, { sums = 'correct' } = {}) {
  fs.mkdirSync(dir, { recursive: true });
  const asset = `fgos-${tag}-${RELEASE_TARGET}.tar.gz`;
  const tarball = path.join(dir, asset);
  // Relative archive name from inside `dir`: a GNU tar (Git for Windows) reads `C:` as a remote host.
  execFileSync('tar', ['-czf', asset, '-C', fixture.releaseDir, '.'], { cwd: dir });
  const hash = (data) => crypto.createHash('sha256').update(data).digest('hex');
  let line;
  if (sums === 'correct') line = `${hash(fs.readFileSync(tarball))}  ${asset}\n`;
  else if (sums === 'wrong') line = `${hash('not the tarball')}  ${asset}\n`;
  else line = `${hash('x')}  unrelated-${asset}\n`;
  fs.writeFileSync(path.join(dir, 'SHA256SUMS'), line);
  return asset;
}

export function readActivation(proj) {
  return JSON.parse(fs.readFileSync(path.join(proj, '.fgos', 'installation', 'activation.json'), 'utf8'));
}

export function writePinFor(proj, releaseVersion) {
  fs.mkdirSync(path.join(proj, '.fgos'), { recursive: true });
  fs.writeFileSync(
    path.join(proj, '.fgos', 'distribution.json'),
    JSON.stringify({
      schemaVersion: 1,
      projectRuntime: { policy: 'exact-digest', artifactDigest: fixture.digest, releaseVersion, channel: null, allowPrerelease: false },
    }),
  );
}

/**
 * Live processes whose working directory or any open file lies under one of `prefixes`, read from
 * `/proc` (Linux). On a platform without `/proc` this returns null: the caller cannot prove the
 * absence there and says so instead of passing on an empty list.
 */
export function processesUnder(prefixes) {
  if (!fs.existsSync('/proc/self/fd')) return null;
  const found = [];
  for (const entry of fs.readdirSync('/proc')) {
    if (!/^\d+$/.test(entry) || Number(entry) === process.pid) continue;
    const links = [];
    try { links.push(fs.readlinkSync(`/proc/${entry}/cwd`)); } catch { /* gone or not ours */ }
    try {
      for (const fd of fs.readdirSync(`/proc/${entry}/fd`)) {
        try { links.push(fs.readlinkSync(`/proc/${entry}/fd/${fd}`)); } catch { /* closed meanwhile */ }
      }
    } catch { /* gone or not ours */ }
    const hit = links.find((link) => prefixes.some((prefix) => link.startsWith(prefix)));
    if (hit) {
      let cmdline = '';
      try { cmdline = fs.readFileSync(`/proc/${entry}/cmdline`, 'utf8').replace(/\0/g, ' ').trim(); } catch { /* gone */ }
      found.push({ pid: Number(entry), path: hit, cmdline });
    }
  }
  return found;
}
