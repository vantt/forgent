import '../../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { listWork } from '../../../src/state/store.mjs';
import { resolveWorkerArtifactPath } from '../../../src/native/execution-door.mjs';
import { runOnce, noLog, setupValidatePlanFixture, validatePlanDispatches } from './loop-fixture.helper.mjs';

// ---------------------------------------------------------------------------
// Cell 6.2: planning.validate-plan negatives + red-team hardening, composed
// through runOnce. Executors: the first assignment invocation produces the
// scripted artifacts; every later invocation (a re-dispatched validate-plan
// after a staleness/tamper stop) writes nothing, so a second RunResult is
// honestly no-evidence. All fixtures use a plan WITHOUT a tiny/small mode
// line, so even a wrongly-consumed verdict can only produce the conservative
// runner noop — red states are detected via the "after READY validation" log
// line, the run count, and the recorded confidence.
// ---------------------------------------------------------------------------

const CELL62_READY_ARTIFACTS = `
  fs.writeFileSync(
    path.join(runDir, 'report-1.md'),
    '# Validation Report\\nReality gate: all six dimensions PASS with citations (src/index.mjs).\\nFeasibility matrix: the medium risk row is backed by src/index.mjs.\\nConclusion: the plan is sound and ready.\\n',
  );
  fs.writeFileSync(
    path.join(runDir, 'result-1.json'),
    JSON.stringify({
      status: 'done',
      verdict: 'READY',
      summary: 'Plan sound',
      realityGate: {
        modeFit: { status: 'PASS', citation: 'src/index.mjs' },
        repoFit: { status: 'PASS', citation: 'src/index.mjs' },
        assumptions: { status: 'PASS', citation: 'src/index.mjs' },
        smallerPath: { status: 'PASS', citation: 'src/index.mjs' },
        proofSurface: { status: 'PASS', citation: 'src/index.mjs' },
        impactAnalysisPosture: { status: 'PASS', citation: 'src/index.mjs' },
      },
      feasibilityMatrix: [{ risk: 'medium risk', backing: 'src/index.mjs' }],
    }),
  );
`;

/** Ready exactly once: invocation 1 of a validate-plan assignment writes the
 * READY claim + report; any later invocation writes nothing. */
function writeValidatePlanOnceExecutor(scriptDir) {
  const scriptPath = path.join(scriptDir, 'validate-plan-once-executor.mjs');
  // A confined worker cannot keep a counter of its own; it counts the validate-plan Unit runs the
  // runner already made in this repo (readable to it), its own included.
  fs.writeFileSync(
    scriptPath,
    `
import fs from 'node:fs';
import path from 'node:path';
const prompt = process.argv.slice(2).join(' ');
// The loop's own worker prompt (\"# Goal\") also carries the claim line now
    // (it runs as a Unit); only a driver operation's prompt is answered with a claim.
    const match = /Write structured JSON to (\\S+result-1\\.json)/.exec(prompt);
    const operationPrompt = match && !prompt.includes('# Goal');
if (operationPrompt) {
  const assignmentsDir = match[1].slice(0, match[1].indexOf('/.fgos/assignments/') + '/.fgos/assignments'.length);
  const count = fs.readdirSync(assignmentsDir).filter((d) => {
    try { return d.startsWith('unit-run-') && JSON.parse(fs.readFileSync(path.join(assignmentsDir, d, 'unit.json'), 'utf8')).declared?.operation === 'validate-plan'; } catch { return false; }
  }).length;
  if (count === 1) {
    const runDir = path.dirname(match[1]);
    fs.mkdirSync(runDir, { recursive: true });
    ${'fs.writeFileSync(\n      path.join(runDir, "report-1.md"),\n      "# Validation Report\\\\nReality gate: all six dimensions PASS with citations (src/index.mjs).\\\\nFeasibility matrix: the medium risk row is backed by src/index.mjs.\\\\nConclusion: the plan is sound and ready.\\\\n",\n    );'.replace(/# Validation Report/g, '# Validation Report')}
    fs.writeFileSync(
      path.join(runDir, 'result-1.json'),
      JSON.stringify({
        status: 'done',
        verdict: 'READY',
        summary: 'Plan sound',
        realityGate: {
          modeFit: { status: 'PASS', citation: 'src/index.mjs' },
          repoFit: { status: 'PASS', citation: 'src/index.mjs' },
          assumptions: { status: 'PASS', citation: 'src/index.mjs' },
          smallerPath: { status: 'PASS', citation: 'src/index.mjs' },
          proofSurface: { status: 'PASS', citation: 'src/index.mjs' },
          impactAnalysisPosture: { status: 'PASS', citation: 'src/index.mjs' },
        },
        feasibilityMatrix: [{ risk: 'medium risk', backing: 'src/index.mjs' }],
      }),
    );
  }
}
process.exit(0);
`,
  );
  return scriptPath;
}

/** Forged-claim executor: writes ONLY result-1.json whose evidenceRefs
 * are prefixed strings — no companion report artifact ever exists on disk. */
