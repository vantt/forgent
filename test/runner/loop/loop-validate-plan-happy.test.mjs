import '../../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { listWork } from '../../../src/state/store.mjs';
import { resolveWorkerArtifactPath } from '../../../src/native/execution-door.mjs';
import { runOnce, noLog, seedItem, configFor, setup, writeValidatePlanHappyExecutor, setupValidatePlanFixture, validatePlanDispatches } from './loop-fixture.helper.mjs';
import { grantAsOwner } from '../../helpers/owner-and-agent-callers.mjs';
import { planGateSubject } from '../../../src/intake/plan.mjs';

// ---------------------------------------------------------------------------
// Cell 6.1: planning.validate-plan fake-executor happy path (composed runOnce).
// Fixtures reuse the :2736 cwd-selection template (task-spec stub in the temp
// repo, committed plan.md, seeded planning/todo item) plus the
// assignment-dispatch.test.mjs:83 fake-executor contract (a valid READY claim
// + substantive report written into the run dir parsed from the prompt).

function cell61RunDir(repoRoot) {
  const { assignmentsDir, asgnIds } = validatePlanDispatches(repoRoot);
  assert.equal(asgnIds.length, 1, 'exactly one validate-plan Assignment ran');
  return { assignmentsDir, asgnId: asgnIds[0], runDir: path.join(assignmentsDir, asgnIds[0], 'runs', '01') };
}

test('Cell 6.1 happy path: runOnce dispatches planning.validate-plan to a fake executor and stores a done/reported RunResult', async () => {
  const { repoRoot, dir, cfg, worktreeDir, id } = setupValidatePlanFixture();

  await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });

  const { runDir } = cell61RunDir(repoRoot);
  const result = JSON.parse(fs.readFileSync(path.join(runDir, 'result.json'), 'utf8'));
  assert.equal(result.workId, id);
  assert.equal(result.classification.execution.status, 'completed');
  assert.equal(result.classification.confidence.level, 'reported');

  // The Assignment never moves Work: plan.md here has no "## Split" section
  // at all, so planVerdictFromPlanMd (Cell P01.2, R3/G5) has no signal to
  // derive a verdict from and returns null -- resolvePlan's own 'runner'
  // fallback then conservatively no-ops, so the item is exactly where the
  // sweep found it.
  const item = listWork(dir).work[id];
  assert.equal(item.workflowStep, 'planning');
  assert.equal(item.status, 'todo');
});

test('Cell 6.1 happy path: driver consumes READY+reported and feeds the existing planning edge through engine verbs only', async () => {
  const { repoRoot, dir, cfg, worktreeDir, id } = setupValidatePlanFixture({ planModeLine: 'Mode: tiny\n' });
  const capture = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => capture.push(l) });

  // The driver consumed the READY verdict (canAdvanceEdge) and called the
  // existing planning edge (resolvePlan) — the plan.md tiny/small mode makes
  // the runner pass-through reachable in-test.
  const readyLine = capture.find((l) => l.includes('after READY validation'));
  assert.ok(readyLine, 'driver must consume the READY verdict and call the planning edge');
  assert.match(readyLine, /\(pass-through\)/);

  // Work stage/status changed only through engine verbs: resolvePlan's
  // moveStep advanced planning -> executing; the drain run's own claim and
  // settle (verify passed + committed work) then reached awaiting-approval.
  const item = listWork(dir).work[id];
  assert.equal(item.workflowStep, 'executing');
  assert.equal(item.status, 'awaiting-approval');

  // Ordering proves the driver, not the Assignment, moved Work: the
  // assignment-finished log precedes the verdict-consumption log.
  const finishedIdx = capture.findIndex((l) => l.includes('executed (confidence: reported, status: ok)'));
  assert.ok(finishedIdx !== -1, 'assignment finished with a reported RunResult');
  const consumedIdx = capture.findIndex((l) => l.includes('after READY validation'));
  assert.ok(consumedIdx > finishedIdx, 'Work moved only after the Assignment had settled, via resolvePlan');
});

