// fgos-cli-harness.mjs -- bộ đồ nghề dùng chung của các file test CLI. Không có
// test nào ở đây: chỉ import, hằng số và helper mà các file test bên cạnh dùng
// chung. __dirname được định nghĩa lùi một cấp để trỏ về test/cli/.
import { initializeWorkRepository } from '../../helpers/work-store-release.mjs';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync, spawnSync } from 'node:child_process';
import { cliEntryFor, spawnFgos } from '../../helpers/cli-entry.mjs';
import { initFixtureRepo, activateGitFixture } from '../../helpers/git-fixture.mjs';
import { projectConfigPath, writeProjectConfig } from '../../helpers/config-fixture.mjs';

// The CLI under test, resolved by absolute path so it works regardless of the spawned process's cwd (which every
// test points at a fresh mkdtemp dir, never the repo's own `.fgos/`).
const __dirname = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const FGOS = path.resolve(__dirname, '../../bin/fgos.mjs');

// One fixed, test-only session id on every spawned child's own env (never on process.env), so every call of one
// test resolves the same writer whatever shell runs the suite. A caller's own extraEnv.FGOS_SESSION_ID still wins.
const DEFAULT_CLI_SESSION_ID = 'fgos-cli-harness-test';

// A fresh scratch dir with no `.fgos/` at all. Only tests of pre-init or first-init behaviour use it directly.
function rawTmpCwd() {
  return fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-cli-')));
}

// A repository `fgos init` has run in, through the real CLI.
function tmpCwd() {
  const cwd = rawTmpCwd();
  initializeWorkRepository(cwd);
  assert.equal(run(cwd, ['init']).status, 0, 'tmpCwd(): "fgos init" failed to bootstrap .fgos/');
  configureLocalOnlyStore(cwd);
  return cwd;
}

// A fixture repository has no remote to publish events to, so it says so the way a real local-only project does:
// `eventStore.sync.intervalSec: 0` turns the publish timer off. The trigger itself is proven in
// test/event-store/triggers.test.mjs; a test that wants publishing writes its own project config.
function configureLocalOnlyStore(cwd) {
  if (!fs.existsSync(projectConfigPath(cwd))) writeProjectConfig(cwd, { eventStore: { sync: { intervalSec: 0 } } });
}

// A fresh store, copied from one this process initialized once through the CLI: the same `.fgos/` files for a
// fraction of the cost (init writes no path that names its own root).
function tmpCwdFast() {
  return tmpCwdFromTemplate();
}

let fgosTemplateDir = null;

function fgosTemplateSourceDir() {
  if (!fgosTemplateDir) fgosTemplateDir = path.join(tmpCwd(), '.fgos');
  return fgosTemplateDir;
}

function tmpCwdFromTemplate() {
  const cwd = rawTmpCwd();
  initializeWorkRepository(cwd);
  fs.cpSync(fgosTemplateSourceDir(), path.join(cwd, '.fgos'), { recursive: true });
  return cwd;
}

function run(cwd, args, extraEnv = {}) {
  const env = { ...process.env, FGOS_SESSION_ID: DEFAULT_CLI_SESSION_ID, ...extraEnv };
  return spawnFgos(FGOS, args, { cwd, encoding: 'utf8', env });
}

// Every verb's success path prints one fgos.v1 envelope {contract, generated_at, data_hash, data}. This asserts the
// envelope shape once per call site and hands back the verb's own `data`.
function envelopeData(stdout) {
  const envelope = JSON.parse(stdout);
  assert.deepEqual(Object.keys(envelope).sort(), ['contract', 'data', 'data_hash', 'generated_at']);
  assert.equal(envelope.contract, 'fgos.v1');
  assert.match(envelope.data_hash, /^[0-9a-f]{64}$/);
  assert.ok(!Number.isNaN(Date.parse(envelope.generated_at)));
  return envelope.data;
}

function initGitCwd() {
  return initFixtureRepo(tmpCwd());
}

function initGitCwdFast() {
  return initFixtureRepo(tmpCwdFast());
}

function gitHead(cwd) {
  return execFileSync('git', ['rev-parse', 'HEAD'], { cwd, encoding: 'utf8' }).trim();
}

// A real git repo with no resolvable HEAD, for the gitHeadless notice tests.
function initHeadlessGitCwd() {
  const cwd = tmpCwd();
  execFileSync('git', ['init', '-q'], { cwd });
  return cwd;
}

function initHeadlessGitCwdFast() {
  const cwd = tmpCwdFast();
  execFileSync('git', ['init', '-q'], { cwd });
  return cwd;
}

// Commits the file and whatever else is pending (`git add -A`).
function commitFile(cwd, filename, content = 'work\n') {
  fs.writeFileSync(path.join(cwd, filename), content);
  execFileSync('git', ['add', '-A'], { cwd });
  execFileSync('git', ['commit', '-q', '-m', `work: ${filename}`], { cwd });
}

// A `.fgos`-inited main checkout plus a linked worktree of it with no `.fgos/` at all (ADR0020). `main` is where the
// real store lives, `wt` is the `.fgos/`-less cwd a worktree-resident session runs commands from.
function tmpLinkedWorktree() {
  const main = tmpCwdFast();
  execFileSync('git', ['init', '-q', '-b', 'main'], { cwd: main });
  execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: main });
  execFileSync('git', ['config', 'user.name', 'Test'], { cwd: main });
  commitFile(main, 'seed.txt');
  // After the seed commit: its `git add -A` must not commit the fence.
  activateGitFixture(main);
  const wt = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-cli-wt-')));
  fs.rmdirSync(wt);
  execFileSync('git', ['worktree', 'add', '-b', 'tsk-56t-dir-flag-test', wt], { cwd: main });
  fs.rmSync(path.join(wt, '.fgos'), { recursive: true, force: true });
  return { main, wt };
}

// Where `docs-index` writes its manifest under the root it scans (which tracks --dir).
function docsIndexManifestPath(root) {
  return path.join(root, 'docs', 'enduser-docs-index.json');
}

// The territory manifest init writes (install-coexistence; packages/distribution/rust/src/coexistence.rs).
function coexistPath(cwd) {
  return path.join(cwd, '.fgos', 'coexistence.json');
}

export {
  FGOS,
  assert,
  cliEntryFor,
  coexistPath,
  commitFile,
  docsIndexManifestPath,
  envelopeData,
  execFileSync,
  fileURLToPath,
  fs,
  gitHead,
  initGitCwd,
  initGitCwdFast,
  initHeadlessGitCwd,
  initHeadlessGitCwdFast,
  os,
  path,
  rawTmpCwd,
  run,
  spawnSync,
  tmpCwd,
  tmpCwdFast,
  tmpCwdFromTemplate,
  tmpLinkedWorktree,
};