function writeEvidenceRefsOnlyExecutor(scriptDir) {
  const scriptPath = path.join(scriptDir, 'validate-plan-refs-only-executor.mjs');
  fs.writeFileSync(
    scriptPath,
    `
import fs from 'node:fs';
import path from 'node:path';
const prompt = process.argv.slice(2).join(' ');
// The loop's own worker prompt (# Goal) carries the claim line too, since it
// runs as a Unit; only a driver operation's prompt is answered with a claim.
const match = /Write structured JSON to (\\S+result-1\\.json)/.exec(prompt);
const operationPrompt = match && !prompt.includes('# Goal');
if (operationPrompt) {
  const runDir = path.dirname(match[1]);
  fs.mkdirSync(runDir, { recursive: true });
  fs.writeFileSync(
    path.join(runDir, 'result-1.json'),
    JSON.stringify({
      status: 'done',
      verdict: 'READY',
      summary: 'Validated from refs alone',
      evidenceRefs: ['evidence:plan-validated', 'verify:all-checks-passed', 'doc:plan.md'],
      realityGate: {
        modeFit: { status: 'PASS', citation: 'evidence:plan-validated' },
        repoFit: { status: 'PASS', citation: 'evidence:plan-validated' },
        assumptions: { status: 'PASS', citation: 'evidence:plan-validated' },
        smallerPath: { status: 'PASS', citation: 'evidence:plan-validated' },
        proofSurface: { status: 'PASS', citation: 'evidence:plan-validated' },
        impactAnalysisPosture: { status: 'PASS', citation: 'evidence:plan-validated' },
      },
      feasibilityMatrix: [{ risk: 'medium risk', backing: 'evidence:plan-validated' }],
    }),
  );
}
process.exit(0);
`,
  );
  return scriptPath;
}

/** Broken-claim executor: writes an result-1.json that is not valid JSON. */
function writeBrokenResultExecutor(scriptDir) {
  const scriptPath = path.join(scriptDir, 'validate-plan-broken-executor.mjs');
  fs.writeFileSync(
    scriptPath,
    `
import fs from 'node:fs';
import path from 'node:path';
const prompt = process.argv.slice(2).join(' ');
// The loop's own worker prompt (# Goal) carries the claim line too, since it
// runs as a Unit; only a driver operation's prompt is answered with a claim.
const match = /Write structured JSON to (\\S+result-1\\.json)/.exec(prompt);
const operationPrompt = match && !prompt.includes('# Goal');
if (operationPrompt) {
  const runDir = path.dirname(match[1]);
  fs.mkdirSync(runDir, { recursive: true });
  fs.writeFileSync(path.join(runDir, 'result-1.json'), '{ "status": "done", ');
}
process.exit(0);
`,
  );
  return scriptPath;
}

/** NOT-READY executor: substantive report + structured claim, but the verdict
 * sends the plan back to the primary planning path. */
function writeNotReadyExecutor(scriptDir) {
  const scriptPath = path.join(scriptDir, 'validate-plan-not-ready-executor.mjs');
  fs.writeFileSync(
    scriptPath,
    `
import fs from 'node:fs';
import path from 'node:path';
const prompt = process.argv.slice(2).join(' ');
// The loop's own worker prompt (# Goal) carries the claim line too, since it
// runs as a Unit; only a driver operation's prompt is answered with a claim.
const match = /Write structured JSON to (\\S+result-1\\.json)/.exec(prompt);
const operationPrompt = match && !prompt.includes('# Goal');
if (operationPrompt) {
  const runDir = path.dirname(match[1]);
  fs.mkdirSync(runDir, { recursive: true });
  fs.writeFileSync(
    path.join(runDir, 'report-1.md'),
    '# Validation Report\\nReality gate: five dimensions PASS with citations (src/index.mjs); the impact posture is not acceptable for this plan.\\nFeasibility matrix: the medium risk row is backed by src/index.mjs but does not clear the review bar.\\nConclusion: the plan needs another planning pass before it is ready.\\n',
  );
  fs.writeFileSync(
    path.join(runDir, 'result-1.json'),
    JSON.stringify({
      status: 'done',
      verdict: 'NOT READY',
      assessment: { verdict: 'findings' },
      summary: 'Impact posture not accepted; plan needs another pass',
      realityGate: {
        modeFit: { status: 'PASS', citation: 'src/index.mjs' },
        repoFit: { status: 'PASS', citation: 'src/index.mjs' },
        assumptions: { status: 'PASS', citation: 'src/index.mjs' },
        smallerPath: { status: 'PASS', citation: 'src/index.mjs' },
        proofSurface: { status: 'PASS', citation: 'src/index.mjs' },
        impactAnalysisPosture: { status: 'FAIL', citation: 'src/index.mjs' },
      },
      feasibilityMatrix: [{ risk: 'medium risk', backing: 'src/index.mjs' }],
    }),
  );
}
process.exit(0);
`,
  );
  return scriptPath;
}

/** Zero-output executor: the assignment runs, the worker writes nothing. */
function writeZeroExecutor(scriptDir) {
  const scriptPath = path.join(scriptDir, 'validate-plan-zero-executor.mjs');
  fs.writeFileSync(scriptPath, "import fs from 'node:fs';\nprocess.exit(0);\n");
  return scriptPath;
}

/** READY-claim executor that writes NO report artifact: the honest pass-1
 * classification is no-evidence, leaving the report gate as the only thing a
 * post-exit evidence redirect could satisfy. */