test('Cell 6.1 happy path: run evidence is complete and the verdict artifact is a worker artifact, never a control-plane file', async () => {
  const { repoRoot, cfg, worktreeDir } = setupValidatePlanFixture();

  await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });

  const { asgnId, runDir } = cell61RunDir(repoRoot);
  const asgnDir = path.dirname(path.dirname(runDir));

  // Immutable assignment input lives at the assignment root; the run dir
  // carries the per-run evidence set.
  assert.ok(fs.existsSync(path.join(asgnDir, 'assignment.json')), 'assignment.json persisted at the assignment root');
  for (const f of ['run.json', 'result.json', 'evidence.json']) {
    assert.ok(fs.existsSync(path.join(runDir, f)), `runs/01 must contain ${f}`);
  }
  // The worker's own artifacts: a confined worker writes only its run's outbox.
  const claimPath = resolveWorkerArtifactPath(runDir, 'result-', '.json', 'result-1.json');
  assert.ok(fs.existsSync(claimPath), 'runs/01 must hold result-1.json');
  assert.ok(fs.existsSync(resolveWorkerArtifactPath(runDir, 'report-', '.md', 'report-1.md')), 'runs/01 must hold report-1.md');

  const evidence = JSON.parse(fs.readFileSync(path.join(runDir, 'evidence.json'), 'utf8'));
  assert.equal(evidence.operationMutability, 'read-only');
  assert.deepEqual(
    evidence.artifacts.map((a) => a.kind).sort(),
    ['agent-report', 'agent-result'],
    'evidence lists exactly the worker-produced artifacts',
  );

  // The verdict artifact (result-1.json) is worker output — none of the
  // runner's control-plane files are ever presented as worker artifacts.
  const controlPlane = ['assignment.json', 'run.json', 'result.json', 'evidence.json', 'stdout.log', 'stderr.log', 'exit.json', 'dispatch-plan.json'];
  for (const entry of evidence.artifacts) {
    assert.equal(
      controlPlane.includes(path.basename(entry.path)),
      false,
      `${entry.path} must never be presented as a worker artifact`,
    );
  }

  const claim = JSON.parse(fs.readFileSync(claimPath, 'utf8'));
  assert.equal(claim.verdict, 'READY');
  assert.match(asgnId, /^unit-run-[^/]+\/producer\/1$/);
});

// ---------------------------------------------------------------------------
// Cell P01.2 (R4/G5): the driver derives its plan verdict mechanically from
// plan.md's own committed "## Split" section (planVerdictFromPlanMd),
// independent of whatever the reviewer worker itself self-reported — real
// child specs in plan.md's own JSON block materialize through resolvePlan
// exactly like the interactive `fgos plan --verdict decompose --children`
// path, same D-ID-citation gate included.
// ---------------------------------------------------------------------------

/** Cell P01.2 fixture: like `setupValidatePlanFixture` but plan.md also
 * carries a real "## Locked decisions" table and a "## Split" section with
 * a real child-spec JSON block, so the Assignment/runner planning sweep has
 * a genuine split to derive from `plan.md` itself (never from the worker's
 * own self-reported verdict). */
