// checks.test.mjs -- registry check của `fgos doctor` cùng phần chứng minh ở
// mức CLI rằng `fgos doctor` (có/không --pretty) hành xử đúng CTR001/D7.
// Harness spawnSync thật, không mock chính process CLI.
//
// tsk-67g: 10 test dựng môi trường thật cho `fgos setup` đã dọn sang các file
// checks-setup-*.test.mjs bên cạnh.
//
// tsk-25b: main đã thêm nhiều check mới (root-drift,
// events-jsonl-*, work-*-vocabulary, ...) từ sau lần chẻ đầu,
// khiến file này lại vượt ngưỡng ~30s. Phần drift/vocabulary/index-staleness
// của chính work-item store ở lại đây; phần config/CLI-wiring/doctor runtime
// tách sang checks-doctor-config.test.mjs cạnh đó -- cùng D2 (chẻ cơ học,
// mỗi file dưới ~30s) tsk-3um/tsk-67g đã áp dụng.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import { writeProjectConfig, writeAccountsFile } from '../helpers/config-fixture.mjs';
import {
  DOCTOR_CHECKS,
  addWork,
  appendEvent,
  assert,
  checkById,
  execFileSync,
  fs,
  initRepo,
  initStore,
  mainCheckoutHookWired,
  mkTemp,
  path,
  spawnSync,
  withHome,
} from './helpers/setup-checks-harness.mjs';
import { createGitInspect, gitPortOptions } from '../../src/git/inspect.mjs';
import { createDoctorRun } from '../../src/setup/checks.mjs';
import { activateGitFixture } from '../helpers/git-fixture.mjs';
import { ensureScriptAddon } from '../../scripts/lib/git-ports.mjs';

// Single-file runs need the same real native payload as the suite launcher.
// Keep Git's probe cache in this test process's private temporary tree.
process.env.FGOS_STATE_ROOT = mkTemp('fgos-checks-state-');
ensureScriptAddon();
import { freezeLegacyWorkFixture } from '../helpers/work-store-release.mjs';

// ─── Unit tests: DOCTOR_CHECKS ─────────────────────────────────────────────

test('DOCTOR_CHECKS has exactly the registered setup/doctor checks, with no repo-rule row', () => {
  assert.deepEqual(
    DOCTOR_CHECKS.map((c) => c.id).sort(),
    [
      'root-drift',
      'work-classification-vocabulary',
      'work-step-vocabulary',
      'work-recorded-conflicts',
      'delivered-not-on-trunk',
      'worker-slots-ceiling-usable',
      'workflow-capabilities-configured',
      'workflow-case-binding-sentinel',
      'workflow-case-bindings',
      'domain-registry-compiled',
      // Phase 01 group D: the three preconditions for an interactive dispatch.
      // Phase 07 (herdr-trust-supervisor R3): codex-toml/agy trust stores had
      // no doctor coverage at all -- only claude-json's default path did.
      'seat-binding-dry-bind',
      'blind-steps-use-proven-pools',
      // Phase 06 (executor-policy-dispatch-seams): legacy policy-shaped
      // executor/capability warnings, named with their migration target.
      // Phase 09: rust-host-r1-kernel release tree builder and doctor.
      'runner-patterns-config',
    ].sort(),
  );
});

test('root-drift passes when no fgw/<root> branch is ahead of its target', () => {
  const dir = initRepo('checks-root-drift-clean-');
  execFileSync('git', ['checkout', '-q', '-b', 'fgw/root'], { cwd: dir });
  execFileSync('git', ['checkout', '-q', 'main'], { cwd: dir });
  const fgosDir = path.join(dir, '.fgos');
  initStore(fgosDir);
  addWork(fgosDir, { id: 'root', title: 'root', kind: 'feature', risk: 'light', verify: 'true', status: 'todo', deps: [], refs: [] });
  addWork(fgosDir, { id: 'leaf', title: 'leaf', kind: 'feature', risk: 'light', verify: 'true', status: 'todo', deps: [], refs: [], parent: 'root' });

  const { passed, message } = checkById('root-drift').check(dir);
  assert.equal(passed, true);
  assert.match(message, /no root branch is drifted/);
  fs.rmSync(dir, { recursive: true, force: true });
});