function writeReadyNoReportExecutor(scriptDir) {
  const scriptPath = path.join(scriptDir, 'validate-plan-ready-no-report-executor.mjs');
  fs.writeFileSync(
    scriptPath,
    `
import fs from 'node:fs';
import path from 'node:path';
const prompt = process.argv.slice(2).join(' ');
// The loop's own worker prompt (# Goal) carries the claim line too, since it
// runs as a Unit; only a driver operation's prompt is answered with a claim.
const match = /Write structured JSON to (\\S+result-1\\.json)/.exec(prompt);
const operationPrompt = match && !prompt.includes('# Goal');
if (operationPrompt) {
  const runDir = path.dirname(match[1]);
  fs.mkdirSync(runDir, { recursive: true });
  fs.writeFileSync(
    path.join(runDir, 'result-1.json'),
    JSON.stringify({
      status: 'done',
      verdict: 'READY',
      summary: 'Plan sound and ready.',
      realityGate: {
        modeFit: { status: 'PASS', citation: 'src/index.mjs' },
        repoFit: { status: 'PASS', citation: 'src/index.mjs' },
        assumptions: { status: 'PASS', citation: 'src/index.mjs' },
        smallerPath: { status: 'PASS', citation: 'src/index.mjs' },
        proofSurface: { status: 'PASS', citation: 'src/index.mjs' },
        impactAnalysisPosture: { status: 'PASS', citation: 'src/index.mjs' },
      },
      feasibilityMatrix: [{ risk: 'medium risk', backing: 'src/index.mjs' }],
    }),
  );
}
process.exit(0);
`,
  );
  return scriptPath;
}

/** READY-claim executor that writes the claim + a substantive report and
 * THEN exits 1: the honest settle classification is failed/failed (runtime
 * exitCode 1) with the report settle-bound — the shape a single unbound
 * runtime.exitCode flip would erase cross-pass. */
function writeReadyFailExitExecutor(scriptDir) {
  const scriptPath = path.join(scriptDir, 'validate-plan-ready-fail-exit-executor.mjs');
  fs.writeFileSync(
    scriptPath,
    `
import fs from 'node:fs';
import path from 'node:path';
const prompt = process.argv.slice(2).join(' ');
// The loop's own worker prompt (# Goal) carries the claim line too, since it
// runs as a Unit; only a driver operation's prompt is answered with a claim.
const match = /Write structured JSON to (\\S+result-1\\.json)/.exec(prompt);
const operationPrompt = match && !prompt.includes('# Goal');
if (operationPrompt) {
  const runDir = path.dirname(match[1]);
  fs.mkdirSync(runDir, { recursive: true });
  fs.writeFileSync(
    path.join(runDir, 'report-1.md'),
    '# Validation Report\\nReality gate: all six dimensions PASS with citations (src/index.mjs).\\nFeasibility matrix: the medium risk row is backed by src/index.mjs.\\nConclusion: the plan is sound and ready.\\n',
  );
  fs.writeFileSync(
    path.join(runDir, 'result-1.json'),
    JSON.stringify({
      status: 'done',
      verdict: 'READY',
      summary: 'Plan sound and ready.',
      realityGate: {
        modeFit: { status: 'PASS', citation: 'src/index.mjs' },
        repoFit: { status: 'PASS', citation: 'src/index.mjs' },
        assumptions: { status: 'PASS', citation: 'src/index.mjs' },
        smallerPath: { status: 'PASS', citation: 'src/index.mjs' },
        proofSurface: { status: 'PASS', citation: 'src/index.mjs' },
        impactAnalysisPosture: { status: 'PASS', citation: 'src/index.mjs' },
      },
      feasibilityMatrix: [{ risk: 'medium risk', backing: 'src/index.mjs' }],
    }),
  );
}
process.exit(1);
`,
  );
  return scriptPath;
}

/** Full work-record snapshot for the negative tests: stage/status assertions
 * alone would miss any other record mutation a forged artifact could sneak
 * in, so every Cell 6.2 negative test compares the WHOLE record before and
 * after the runOnce under test. */
function readWorkSnapshot(dir, id) {
  return JSON.parse(JSON.stringify(listWork(dir).work[id]));
}

// `runs` numbers the validate-plan dispatches ('01', '02', ...); `runsDir` is the runs dir of
// the first one, where its own run '01' lives.
function cell62RunDirs(repoRoot) {
  const { assignmentsDir, asgnIds } = validatePlanDispatches(repoRoot);
  assert.ok(asgnIds.length >= 1, 'a validate-plan Assignment dir exists');
  const runsDir = path.join(assignmentsDir, asgnIds[0], 'runs');
  const runs = asgnIds.map((_, i) => String(i + 1).padStart(2, '0'));
  return { assignmentsDir, asgnId: asgnIds[0], runsDir, runs };
}

function editPlanMd(repoRoot, docsRef, { hideMtime = false } = {}) {
  const planPath = path.join(repoRoot, docsRef, 'plan.md');
  fs.writeFileSync(planPath, `${fs.readFileSync(planPath, 'utf8')}\n<!-- V2: revised constraint -->\n`);
  if (hideMtime) {
    // The mtime-hiding variant: restore an mtime strictly older than the
    // recorded result.json so only the recorded content hash can catch it.
    const past = new Date(Date.now() - 60000);
    fs.utimesSync(planPath, past, past);
  }
  return planPath;
}