function setupValidatePlanDecomposeFixture({ id, docsRef, children }) {
  const base = setup();
  const taskSpecDir = path.join(base.repoRoot, 'domains', 'coding', 'task-specs');
  fs.mkdirSync(taskSpecDir, { recursive: true });
  fs.writeFileSync(path.join(taskSpecDir, 'validate-plan.md'), '# validate-plan\n');
  fs.mkdirSync(path.join(base.repoRoot, 'src'), { recursive: true });
  fs.writeFileSync(path.join(base.repoRoot, 'src', 'index.mjs'), '// citation target\n');

  const planContent =
    `## Reality gate\n- Mode fit: PASS (src/index.mjs)\n- Repo fit: PASS (src/index.mjs)\n- Assumptions: PASS (src/index.mjs)\n- Smaller path: PASS (src/index.mjs)\n- Proof surface: PASS (src/index.mjs)\n- Impact-analysis posture: PASS (src/index.mjs)\n` +
    `## Feasibility matrix\n- medium risk: src/index.mjs\n` +
    `## Locked decisions\n\nD1: Perform step 1 per the locked format.\n\n` +
    `## Split\n\nTwo independently workable pieces.\n\n\`\`\`json\n${JSON.stringify(children, null, 2)}\n\`\`\`\n`;
  fs.mkdirSync(path.join(base.repoRoot, docsRef), { recursive: true });
  fs.writeFileSync(path.join(base.repoRoot, docsRef, 'plan.md'), planContent);
  execFileSync('git', ['add', docsRef, 'src'], { cwd: base.repoRoot });
  execFileSync('git', ['commit', '-q', '-m', 'add plan.md with split children and citation target'], { cwd: base.repoRoot });

  const executorScript = writeValidatePlanHappyExecutor(base.scriptDir);
  const cfg = configFor(executorScript);

  seedItem(base.dir, {
    id,
    workflowStep: 'planning',
    status: 'todo',
    domain: 'coding',
    workflow: 'feature',
    docsRef,
  });
  return { ...base, id, docsRef, cfg };
}

test('Cell P01.2: reviewer READY on an item whose plan.md declares split children materializes children through resolvePlan and moves the root to executing', async () => {
  const children = [
    { title: 'Subtask A', verify: 'node -e "process.exit(0)"', action: 'D1: implement part A per the locked format.', footprint: ['src/a.js'] },
    { title: 'Subtask B', verify: 'node -e "process.exit(0)"', action: 'D1: implement part B per the locked format.', footprint: ['src/b.js'] },
  ];
  const { repoRoot, dir, cfg, worktreeDir, id } = setupValidatePlanDecomposeFixture({
    id: 'p012-decomp-item',
    docsRef: 'docs/history/p012-decomp-item',
    children,
  });
  // The owner granted the split: writing children needs the plan gate's grant.
  grantAsOwner(repoRoot, planGateSubject(listWork(dir).work[id], children));

  const logs = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => logs.push(l) });

  assert.ok(logs.some((l) => l.includes('after READY validation') && l.includes('(decompose)')), 'the plan.md-derived decompose verdict must feed the planning edge');

  const view = listWork(dir);
  const root = view.work[id];
  assert.equal(root.workflowStep, 'executing');

  const created = Object.values(view.work).filter((w) => w.parent === id);
  assert.equal(created.length, 2);
  assert.deepEqual(
    created.map((w) => w.title).sort(),
    ['Subtask A', 'Subtask B'],
  );
  for (const child of created) {
    assert.equal(child.workflowStep, 'executing');
  }
});

test('Cell P01.2: a child spec without a cited D-ID in plan.md\'s own split JSON block is rejected on the Assignment/runner path too (same gate as the caller-verdict CLI path)', async () => {
  const children = [
    // No D-ID cited anywhere in this action -- normalizeChild (plan.mjs)
    // rejects the WHOLE verdict, same as `fgos plan --verdict decompose`.
    { title: 'Subtask A', verify: 'node -e "process.exit(0)"', action: 'implement part A, no decision cited.', footprint: ['src/a.js'] },
  ];
  const { repoRoot, dir, cfg, worktreeDir, id } = setupValidatePlanDecomposeFixture({
    id: 'p012-badchild-item',
    docsRef: 'docs/history/p012-badchild-item',
    children,
  });

  const logs = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => logs.push(l) });

  assert.ok(logs.some((l) => l.includes('after READY validation') && l.includes('(invalid)')), 'a child spec missing a real D-ID citation must resolve invalid, never silently accepted');

  const view = listWork(dir);
  const root = view.work[id];
  // rejected verdict: the root stays exactly where the sweep found it, and
  // no child is ever written.
  assert.equal(root.workflowStep, 'planning');
  assert.equal(root.status, 'todo');
  const created = Object.values(view.work).filter((w) => w.parent === id);
  assert.equal(created.length, 0);
});