test('root-drift fails and names the drifted root when fgw/<root> is ahead of main', () => {
  const dir = initRepo('checks-root-drift-dirty-');
  execFileSync('git', ['checkout', '-q', '-b', 'fgw/root'], { cwd: dir });
  fs.writeFileSync(path.join(dir, 'child-work.txt'), 'merged leaf work\n');
  execFileSync('git', ['add', 'child-work.txt'], { cwd: dir });
  execFileSync('git', ['commit', '-qm', 'leaf merged into root'], { cwd: dir });
  execFileSync('git', ['checkout', '-q', 'main'], { cwd: dir });
  const fgosDir = path.join(dir, '.fgos');
  initStore(fgosDir);
  addWork(fgosDir, { id: 'root', title: 'root', kind: 'feature', risk: 'light', verify: 'true', status: 'todo', deps: [], refs: [] });
  addWork(fgosDir, { id: 'leaf', title: 'leaf', kind: 'feature', risk: 'light', verify: 'true', status: 'todo', deps: [], refs: [], parent: 'root' });

  const { passed, message } = checkById('root-drift').check(dir);
  assert.equal(passed, false);
  assert.match(message, /root/);
  assert.match(message, /fgos sync-root/);
  fs.rmSync(dir, { recursive: true, force: true });
});

// tsk-4qu: the drift class this check used to miss entirely. A leaf merges
// into fgw/<root> regardless of the root's status, so a root closed out
// (delivered/retrospective/cleanup/done) can be left holding commits its
// target never got — and driftStatus reports needsSync:false for exactly
// those, keeping them out of every merge bucket. Observed live twice
// (tsk-4ns, tsk-53n) before anything reported it.

test('root-drift reports a CLOSED-OUT root whose branch still holds work outside its target', () => {
  const dir = initRepo('checks-root-drift-stranded-');
  execFileSync('git', ['checkout', '-q', '-b', 'fgw/root'], { cwd: dir });
  fs.writeFileSync(path.join(dir, 'leaf-work.txt'), 'leaf work merged into the root branch\n');
  execFileSync('git', ['add', 'leaf-work.txt'], { cwd: dir });
  execFileSync('git', ['commit', '-qm', 'leaf merged into root after the root was closed out'], { cwd: dir });
  execFileSync('git', ['checkout', '-q', 'main'], { cwd: dir });
  const fgosDir = path.join(dir, '.fgos');
  initStore(fgosDir);
  // `delivered` is what makes this the tsk-4qu case rather than the ordinary
  // drift one above: isResolvedStatus(root) is true, so needsSync is false.
  addWork(fgosDir, { id: 'root', title: 'root', kind: 'feature', risk: 'light', verify: 'true', status: 'delivered', deps: [], refs: [] });
  addWork(fgosDir, { id: 'leaf', title: 'leaf', kind: 'feature', risk: 'light', verify: 'true', status: 'delivered', deps: [], refs: [], parent: 'root' });

  const { passed, message } = checkById('root-drift').check(dir);
  assert.equal(passed, false, 'a closed-out root holding unsynced work must not pass silently');
  assert.match(message, /closed out with work still outside their target/);
  assert.match(message, /nothing will sync these automatically/);
  assert.match(message, /root \(fgw\/root is 1 commit\(s\) ahead of main\)/);
  assert.match(message, /fgos sync-root/);
  fs.rmSync(dir, { recursive: true, force: true });
});