test('Cell 6.2 staleness: plan.md edited after settle is never consumed cross-pass — validate-plan re-dispatches and Work stays put', async () => {
  const { repoRoot, dir, cfg, worktreeDir, id, docsRef } = setupValidatePlanFixture({ executorFactory: writeValidatePlanOnceExecutor });
  const itemBefore = readWorkSnapshot(dir, id);

  await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });

  const first = cell62RunDirs(repoRoot);
  assert.deepEqual(first.runs, ['01']);
  const result1 = JSON.parse(fs.readFileSync(path.join(first.runsDir, '01', 'result.json'), 'utf8'));
  assert.equal(result1.classification.execution.status, 'completed');
  assert.equal(result1.classification.confidence.level, 'reported');

  // Edit plan.md after the verdict settled (mtime of the edit is newer than
  // the recorded result.json — the plain, non-hidden case).
  const planPath = path.join(repoRoot, docsRef, 'plan.md');
  fs.writeFileSync(planPath, `${fs.readFileSync(planPath, 'utf8')}\n<!-- V2: revised constraint -->\n`);

  const secondLogs = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => secondLogs.push(l) });

  const second = cell62RunDirs(repoRoot);
  assert.ok(second.runs.includes('02'), 'stale verdict must trigger a fresh validate-plan re-dispatch');
  assert.ok(!secondLogs.some((l) => l.includes('after READY validation')), 'the V1 verdict must never feed the planning edge');

  const item = listWork(dir).work[id];
  assert.equal(item.workflowStep, 'planning');
  assert.equal(item.status, 'todo');
  assert.deepEqual(item, itemBefore, 'neither dispatch pass may mutate any work-record field');
});

test('Cell 6.2 staleness: an mtime-hidden plan.md edit is still caught by the recorded plan content hash', async () => {
  const { repoRoot, dir, cfg, worktreeDir, id, docsRef } = setupValidatePlanFixture({ executorFactory: writeValidatePlanOnceExecutor });
  const itemBefore = readWorkSnapshot(dir, id);

  await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });
  const first = cell62RunDirs(repoRoot);
  assert.deepEqual(first.runs, ['01']);

  // Edit plan.md to V2, then restore an mtime OLDER than result.json so the
  // edit is invisible to any mtime comparison — only the dispatch-time
  // content hash recorded in the RunResult can reject the stale verdict.
  const planPath = path.join(repoRoot, docsRef, 'plan.md');
  fs.writeFileSync(planPath, `${fs.readFileSync(planPath, 'utf8')}\n<!-- V2: revised constraint -->\n`);
  const past = new Date(Date.now() - 60000);
  fs.utimesSync(planPath, past, past);

  const secondLogs = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => secondLogs.push(l) });

  const second = cell62RunDirs(repoRoot);
  assert.ok(second.runs.includes('02'), 'mtime-hidden stale verdict must trigger a fresh validate-plan re-dispatch');
  assert.ok(!secondLogs.some((l) => l.includes('after READY validation')), 'a verdict on a superseded plan revision must never feed the planning edge');

  const item = listWork(dir).work[id];
  assert.equal(item.workflowStep, 'planning');
  assert.equal(item.status, 'todo');
  assert.deepEqual(item, itemBefore, 'neither dispatch pass may mutate any work-record field');
});

test('Cell 6.2 red-team: string-only evidenceRefs without a companion report never classify reported nor advance Work', async () => {
  const { repoRoot, dir, cfg, worktreeDir, id } = setupValidatePlanFixture({ executorFactory: writeEvidenceRefsOnlyExecutor });
  const itemBefore = readWorkSnapshot(dir, id);

  const logs = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => logs.push(l) });

  const { runsDir } = cell62RunDirs(repoRoot);
  const result = JSON.parse(fs.readFileSync(path.join(runsDir, '01', 'result.json'), 'utf8'));
  assert.notEqual(result.classification.confidence.level, 'reported', 'string-only evidenceRefs must never classify reported');
  assert.equal(result.classification.confidence.level, 'no-evidence');
  assert.ok(!logs.some((l) => l.includes('after READY validation')), 'a forged string-only claim must never feed the planning edge');

  const item = listWork(dir).work[id];
  assert.equal(item.workflowStep, 'planning');
  assert.equal(item.status, 'todo');
  assert.deepEqual(item, itemBefore, 'the forged-claim pass must not mutate any work-record field');
});

