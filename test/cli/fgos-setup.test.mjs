// fgos-setup.test.mjs -- `fgos init` through the real CLI. The shared kit lives in ./helpers/fgos-cli-harness.mjs.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import { initializeWorkRepository } from '../helpers/work-store-release.mjs';
import { macosGap } from '../helpers/macos-gaps.mjs';
import {
  assert,
  coexistPath,
  envelopeData,
  execFileSync,
  fs,
  initGitCwd,
  initHeadlessGitCwd,
  os,
  path,
  rawTmpCwd,
  run,
  tmpCwd,
  tmpLinkedWorktree,
} from './helpers/fgos-cli-harness.mjs';


test('init creates .fgos/ with no tracked event file and no Work view, exit 0', () => {
  const cwd = tmpCwd();
  const result = run(cwd, ['init']);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(fs.existsSync(path.join(cwd, '.fgos', 'events.jsonl')), false, 'events live in the Event Store, not a tracked file');
  assert.equal(fs.existsSync(path.join(cwd, '.fgos', 'cache', 'state.json')), false, 'no Work view is folded: the Work store core is gone');
});

test('init on a repository that setup never touched creates the machine id and the store locks directory itself', { skip: macosGap('event-store') }, () => {
  const cwd = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-init-fresh-'));
  execFileSync('git', ['init', '-q', '-b', 'main'], { cwd });
  const stateRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-init-fresh-state-'));
  fs.chmodSync(stateRoot, 0o700);
  // boundary: `init` is the verb under test; the repository must not be prepared by any fixture that already ran it.
  const result = run(cwd, ['init'], { FGOS_STATE_ROOT: stateRoot });
  assert.equal(result.status, 0, result.stderr);
  assert.ok(fs.existsSync(path.join(stateRoot, 'machine-id')), 'init mints the machine id setup would have minted');
  assert.ok(fs.statSync(path.join(cwd, '.git/fgos/events/locks')).isDirectory(), 'init creates the locks directory setup would have created');
});

test('init in a git repo with zero commits reports gitHeadless: true', () => {
  const cwd = initHeadlessGitCwd();
  const result = run(cwd, ['init']);
  assert.equal(result.status, 0);
  const initData = envelopeData(result.stdout);
  assert.equal(initData.gitHeadless, true);
});

test('init in a git repo with a commit does not report gitHeadless', () => {
  const cwd = initGitCwd();
  const result = run(cwd, ['init']);
  assert.equal(result.status, 0);
  const initData = envelopeData(result.stdout);
  assert.equal(initData.gitHeadless, undefined);
});

test('init inside a linked worktree is refused, exit 4 (ADR0020: worktrees never carry .fgos/)', () => {
  const { wt } = tmpLinkedWorktree();
  assert.ok(!fs.existsSync(path.join(wt, '.fgos')));
  const result = run(wt, ['init']);
  assert.equal(result.status, 4);
  assert.match(result.stderr, /linked worktree/);
  assert.ok(!fs.existsSync(path.join(wt, '.fgos')), 'the refused init must not create .fgos/ in the worktree');
});

test('init on a fresh checkout that is not a linked worktree still succeeds, exit 0', () => {
  const cwd = rawTmpCwd();
  initializeWorkRepository(cwd);
  const result = run(cwd, ['init']);
  assert.equal(result.status, 0);
  assert.ok(fs.existsSync(path.join(cwd, '.fgos')));
});

test('init with no other harness present still writes .fgos/coexistence.json with an empty detected_harnesses', () => {
  const cwd = tmpCwd();
  const result = run(cwd, ['init']);
  assert.equal(result.status, 0);
  assert.doesNotMatch(result.stdout, /Detected other harness/);

  const manifest = JSON.parse(fs.readFileSync(coexistPath(cwd), 'utf8'));
  assert.equal(manifest.v, 1);
  assert.deepEqual(manifest.detected_harnesses, []);
});

test('init in a project with a .codex/ marker detects it, reports it in the output, and leaves .codex/ byte/mtime unchanged (read-only)', () => {
  const cwd = tmpCwd();
  const harnessDir = path.join(cwd, '.codex');
  fs.mkdirSync(harnessDir);
  const harnessMarkerFile = path.join(harnessDir, 'state.json');
  fs.writeFileSync(harnessMarkerFile, '{"phase":"idle"}');
  const beforeStat = fs.statSync(harnessMarkerFile);
  const beforeContent = fs.readFileSync(harnessMarkerFile);

  const result = run(cwd, ['init']);
  assert.equal(result.status, 0);
  const initData = envelopeData(result.stdout);
  assert.deepEqual(initData.detectedHarnesses, [{ name: 'codex', markers: ['.codex'] }]);

  const manifest = JSON.parse(fs.readFileSync(coexistPath(cwd), 'utf8'));
  assert.deepEqual(manifest.detected_harnesses, [{ name: 'codex', markers: ['.codex'] }]);

  const afterStat = fs.statSync(harnessMarkerFile);
  assert.equal(afterStat.mtimeMs, beforeStat.mtimeMs);
  assert.deepEqual(fs.readFileSync(harnessMarkerFile), beforeContent);
});

test('init never creates a host AGENTS.md that did not already exist', () => {
  const cwd = tmpCwd();
  const result = run(cwd, ['init']);
  assert.equal(result.status, 0);
  assert.equal(fs.existsSync(path.join(cwd, 'AGENTS.md')), false);
});

test('init runs a second time (idempotent) and rewrites coexistence.json with the same content when nothing in the project changed', () => {
  const cwd = tmpCwd();
  fs.mkdirSync(path.join(cwd, '.claude'));

  assert.equal(run(cwd, ['init']).status, 0);
  const first = JSON.parse(fs.readFileSync(coexistPath(cwd), 'utf8'));

  assert.equal(run(cwd, ['init']).status, 0);
  const second = JSON.parse(fs.readFileSync(coexistPath(cwd), 'utf8'));

  assert.deepEqual(second, first);
});