// wontfix is the deliberate exception: an abandoned item's branch is SUPPOSED
// to sit outside its target forever, so reporting it would be noise. This is
// why the check spells out the completed statuses instead of reusing
// isResolvedStatus, which folds wontfix in with them.
test('root-drift stays silent for a wontfix root whose branch is ahead — abandoned work is meant to sit outside', () => {
  const dir = initRepo('checks-root-drift-wontfix-');
  execFileSync('git', ['checkout', '-q', '-b', 'fgw/root'], { cwd: dir });
  fs.writeFileSync(path.join(dir, 'abandoned.txt'), 'work that was deliberately abandoned\n');
  execFileSync('git', ['add', 'abandoned.txt'], { cwd: dir });
  execFileSync('git', ['commit', '-qm', 'abandoned work'], { cwd: dir });
  execFileSync('git', ['checkout', '-q', 'main'], { cwd: dir });
  const fgosDir = path.join(dir, '.fgos');
  initStore(fgosDir);
  addWork(fgosDir, { id: 'root', title: 'root', kind: 'feature', risk: 'light', verify: 'true', status: 'wontfix', deps: [], refs: [] });
  addWork(fgosDir, { id: 'leaf', title: 'leaf', kind: 'feature', risk: 'light', verify: 'true', status: 'wontfix', deps: [], refs: [], parent: 'root' });

  const { passed, message } = checkById('root-drift').check(dir);
  assert.equal(passed, true);
  assert.match(message, /no root branch is drifted/);
  fs.rmSync(dir, { recursive: true, force: true });
});

// The row tests above assert the verdict, not the cost; this one owns the cost. Each delivered item used to cost a
// git run to look for its branch even when the checkout holds no fgw/* branch at all.
test('the delivered-not-on-trunk check runs a bounded number of git commands however many work items there are', () => {
  const countGitRuns = (itemCount, { stranded = false } = {}) => {
    const dir = initRepo(`checks-delivered-bounded-${itemCount}-`);
    if (stranded) {
      execFileSync('git', ['checkout', '-q', '-b', 'fgw/item-0'], { cwd: dir });
      fs.writeFileSync(path.join(dir, 'stranded.txt'), 'work that never reached the trunk\n');
      execFileSync('git', ['add', 'stranded.txt'], { cwd: dir });
      execFileSync('git', ['commit', '-qm', 'stranded work'], { cwd: dir });
      execFileSync('git', ['checkout', '-q', 'main'], { cwd: dir });
    }
    const fgosDir = path.join(dir, '.fgos');
    initStore(fgosDir);
    for (let index = 0; index < itemCount; index += 1) {
      addWork(fgosDir, { id: `item-${index}`, title: 'item', kind: 'feature', risk: 'light', verify: 'true', status: 'delivered', deps: [], refs: [] });
    }
    // The row hands this one port to unmergedDeliveries too, so every git port call of the row is counted. Only
    // detectTrunk and doctorWorkView run git outside the port, and they are one fixed run each.
    const real = createGitInspect(gitPortOptions(dir));
    let calls = 0;
    const counting = Object.fromEntries(Object.keys(real).map((name) => [name, (...args) => { calls += 1; return real[name](...args); }]));
    const result = checkById('delivered-not-on-trunk').check(dir, createDoctorRun({ gitInspect: () => counting }));
    fs.rmSync(dir, { recursive: true, force: true });
    return { calls, result };
  };
  for (const itemCount of [12, 2]) {
    const { calls, result } = countGitRuns(itemCount);
    assert.equal(result.passed, true, result.message);
    assert.equal(calls, 1, 'no fgw/* branch: one listing and nothing per item');
  }
  const [few, many] = [2, 12].map((itemCount) => countGitRuns(itemCount, { stranded: true }));
  assert.equal(few.calls, many.calls, 'one stranded branch costs the same however many delivered items have none');
  for (const { result } of [few, many]) {
    assert.equal(result.passed, false);
    assert.match(result.message, /item-0/);
  }
});