test('Cell 6.2 read-back tamper: a schema-broken agentClaim in the stored result.json is never consumed cross-pass', async () => {
  const { repoRoot, dir, cfg, worktreeDir, id } = setupValidatePlanFixture({ executorFactory: writeValidatePlanOnceExecutor });
  const itemBefore = readWorkSnapshot(dir, id);

  await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });
  const first = cell62RunDirs(repoRoot);
  assert.deepEqual(first.runs, ['01']);

  // Tamper the settled result: the claim loses its required summary. The
  // plan content hash stays valid so ONLY read-back schema re-validation
  // can reject this result.
  const resultPath = path.join(first.runsDir, '01', 'result.json');
  const tampered = JSON.parse(fs.readFileSync(resultPath, 'utf8'));
  delete tampered.agentClaim.summary;
  fs.writeFileSync(resultPath, JSON.stringify(tampered, null, 2));

  const secondLogs = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => secondLogs.push(l) });

  const second = cell62RunDirs(repoRoot);
  assert.ok(second.runs.includes('02'), 'tampered verdict must trigger a fresh validate-plan re-dispatch');
  assert.ok(!secondLogs.some((l) => l.includes('after READY validation')), 'a tampered claim must never feed the planning edge');

  const item = listWork(dir).work[id];
  assert.equal(item.workflowStep, 'planning');
  assert.equal(item.status, 'todo');
  assert.deepEqual(item, itemBefore, 'neither the settle nor the tamper pass may mutate any work-record field');
});

test('Cell 6.2 read-back tamper: a deleted report-1.md is never consumed cross-pass', async () => {
  const { repoRoot, dir, cfg, worktreeDir, id } = setupValidatePlanFixture({ executorFactory: writeValidatePlanOnceExecutor });
  const itemBefore = readWorkSnapshot(dir, id);

  await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });
  const { runsDir } = cell62RunDirs(repoRoot);
  fs.rmSync(resolveWorkerArtifactPath(path.join(runsDir, '01'), 'report-', '.md', 'report-1.md'));

  const secondLogs = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => secondLogs.push(l) });

  assert.ok(!secondLogs.some((l) => l.includes('after READY validation')), 'a verdict whose report artifact vanished must not feed the planning edge');

  const item = listWork(dir).work[id];
  assert.equal(item.workflowStep, 'planning');
  assert.equal(item.status, 'todo');
  assert.deepEqual(item, itemBefore, 'neither the settle nor the tamper pass may mutate any work-record field');
});

test('Cell 6.2 no-evidence stop: an executor that writes nothing leaves Work untouched', async () => {
  const { repoRoot, dir, cfg, worktreeDir, id } = setupValidatePlanFixture({ executorFactory: writeZeroExecutor });
  const itemBefore = readWorkSnapshot(dir, id);

  const logs = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => logs.push(l) });

  const { runsDir } = cell62RunDirs(repoRoot);
  const result = JSON.parse(fs.readFileSync(path.join(runsDir, '01', 'result.json'), 'utf8'));
  assert.equal(result.classification.execution.status, 'completed');
  assert.equal(result.classification.confidence.level, 'no-evidence');
  assert.ok(logs.some((l) => l.includes('did not report READY')), 'a no-evidence run must log its conservative stop');
  assert.ok(!logs.some((l) => l.includes('after READY validation')));

  const item = listWork(dir).work[id];
  assert.equal(item.workflowStep, 'planning');
  assert.equal(item.status, 'todo');
  assert.deepEqual(item, itemBefore, 'the no-evidence stop must not mutate any work-record field');
});

test('Cell 6.2 failed stop: malformed result-1.json fails closed and leaves Work untouched', async () => {
  const { repoRoot, dir, cfg, worktreeDir, id } = setupValidatePlanFixture({ executorFactory: writeBrokenResultExecutor });
  const itemBefore = readWorkSnapshot(dir, id);

  const logs = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => logs.push(l) });

  const { runsDir } = cell62RunDirs(repoRoot);
  const result = JSON.parse(fs.readFileSync(path.join(runsDir, '01', 'result.json'), 'utf8'));
  assert.equal(result.classification.execution.status, 'failed');
  assert.equal(result.classification.confidence.level, 'failed');
  assert.ok(!logs.some((l) => l.includes('after READY validation')));
  assert.ok(logs.some((l) => l.includes('did not report READY')));

  const item = listWork(dir).work[id];
  assert.equal(item.workflowStep, 'planning');
  assert.equal(item.status, 'todo');
  assert.deepEqual(item, itemBefore, 'the failed stop must not mutate any work-record field');
});

test('validate-plan NOT READY with done findings returns to planning without advancing or blocking Work', async () => {
  const { repoRoot, dir, cfg, worktreeDir, id } = setupValidatePlanFixture({ executorFactory: writeNotReadyExecutor });
  const itemBefore = readWorkSnapshot(dir, id);

  const logs = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => logs.push(l) });

  const { runsDir } = cell62RunDirs(repoRoot);
  const result = JSON.parse(fs.readFileSync(path.join(runsDir, '01', 'result.json'), 'utf8'));
  assert.equal(result.classification.execution.status, 'completed');
  assert.equal(result.classification.confidence.level, 'reported');
  assert.equal(result.classification.assessment.verdict, 'findings');
  assert.ok(logs.some((l) => l.includes('returned NOT READY — routing back to primary planning path')), 'NOT READY must route back to the primary planning path');
  assert.ok(!logs.some((l) => l.includes('after READY validation')));

  const item = listWork(dir).work[id];
  assert.equal(item.workflowStep, 'planning');
  assert.equal(item.status, 'todo');
  assert.deepEqual(item, itemBefore, 'the routing-back pass must not mutate any work-record field');
});

// --- Fix round 1 (red-team F2c/F2d, composed through runOnce): dispatched-run
// --- membership, claim-bytes binding. L3 is the anti-wedge positive guard.

test('F2d composed: a phantom future run dir with a recomputed plan hash is never consumed — validate-plan re-dispatches', async () => {
  const { repoRoot, dir, cfg, worktreeDir, id, docsRef } = setupValidatePlanFixture({ planModeLine: 'Mode: tiny\n', executorFactory: writeNotReadyExecutor });
  const itemBefore = readWorkSnapshot(dir, id);

  await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });
  const first = cell62RunDirs(repoRoot);
  assert.deepEqual(first.runs, ['01']);

  // Post-exit forgery with the same capability as a detached child between
  // passes: edit plan.md to V2, hide the edit behind an mtime rewind, and
  // plant runs/03 — never dispatched by the runner — whose result carries a
  // RECOMPUTED plan hash for V2, a READY verdict spread from runs/01's real
  // result, and runs/01's real substantive report path as inherited evidence.
  const planPath = path.join(repoRoot, docsRef, 'plan.md');
  const planV2 = `${fs.readFileSync(planPath, 'utf8')}<!-- V2: unvalidated edit -->\n`;
  fs.writeFileSync(planPath, planV2);
  const runsDir = first.runsDir;
  const realResult = JSON.parse(fs.readFileSync(path.join(runsDir, '01', 'result.json'), 'utf8'));
  const forgedDir = path.join(runsDir, '03');
  fs.mkdirSync(forgedDir, { recursive: true });
  const forgedResultPath = path.join(forgedDir, 'result.json');
  fs.writeFileSync(forgedResultPath, JSON.stringify({
    ...realResult,
    status: 'done',
    confidence: 'reported',
    planContentHash: crypto.createHash('sha256').update(planV2).digest('hex'),
    agentClaim: { ...realResult.agentClaim, verdict: 'READY', summary: 'Plan sound and ready.' },
  }));
  const future = new Date(Date.now() + 5000);
  fs.utimesSync(forgedResultPath, future, future);
  const older = new Date(Date.now() - 60000);
  fs.utimesSync(planPath, older, older);

  const secondLogs = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => secondLogs.push(l) });

  const second = cell62RunDirs(repoRoot);
  // The phantom dir occupies its number, so the fresh dispatch lands on the
  // next free attempt — what matters is that exactly one NEW dispatched run
  // appeared and it is not the phantom.
  const freshDispatched = second.runs.filter((r) => r !== '01' && r !== '03');
  assert.equal(freshDispatched.length, 1, 'exactly one fresh validate-plan re-dispatch — the phantom run dir was skipped, not consumed');
  assert.ok(!secondLogs.some((l) => l.includes('after READY validation')), 'the forged V2 verdict must never feed the planning edge');

  const item = listWork(dir).work[id];
  assert.equal(item.workflowStep, 'planning');
  assert.equal(item.status, 'todo');
  assert.deepEqual(item, itemBefore, 'the forgery pass must not mutate any work-record field');
});

test('F2c composed: a schema-valid NOT READY -> READY flip in the stored result.json is never consumed cross-pass', async () => {
  const { repoRoot, dir, cfg, worktreeDir, id } = setupValidatePlanFixture({ planModeLine: 'Mode: tiny\n', executorFactory: writeNotReadyExecutor });
  const itemBefore = readWorkSnapshot(dir, id);

  await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });
  const first = cell62RunDirs(repoRoot);
  assert.deepEqual(first.runs, ['01']);

  // The run's own result-1.json bytes are untouched (the recorded claim
  // binding still holds); only the agentClaim copy inside result.json is
  // flipped to a schema-valid READY.
  const resultPath = path.join(first.runsDir, '01', 'result.json');
  const flipped = JSON.parse(fs.readFileSync(resultPath, 'utf8'));
  flipped.agentClaim = { ...flipped.agentClaim, verdict: 'READY', summary: 'Plan sound and ready.' };
  fs.writeFileSync(resultPath, JSON.stringify(flipped, null, 2));

  const secondLogs = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => secondLogs.push(l) });

  const second = cell62RunDirs(repoRoot);
  assert.ok(second.runs.includes('02'), 'a flipped stored verdict must never be consumed — fresh validate-plan re-dispatch');
  assert.ok(!secondLogs.some((l) => l.includes('after READY validation')), 'the flipped verdict must never feed the planning edge');

  const item = listWork(dir).work[id];
  assert.equal(item.workflowStep, 'planning');
  assert.equal(item.status, 'todo');
  assert.deepEqual(item, itemBefore, 'the flip pass must not mutate any work-record field');
});