// ─── work-classification-vocabulary (tsk-6ax) ──────────────────────────────
// Scoped to OPEN items only (matches the item's own "no open item may carry
// risk/kind outside its domain's vocabulary" wording) — a resolved item's
// stale classification no longer feeds decompose.mjs's heavy-risk gate or
// priority-formula.mjs's risk discount, so flagging it would just be noise.
//
// `addWork` itself rejects an out-of-vocabulary risk/kind at the write door
// (validateWorkShape, untouched-field grandfathering does not apply to a
// brand-new item — every field is "touched"). A legacy-value fixture has to
// be constructed the same way test/state/backward-compat.test.mjs's own
// frozen fixtures are: a raw `work.add` event appended directly, bypassing
// the write door entirely — the exact shape a real pre-vocabulary log
// entry has.

test('work-classification-vocabulary passes on an empty store', () => {
  const dir = initRepo('checks-classification-empty-');
  const fgosDir = path.join(dir, '.fgos');
  initStore(fgosDir);

  const { passed, message } = checkById('work-classification-vocabulary').check(dir);
  assert.equal(passed, true);
  assert.match(message, /matches its domain's classification vocabulary/);
  fs.rmSync(dir, { recursive: true, force: true });
});

test('work-classification-vocabulary passes when every item is already in-vocabulary', () => {
  const dir = initRepo('checks-classification-clean-');
  const fgosDir = path.join(dir, '.fgos');
  initStore(fgosDir);
  addWork(fgosDir, { id: 'a', title: 'a', kind: 'feature', risk: 'light', verify: 'true', status: 'todo', deps: [], refs: [] });
  addWork(fgosDir, { id: 'b', title: 'b', kind: 'bug', risk: 'heavy', verify: 'true', status: 'doing', deps: [], refs: [] });

  const { passed } = checkById('work-classification-vocabulary').check(dir);
  assert.equal(passed, true);
  fs.rmSync(dir, { recursive: true, force: true });
});

test('work-classification-vocabulary fails and names an OPEN item carrying a stale risk value', () => {
  const dir = initRepo('checks-classification-bad-risk-');
  const fgosDir = path.join(dir, '.fgos');
  const logPath = path.join(fgosDir, 'events.jsonl');
  appendEvent(logPath, {
    type: 'work.add',
    payload: { id: 'stale-risk', title: 'stale-risk', kind: 'bug', status: 'todo', deps: [], risk: 'low', refs: [], verify: 'true' },
  });

  freezeLegacyWorkFixture(dir);
  const { passed, message } = checkById('work-classification-vocabulary').check(dir);
  assert.equal(passed, false);
  assert.match(message, /stale-risk/);
  assert.match(message, /risk: "low"/);
  assert.match(message, /fgos edit/);
  fs.rmSync(dir, { recursive: true, force: true });
});

test('work-classification-vocabulary fails and names an OPEN item carrying an out-of-vocabulary kind', () => {
  const dir = initRepo('checks-classification-bad-kind-');
  const fgosDir = path.join(dir, '.fgos');
  const logPath = path.join(fgosDir, 'events.jsonl');
  appendEvent(logPath, {
    type: 'work.add',
    payload: { id: 'stale-kind', title: 'stale-kind', kind: 'test', status: 'doing', deps: [], risk: 'light', refs: [], verify: 'true' },
  });

  freezeLegacyWorkFixture(dir);
  const { passed, message } = checkById('work-classification-vocabulary').check(dir);
  assert.equal(passed, false);
  assert.match(message, /stale-kind/);
  assert.match(message, /kind: "test"/);
  fs.rmSync(dir, { recursive: true, force: true });
});

test('work-classification-vocabulary passes despite a stale risk/kind on an already-resolved (done) item', () => {
  const dir = initRepo('checks-classification-resolved-');
  const fgosDir = path.join(dir, '.fgos');
  const logPath = path.join(fgosDir, 'events.jsonl');
  appendEvent(logPath, {
    type: 'work.add',
    payload: { id: 'old-done', title: 'old-done', kind: 'test', status: 'done', deps: [], risk: 'high', refs: [], verify: 'true' },
  });

  freezeLegacyWorkFixture(dir);
  const { passed, message } = checkById('work-classification-vocabulary').check(dir);
  assert.equal(passed, true, message);
  fs.rmSync(dir, { recursive: true, force: true });
});

test('work-classification-vocabulary lists every violating id, not just the first', () => {
  const dir = initRepo('checks-classification-multi-');
  const fgosDir = path.join(dir, '.fgos');
  const logPath = path.join(fgosDir, 'events.jsonl');
  appendEvent(logPath, {
    type: 'work.add',
    payload: { id: 'bad-one', title: 'bad-one', kind: 'bug', status: 'todo', deps: [], risk: 'medium', refs: [], verify: 'true' },
  });
  appendEvent(logPath, {
    type: 'work.add',
    payload: { id: 'bad-two', title: 'bad-two', kind: 'feat', status: 'todo', deps: [], risk: 'light', refs: [], verify: 'true' },
  });

  freezeLegacyWorkFixture(dir);
  const { passed, message } = checkById('work-classification-vocabulary').check(dir);
  assert.equal(passed, false);
  assert.match(message, /bad-one/);
  assert.match(message, /bad-two/);
  fs.rmSync(dir, { recursive: true, force: true });
});

// ─── work-step-vocabulary (tsk-64h) ───────────────────────────────────────
// The stage-axis sibling of work-classification-vocabulary above: an open
// item may sit at a stage its own domain no longer registers, and nothing
// surfaced that until now. Same OPEN-only scoping and the same raw
// `work.add` fixture technique, for the same reason — `validateWorkShape`
// refuses a retired stage at the write door, so a legacy-shaped item can
// only be constructed by appending the event directly.

test('work-step-vocabulary passes on an empty store', () => {
  const dir = initRepo('checks-stage-vocab-empty-');
  const fgosDir = path.join(dir, '.fgos');
  initStore(fgosDir);

  const { passed, message } = checkById('work-step-vocabulary').check(dir);
  assert.equal(passed, true);
  assert.match(message, /registered by its domain/);
  fs.rmSync(dir, { recursive: true, force: true });
});

test('work-step-vocabulary passes for an item whose stage was never written (lazy Execute default)', () => {
  const dir = initRepo('checks-stage-vocab-unset-');
  const fgosDir = path.join(dir, '.fgos');
  initStore(fgosDir);
  addWork(fgosDir, { id: 'a', title: 'a', kind: 'feature', risk: 'light', verify: 'true', status: 'todo', deps: [], refs: [] });

  const { passed, message } = checkById('work-step-vocabulary').check(dir);
  assert.equal(passed, true, message);
  fs.rmSync(dir, { recursive: true, force: true });
});

test('work-step-vocabulary passes when every open item sits at a stage its domain registers', () => {
  const dir = initRepo('checks-stage-vocab-clean-');
  const fgosDir = path.join(dir, '.fgos');
  const logPath = path.join(fgosDir, 'events.jsonl');
  appendEvent(logPath, {
    type: 'work.add',
    payload: { id: 'a', title: 'a', kind: 'feature', status: 'todo', deps: [], risk: 'light', refs: [], verify: 'true', workflowStep: 'planning' },
  });
  appendEvent(logPath, {
    type: 'work.add',
    payload: { id: 'b', title: 'b', kind: 'feature', status: 'doing', deps: [], risk: 'light', refs: [], verify: 'true', workflowStep: 'executing' },
  });

  freezeLegacyWorkFixture(dir);
  const { passed, message } = checkById('work-step-vocabulary').check(dir);
  assert.equal(passed, true, message);
  fs.rmSync(dir, { recursive: true, force: true });
});

test('work-step-vocabulary fails and names an OPEN item sitting at a stage its domain retired', () => {
  const dir = initRepo('checks-stage-vocab-retired-');
  const fgosDir = path.join(dir, '.fgos');
  const logPath = path.join(fgosDir, 'events.jsonl');
  appendEvent(logPath, {
    type: 'work.add',
    payload: { id: 'stranded', title: 'stranded', kind: 'feature', status: 'todo', deps: [], risk: 'light', refs: [], verify: 'true', workflowStep: 'clarify' },
  });

  freezeLegacyWorkFixture(dir);
  const { passed, message } = checkById('work-step-vocabulary').check(dir);
  assert.equal(passed, false);
  assert.match(message, /stranded/);
  assert.match(message, /step: "clarify"/);
  fs.rmSync(dir, { recursive: true, force: true });
});

test("work-step-vocabulary judges each item against its OWN domain's stages, not the default domain's", () => {
  const dir = initRepo('checks-stage-vocab-domain-');
  const fgosDir = path.join(dir, '.fgos');
  const logPath = path.join(fgosDir, 'events.jsonl');
  appendEvent(logPath, {
    type: 'work.add',
    payload: { id: 'triaged', title: 'triaged', kind: 'feature', status: 'todo', deps: [], risk: 'light', refs: [], verify: 'true', workflowStep: 'triage', domain: 'triage' },
  });
  appendEvent(logPath, {
    type: 'work.add',
    payload: { id: 'miscoded', title: 'miscoded', kind: 'feature', status: 'todo', deps: [], risk: 'light', refs: [], verify: 'true', workflowStep: 'triage' },
  });

  freezeLegacyWorkFixture(dir);
  const { passed, message } = checkById('work-step-vocabulary').check(dir);
  assert.equal(passed, false);
  assert.match(message, /miscoded/);
  assert.doesNotMatch(message, /triaged/);
  fs.rmSync(dir, { recursive: true, force: true });
});

test('work-step-vocabulary passes despite a retired stage on an already-resolved (done) item', () => {
  const dir = initRepo('checks-stage-vocab-resolved-');
  const fgosDir = path.join(dir, '.fgos');
  const logPath = path.join(fgosDir, 'events.jsonl');
  appendEvent(logPath, {
    type: 'work.add',
    payload: { id: 'old-done', title: 'old-done', kind: 'feature', status: 'done', deps: [], risk: 'light', refs: [], verify: 'true', workflowStep: 'clarify' },
  });

  freezeLegacyWorkFixture(dir);
  const { passed, message } = checkById('work-step-vocabulary').check(dir);
  assert.equal(passed, true, message);
  fs.rmSync(dir, { recursive: true, force: true });
});

test('work-step-vocabulary lists every violating id, not just the first', () => {
  const dir = initRepo('checks-stage-vocab-multi-');
  const fgosDir = path.join(dir, '.fgos');
  const logPath = path.join(fgosDir, 'events.jsonl');
  appendEvent(logPath, {
    type: 'work.add',
    payload: { id: 'bad-one', title: 'bad-one', kind: 'feature', status: 'todo', deps: [], risk: 'light', refs: [], verify: 'true', workflowStep: 'clarify' },
  });
  appendEvent(logPath, {
    type: 'work.add',
    payload: { id: 'bad-two', title: 'bad-two', kind: 'feature', status: 'awaiting-human', deps: [], risk: 'light', refs: [], verify: 'true', workflowStep: 'clarify' },
  });

  freezeLegacyWorkFixture(dir);
  const { passed, message } = checkById('work-step-vocabulary').check(dir);
  assert.equal(passed, false);
  assert.match(message, /bad-one/);
  assert.match(message, /bad-two/);
  fs.rmSync(dir, { recursive: true, force: true });
});

// ─── main-checkout-hook-wired (tsk-3w8): str65's main-checkout lock only ───
// guards commits when core.hooksPath actually points at .githooks — str88
// removed the automatic `prepare`-lifecycle wiring (pnpm 10+ blocks it for a
// git-hosted dependency), so this doctor check + fgos setup's own wiring
// (below) are the only paths left that keep it honest.

// ─── D1/D5: dead source lines are reported as a failed check ────────────────