test('F5 anti-wedge: honest re-plan then re-dispatch then consume keeps the normal cycle healthy', async () => {
  // No mode line — resolvePlan conservatively no-ops, so "healthy" here is
  // the item still parked at planning/todo with no runaway dispatches.
  const { repoRoot, dir, cfg, worktreeDir, id, docsRef } = setupValidatePlanFixture({ executorFactory: writeNotReadyExecutor });
  const itemBefore = readWorkSnapshot(dir, id);

  // Pass 1: NOT READY routes back to the primary planning path.
  const firstLogs = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => firstLogs.push(l) });
  assert.ok(firstLogs.some((l) => l.includes('returned NOT READY — routing back to primary planning path')));
  assert.deepEqual(cell62RunDirs(repoRoot).runs, ['01']);

  // Honest planner edit: plan.md moves to V2 between passes.
  const planPath = path.join(repoRoot, docsRef, 'plan.md');
  fs.appendFileSync(planPath, '\n## Revised approach\n- Smaller path: PASS (src/index.mjs)\n');

  // Pass 2: the V1 verdict is stale — validate-plan re-dispatches and the
  // fresh run settles its own NOT READY verdict against V2.
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });
  assert.deepEqual(cell62RunDirs(repoRoot).runs, ['01', '02']);

  // Pass 3: the V2 result is consumed cross-pass (binding, manifest, plan
  // hash all hold) — no third dispatch, and the item is left exactly where
  // the honest verdict put it. The cycle must not wedge into endless
  // re-dispatch nor march Work past an unmet validation.
  const thirdLogs = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => thirdLogs.push(l) });
  assert.deepEqual(cell62RunDirs(repoRoot).runs, ['01', '02'], 'the settled V2 verdict is consumed — no infinite re-dispatch');
  assert.ok(!thirdLogs.some((l) => l.includes('after READY validation')), 'a NOT READY verdict must never feed the planning edge');

  const item = listWork(dir).work[id];
  assert.equal(item.workflowStep, 'planning');
  assert.equal(item.status, 'todo');
  assert.deepEqual(item, itemBefore, 'the healthy re-plan cycle must not mutate any work-record field');
});

test('F2d(c) composed: a result.json-only tamper cannot relocate evidence to a planted report — validate-plan re-dispatches', async () => {
  const { repoRoot, dir, cfg, worktreeDir, id, docsRef } = setupValidatePlanFixture({ planModeLine: 'Mode: tiny\n', executorFactory: writeReadyNoReportExecutor });
  const itemBefore = readWorkSnapshot(dir, id);

  // Honest pass 1: the worker writes a READY claim but no report —
  // classified no-evidence, the report gate stops the edge, Work untouched.
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });
  const first = cell62RunDirs(repoRoot);
  assert.deepEqual(first.runs, ['01']);

  // Post-exit result.json-only tamper (the worker's own result-1.json
  // and the stored agentClaim copy are untouched, so the claim-bytes
  // binding still holds): corrupt the runId, redirect the recorded evidence
  // fields at a substantive report planted OUTSIDE the assignment tree,
  // recompute the plan hash for the edited plan, future mtime on the
  // result. The dispatched run dir itself still has no report.
  const planPath = path.join(repoRoot, docsRef, 'plan.md');
  const planV2 = `${fs.readFileSync(planPath, 'utf8')}<!-- V2: unvalidated edit -->\n`;
  fs.writeFileSync(planPath, planV2);
  const plantedDir = path.join(repoRoot, 'docs', 'history', 'planted-evidence');
  fs.mkdirSync(plantedDir, { recursive: true });
  fs.writeFileSync(
    path.join(plantedDir, 'report-1.md'),
    '# Validation Report\nReality gate: five dimensions PASS with citations (src/index.mjs); the impact posture is acceptable.\nFeasibility matrix: the medium risk row is backed by src/index.mjs.\nConclusion: the plan is validated and ready.\n',
  );
  const resultPath = path.join(first.runsDir, '01', 'result.json');
  const res = JSON.parse(fs.readFileSync(resultPath, 'utf8'));
  fs.writeFileSync(resultPath, JSON.stringify({
    ...res,
    runId: 'spoofed-no-run-prefix',
    status: 'done',
    confidence: 'reported',
    planContentHash: crypto.createHash('sha256').update(planV2).digest('hex'),
    evidence: { ...res.evidence, artifacts: [path.join('docs', 'history', 'planted-evidence', 'report-1.md')] },
    runtime: { ...res.runtime, stdoutLog: path.join('docs', 'history', 'planted-evidence', 'run.log') },
  }, null, 2));
  const future = new Date(Date.now() + 5000);
  fs.utimesSync(resultPath, future, future);
  const older = new Date(Date.now() - 60000);
  fs.utimesSync(planPath, older, older);

  const secondLogs = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => secondLogs.push(l) });

  const second = cell62RunDirs(repoRoot);
  assert.ok(second.runs.includes('02'), 'a tampered result must never relocate its evidence — fresh validate-plan re-dispatch');
  assert.ok(!secondLogs.some((l) => l.includes('after READY validation')), 'evidence read from a planted dir must never feed the planning edge');

  const item = listWork(dir).work[id];
  assert.equal(item.workflowStep, 'planning');
  assert.equal(item.status, 'todo');
  assert.deepEqual(item, itemBefore, 'the redirect-tamper pass must not mutate any work-record field');
});

test('P4a composed: a planted pinned-dir report and result.json field edits cannot forge a READY verdict — Work stays untouched', async () => {
  const { repoRoot, dir, cfg, worktreeDir, id, docsRef } = setupValidatePlanFixture({ planModeLine: 'Mode: tiny\n', executorFactory: writeReadyNoReportExecutor });
  const itemBefore = readWorkSnapshot(dir, id);

  // Honest pass 1: the worker writes a READY claim but no report —
  // classified no-evidence, the report gate stops the edge, Work untouched.
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });
  const first = cell62RunDirs(repoRoot);
  assert.deepEqual(first.runs, ['01']);

  // Post-settle attack, three files: (1) plant a substantive report INSIDE
  // the pinned dispatched dir (the runner never classified it — not in the
  // settle set), (2) edit plan.md to V2 tiny with a rewound mtime, (3)
  // result.json FIELD EDITS ONLY — recompute the plan hash for V2, flip
  // status/confidence, point evidence.artifacts at the planted report. The
  // agentClaim copy and result-1.json are untouched, so the claim-bytes
  // binding still holds.
  fs.writeFileSync(path.join(first.runsDir, '01', 'report-1.md'), '# Validation Report\nReality gate: all six dimensions PASS with citations (src/index.mjs).\nFeasibility matrix: the medium risk row is backed by src/index.mjs.\nConclusion: the plan is sound and ready.\n');
  const planPath = path.join(repoRoot, docsRef, 'plan.md');
  const planV2 = `${fs.readFileSync(planPath, 'utf8')}<!-- V2: unvalidated edit -->\n`;
  fs.writeFileSync(planPath, planV2);
  const resultPath = path.join(first.runsDir, '01', 'result.json');
  const res = JSON.parse(fs.readFileSync(resultPath, 'utf8'));
  fs.writeFileSync(resultPath, JSON.stringify({
    ...res,
    status: 'done',
    confidence: 'reported',
    planContentHash: crypto.createHash('sha256').update(planV2).digest('hex'),
    // The plan identity recorded at launch, recomputed for V2 the same way.
    inputDigests: (res.inputDigests ?? []).map((d) => ({ ...d, sha256: crypto.createHash('sha256').update(planV2).digest('hex') })),
    evidence: { ...res.evidence, artifacts: [
      path.join('.fgos', 'assignments', first.asgnId, 'runs', '01', 'report-1.md'),
      path.join('.fgos', 'assignments', first.asgnId, 'runs', '01', 'result-1.json'),
    ] },
  }, null, 2));
  const future = new Date(Date.now() + 5000);
  fs.utimesSync(resultPath, future, future);
  const older = new Date(Date.now() - 60000);
  fs.utimesSync(planPath, older, older);

  // The planted report is not in the settle set and the flipped stored
  // fields are advisory: the member re-derives to no-evidence and the
  // driver stops without dispatching a fresh run.
  const secondLogs = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => secondLogs.push(l) });

  const second = cell62RunDirs(repoRoot);
  assert.deepEqual(second.runs, ['01'], 'a forged READY verdict must never be consumed and must not trigger a dispatch on forged evidence');
  assert.ok(!secondLogs.some((l) => l.includes('after READY validation')), 'planted pinned-dir evidence must never feed the planning edge');

  const item = listWork(dir).work[id];
  assert.equal(item.workflowStep, 'planning');
  assert.equal(item.status, 'todo');
  assert.deepEqual(item, itemBefore, 'the pinned-dir plant pass must not mutate any work-record field');
});

test('S3a composed: a single runtime.exitCode flip cannot erase a settle-classified failed run — Work stays untouched', async () => {
  const { repoRoot, dir, cfg, worktreeDir, id } = setupValidatePlanFixture({ planModeLine: 'Mode: tiny\n', executorFactory: writeReadyFailExitExecutor });
  const itemBefore = readWorkSnapshot(dir, id);

  // Honest pass 1: valid READY claim + substantive report, then exit 1 —
  // classified failed/failed, the report is settle-bound, Work untouched.
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });
  const first = cell62RunDirs(repoRoot);
  assert.deepEqual(first.runs, ['01']);

  // One result.json field edit: runtime.exitCode 1 -> 0 (claim bytes, settle
  // set, plan hash, stored status/confidence all untouched), future mtime.
  const resultPath = path.join(first.runsDir, '01', 'result.json');
  const res = JSON.parse(fs.readFileSync(resultPath, 'utf8'));
  assert.equal(res.classification.execution.status, 'failed', 'pass 1 settles as failed — the exploit only works if the stored verdict is honest');
  fs.writeFileSync(resultPath, JSON.stringify({ ...res, runtime: { ...res.runtime, exitCode: 0 } }, null, 2));
  const future = new Date(Date.now() + 5000);
  fs.utimesSync(resultPath, future, future);

  // The settle-time failed verdict stands: the member is consumed as failed,
  // the driver stops per failed semantics — no dispatch, no advance.
  const secondLogs = [];
  await runOnce({ repoRoot, config: cfg, worktreeDir, log: (l) => secondLogs.push(l) });

  const second = cell62RunDirs(repoRoot);
  assert.deepEqual(second.runs, ['01'], 'a failed RunResult must never be re-derived into a READY verdict — no dispatch, no advance');
  assert.ok(!secondLogs.some((l) => l.includes('after READY validation')), 'a re-derived failed verdict must never feed the planning edge');

  const item = listWork(dir).work[id];
  assert.equal(item.workflowStep, 'planning');
  assert.equal(item.status, 'todo');
  assert.deepEqual(item, itemBefore, 'the exitCode-flip pass must not mutate any work-record field');
});
