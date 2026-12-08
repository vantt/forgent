import '../../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import { activateGitFixture } from '../worktree-native-fixture.helper.mjs';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { listWork, readRawEvents } from '../../../src/state/store.mjs';
import { acquireClaim } from '../../../src/state/runtime-coordination.mjs';
import { createWorktree } from '../../../src/runner/worktree.mjs';
import { resolveWorkerArtifactPath } from '../../../src/native/execution-door.mjs';
import { writeProjectConfig } from '../../helpers/config-fixture.mjs';
import { runOnce, noLog, seedItem, writeCommittingExecutor, configFor, setup, validatePlanDispatches } from './loop-fixture.helper.mjs';

test('Step 06 executing-stage scout-blast-radius operation choice runs through runOnce loop safely without mutating Work', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir } = setup();
  const id = 'exec-scout-item';
  const taskSpecDir = path.join(repoRoot, 'domains', 'coding', 'task-specs');
  fs.mkdirSync(taskSpecDir, { recursive: true });
  fs.writeFileSync(path.join(taskSpecDir, 'scout-blast-radius.md'), '# scout-blast-radius\n');

  const executorScript = path.join(scriptDir, 'fake-scout-executor.mjs');
  fs.writeFileSync(
    executorScript,
    `
    import fs from 'node:fs';
    import path from 'node:path';
    import { execFileSync } from 'node:child_process';
    const prompt = process.argv.slice(2).join(' ');
    // The loop's own worker prompt (# Goal) carries the claim line too, since it
    // runs as a Unit; only a driver operation's prompt is answered with a claim.
    const match = /Write structured JSON to (\\S+result-1\\.json)/.exec(prompt);
    const operationPrompt = match && !prompt.includes('# Goal');
    if (operationPrompt) {
      const resultPath = match[1];
      const runDir = path.dirname(resultPath);
      fs.mkdirSync(runDir, { recursive: true });
      fs.writeFileSync(path.join(runDir, 'report-1.md'), '# Scout Report\\nSymbol: chooseStageOperation in src/runner/operation-choice.mjs\\nSearch posture: active rg cross-check\\nCallers: src/runner/loop.mjs\\nAffected processes: none\\nRisk read: low risk\\n');
      fs.writeFileSync(resultPath, JSON.stringify({ status: 'done', summary: 'Scouted 2 symbols', findings: [] }));
    } else {
      fs.writeFileSync('output.txt', 'done\\n');
    }
    process.exit(0);
    `,
  );

  const cfg = configFor(executorScript);
  seedItem(dir, {
    id,
    workflowStep: 'executing',
    status: 'todo',
    domain: 'coding',
    workflow: 'feature',
    secondaryOperation: 'scout-blast-radius',
  });

  const res = await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });
  assert.equal(res.outcome, 'drained');
  assert.equal(res.dispatched[0].outcome, 'awaiting-approval');

  const item = listWork(dir).work[id];
  assert.equal(item.status, 'awaiting-approval');
  assert.equal(item.workflowStep, 'executing');

  const asgnDir = path.join(dir, 'assignments');
  assert.ok(fs.existsSync(asgnDir));
  // The scout ran as a Unit: its operation is on the producer seat of that unit run.
  const scoutAsgn = fs.readdirSync(asgnDir).filter((a) => a.startsWith('unit-run-'))
    .map((unitRunId) => path.join(asgnDir, unitRunId, 'producer', '1'))
    .find((seat) => {
      try { return JSON.parse(fs.readFileSync(path.join(seat, 'assignment.json'), 'utf8')).operation === 'scout-blast-radius'; } catch { return false; }
    });
  assert.ok(scoutAsgn, 'a scout-blast-radius unit run exists');
  const runsDir = path.join(scoutAsgn, 'runs', '01');
  assert.ok(fs.existsSync(path.join(runsDir, 'result.json')));
  assert.ok(fs.existsSync(path.join(runsDir, 'dispatch-plan.json')));
});

test('driver loop runOnce: executing scout-blast-radius with failed or no-evidence result settles item to blocked and DOES NOT fall through to implement-item (Finding P2 fix)', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir } = setup();
  const id = 'exec-scout-noev-item';
  const taskSpecDir = path.join(repoRoot, 'domains', 'coding', 'task-specs');
  fs.mkdirSync(taskSpecDir, { recursive: true });
  fs.writeFileSync(path.join(taskSpecDir, 'scout-blast-radius.md'), '# scout-blast-radius\n');

  // Executor exits zero without producing any report or result artifacts -> no-evidence
  const executorScript = path.join(scriptDir, 'fake-scout-noev-executor.mjs');
  fs.writeFileSync(
    executorScript,
    `
    process.exit(0);
    `,
  );

  const cfg = configFor(executorScript);
  seedItem(dir, {
    id,
    workflowStep: 'executing',
    status: 'todo',
    domain: 'coding',
    workflow: 'feature',
    secondaryOperation: 'scout-blast-radius',
  });

  // Pass 1: scout-blast-radius runs and produces no-evidence -> settles Work to blocked and stops without falling through to implement-item
  const res1 = await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });

  assert.equal(res1.outcome, 'drained');
  assert.equal(res1.dispatched.length, 1);
  assert.equal(res1.dispatched[0].outcome, 'stopped');
  assert.equal(res1.dispatched[0].reason, 'assignment-scout-blast-radius-no-evidence');

  const itemAfterPass1 = listWork(dir).work[id];
  assert.equal(itemAfterPass1.status, 'blocked');
  assert.equal(itemAfterPass1.workflowStep, 'executing');
  assert.equal(itemAfterPass1.secondaryOperation ?? null, null);

  // Pass 2: subsequent runOnce sees item is blocked and does NOT fall through to implement-item
  const res2 = await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });
  assert.equal(res2.dispatched.length, 0);
});

test('driver loop routes done review findings with REJECT to fix-verify-red instead of blocking', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir } = setup();
  const taskSpecDir = path.join(repoRoot, 'domains', 'coding', 'task-specs');
  fs.mkdirSync(taskSpecDir, { recursive: true });
  fs.writeFileSync(path.join(taskSpecDir, 'review-item.md'), '# review-item\n');

  const id = 'tsk-driver-review-reject';
  const branch = `fgw/${id}`;
  execFileSync('git', ['checkout', '-b', branch], { cwd: repoRoot });
  fs.writeFileSync(path.join(repoRoot, 'candidate.txt'), 'candidate impl\n');
  execFileSync('git', ['add', 'candidate.txt'], { cwd: repoRoot });
  execFileSync('git', ['commit', '-m', 'feat: candidate implementation'], { cwd: repoRoot });
  activateGitFixture(repoRoot);
  execFileSync('git', ['checkout', 'main'], { cwd: repoRoot });

  const executorScript = path.join(scriptDir, 'fake-reject-executor.mjs');
  fs.writeFileSync(
    executorScript,
    `
    import fs from 'node:fs';
    import path from 'node:path';
    import { execFileSync } from 'node:child_process';
    const prompt = process.argv.slice(2).join(' ');
    // The loop's own worker prompt (# Goal) carries the claim line too, since it
    // runs as a Unit; only a driver operation's prompt is answered with a claim.
    const match = /Write structured JSON to (\\S+result-1\\.json)/.exec(prompt);
    const operationPrompt = match && !prompt.includes('# Goal');
    if (match && prompt.includes('review-item')) {
      const resultPath = match[1];
      const runDir = path.dirname(resultPath);
      fs.mkdirSync(runDir, { recursive: true });
      fs.writeFileSync(path.join(runDir, 'report-1.md'), '# Review Report\\nREJECT: evidence:candidate-diff implementation failed verify check in evidence:verify-fail.\\nEvaluation: REJECT.\\n');
      fs.writeFileSync(resultPath, JSON.stringify({ status: 'done', verdict: 'REJECT', assessment: { verdict: 'findings' }, summary: 'Verify failed', evidenceRefs: ['evidence:candidate-diff', 'evidence:verify-fail'] }));
    } else if (operationPrompt) {
      const resultPath = match[1];
      const runDir = path.dirname(resultPath);
      fs.mkdirSync(runDir, { recursive: true });
      fs.writeFileSync(path.join(runDir, 'report-1.md'), '# Fix Report\\nFix applied.\\n');
      fs.writeFileSync(resultPath, JSON.stringify({ status: 'done', summary: 'Fix applied', evidenceRefs: ['evidence:candidate-diff', 'evidence:verify-pass'] }));
      fs.writeFileSync('output.txt', 'done\\n');
    } else {
      fs.writeFileSync('output.txt', 'done\\n');
    }
    process.exit(0);
    `,
  );

  const cfg = configFor(executorScript);
  writeProjectConfig(repoRoot, { runner: cfg });

  seedItem(dir, {
    id,
    workflowStep: 'executing',
    status: 'todo',
    domain: 'coding',
    workflow: 'feature',
    secondaryOperation: 'review-item',
    refs: ['evidence:candidate-diff', 'evidence:verify-fail'],
    verify: 'node -e "process.exit(0)"',
  });

  // Pass 1: Review Assignment executes on existing candidate (wave 1) and routes to fix implementation (wave 2)
  const res1 = await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });

  assert.equal(res1.outcome, 'drained');
  assert.equal(res1.dispatched.length, 2);
  assert.equal(res1.dispatched[0].outcome, 'secondary-operation-completed');
  assert.equal(res1.dispatched[0].operation, 'review-item');
  assert.equal(res1.dispatched[0].nextOperation, 'fix-verify-red');
  assert.equal(res1.dispatched[1].outcome, 'awaiting-approval');

  const itemAfterPass1 = listWork(dir).work[id];
  assert.equal(itemAfterPass1.status, 'awaiting-approval');
});

test('driver loop runOnce: executing review-item with APPROVED verdict and passing goal-check verify advances to awaiting-approval (Finding P1 & P2 fix)', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir } = setup();
  const taskSpecDir = path.join(repoRoot, 'domains', 'coding', 'task-specs');
  fs.mkdirSync(taskSpecDir, { recursive: true });
  fs.writeFileSync(path.join(taskSpecDir, 'review-item.md'), '# review-item\n');

  const id = 'tsk-driver-review-approve';
  const branch = `fgw/${id}`;
  execFileSync('git', ['checkout', '-b', branch], { cwd: repoRoot });
  fs.writeFileSync(path.join(repoRoot, 'candidate.txt'), 'candidate impl\n');
  execFileSync('git', ['add', 'candidate.txt'], { cwd: repoRoot });
  execFileSync('git', ['commit', '-m', 'feat: candidate implementation'], { cwd: repoRoot });
  activateGitFixture(repoRoot);
  execFileSync('git', ['checkout', 'main'], { cwd: repoRoot });

  const executorScript = path.join(scriptDir, 'fake-approve-executor.mjs');
  fs.writeFileSync(
    executorScript,
    `
    import fs from 'node:fs';
    import path from 'node:path';
    import { execFileSync } from 'node:child_process';
    const prompt = process.argv.slice(2).join(' ');
    // The loop's own worker prompt (# Goal) carries the claim line too, since it
    // runs as a Unit; only a driver operation's prompt is answered with a claim.
    const match = /Write structured JSON to (\\S+result-1\\.json)/.exec(prompt);
    const operationPrompt = match && !prompt.includes('# Goal');
    if (operationPrompt) {
      const resultPath = match[1];
      const runDir = path.dirname(resultPath);
      fs.mkdirSync(runDir, { recursive: true });
      fs.writeFileSync(path.join(runDir, 'report-1.md'), '# Review Report\\nAPPROVED: evidence:candidate-diff changes verified against evidence:verify-pass.\\nEvaluation: APPROVED.\\nRationale: Clean code implementation.\\n');
      fs.writeFileSync(resultPath, JSON.stringify({ status: 'done', verdict: 'APPROVED', summary: 'Clean code', evidenceRefs: ['evidence:candidate-diff', 'evidence:verify-pass'] }));
    } else {
      fs.writeFileSync('output.txt', 'done\\n');
    }
    process.exit(0);
    `,
  );

  const cfg = configFor(executorScript);
  writeProjectConfig(repoRoot, { runner: cfg });

  seedItem(dir, {
    id,
    workflowStep: 'executing',
    status: 'todo',
    domain: 'coding',
    workflow: 'feature',
    secondaryOperation: 'review-item',
    refs: ['evidence:candidate-diff', 'evidence:verify-pass'],
    verify: 'node -e "process.exit(0)"',
  });

  // Pass 1: Review Assignment executes on existing candidate (aheadCount > 0) with passing verify gate — APPROVED verdict chooses approve path directly
  const res1 = await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });

  assert.equal(res1.outcome, 'drained');
  assert.equal(res1.dispatched.length, 1);
  assert.equal(res1.dispatched[0].outcome, 'awaiting-approval');
  assert.equal(res1.dispatched[0].operation, 'review-item');

  const itemAfterPass1 = listWork(dir).work[id];
  assert.equal(itemAfterPass1.status, 'awaiting-approval');
  assert.equal(itemAfterPass1.secondaryOperation ?? null, null);

  const events = readRawEvents(dir).filter((e) => e.payload?.id === id && e.payload?.to === 'awaiting-approval');
  assert.ok(events.length > 0);
  assert.ok(events[0].payload.branchHeadAtReturn);
});

test('driver loop runOnce: executing review-item with APPROVED verdict but failing goal-check verify refuses awaiting-approval and routes to fix (Finding P1 & P2 fix)', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir } = setup();
  const taskSpecDir = path.join(repoRoot, 'domains', 'coding', 'task-specs');
  fs.mkdirSync(taskSpecDir, { recursive: true });
  fs.writeFileSync(path.join(taskSpecDir, 'review-item.md'), '# review-item\n');

  const id = 'tsk-driver-review-fail-verify';
  const branch = `fgw/${id}`;
  execFileSync('git', ['checkout', '-b', branch], { cwd: repoRoot });
  fs.writeFileSync(path.join(repoRoot, 'candidate.txt'), 'candidate impl\n');
  execFileSync('git', ['add', 'candidate.txt'], { cwd: repoRoot });
  execFileSync('git', ['commit', '-m', 'feat: candidate implementation'], { cwd: repoRoot });
  activateGitFixture(repoRoot);
  execFileSync('git', ['checkout', 'main'], { cwd: repoRoot });

  const executorScript = path.join(scriptDir, 'fake-approve-executor.mjs');
  fs.writeFileSync(
    executorScript,
    `
    import fs from 'node:fs';
    import path from 'node:path';
    import { execFileSync } from 'node:child_process';
    const prompt = process.argv.slice(2).join(' ');
    // The loop's own worker prompt (# Goal) carries the claim line too, since it
    // runs as a Unit; only a driver operation's prompt is answered with a claim.
    const match = /Write structured JSON to (\\S+result-1\\.json)/.exec(prompt);
    const operationPrompt = match && !prompt.includes('# Goal');
    if (operationPrompt) {
      const resultPath = match[1];
      const runDir = path.dirname(resultPath);
      fs.mkdirSync(runDir, { recursive: true });
      fs.writeFileSync(path.join(runDir, 'report-1.md'), '# Review Report\\nAPPROVED: evidence:candidate-diff changes verified against evidence:verify-fail.\\nEvaluation: APPROVED.\\nRationale: Clean code implementation.\\n');
      fs.writeFileSync(resultPath, JSON.stringify({ status: 'done', verdict: 'APPROVED', summary: 'Clean code', evidenceRefs: ['evidence:candidate-diff', 'evidence:verify-fail'] }));
    } else {
      fs.writeFileSync('output.txt', 'done\\n');
    }
    process.exit(0);
    `,
  );

  const cfg = configFor(executorScript);
  writeProjectConfig(repoRoot, { runner: cfg });

  seedItem(dir, {
    id,
    workflowStep: 'executing',
    status: 'todo',
    domain: 'coding',
    workflow: 'feature',
    secondaryOperation: 'review-item',
    refs: ['evidence:candidate-diff', 'evidence:verify-fail'],
    verify: 'node -e "process.exit(1)"',
  });

  // Pass 1: Review Assignment executes on candidate but goal-check verify fails — refuses awaiting-approval and routes wave 2 to fix-verify-red
  const res1 = await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });

  assert.equal(res1.outcome, 'drained');
  assert.equal(res1.dispatched.length, 2);
  assert.equal(res1.dispatched[0].outcome, 'secondary-operation-completed');
  assert.equal(res1.dispatched[0].operation, 'review-item');
  assert.equal(res1.dispatched[0].nextOperation, 'fix-verify-red');

  const itemAfterPass1 = listWork(dir).work[id];
  assert.equal(itemAfterPass1.status, 'blocked');
  assert.equal(itemAfterPass1.secondaryOperation ?? null, null);
});

test('driver loop runOnce: executing review-item on Work with NO candidate diff/verify refs fails evidence gate and stops driver execution (Finding P2 fix)', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir } = setup();
  const taskSpecDir = path.join(repoRoot, 'domains', 'coding', 'task-specs');
  fs.mkdirSync(taskSpecDir, { recursive: true });
  fs.writeFileSync(path.join(taskSpecDir, 'review-item.md'), '# review-item\n');

  const id = 'tsk-driver-review-no-refs';
  const executorScript = path.join(scriptDir, 'fake-approve-no-refs-executor.mjs');
  fs.writeFileSync(
    executorScript,
    `
    import fs from 'node:fs';
    import path from 'node:path';
    const prompt = process.argv.slice(2).join(' ');
    // The loop's own worker prompt (# Goal) carries the claim line too, since it
    // runs as a Unit; only a driver operation's prompt is answered with a claim.
    const match = /Write structured JSON to (\\S+result-1\\.json)/.exec(prompt);
    const operationPrompt = match && !prompt.includes('# Goal');
    if (operationPrompt) {
      const resultPath = match[1];
      const runDir = path.dirname(resultPath);
      fs.mkdirSync(runDir, { recursive: true });
      fs.writeFileSync(path.join(runDir, 'report-1.md'), '# Review Report\\nAPPROVED\\n');
      fs.writeFileSync(resultPath, JSON.stringify({ status: 'done', verdict: 'APPROVED', summary: 'Clean code', evidenceRefs: ['evidence:candidate-diff', 'evidence:verify-pass'] }));
    }
    process.exit(0);
    `,
  );

  const cfg = configFor(executorScript);
  writeProjectConfig(repoRoot, { runner: cfg });

  seedItem(dir, {
    id,
    workflowStep: 'executing',
    status: 'todo',
    domain: 'coding',
    workflow: 'feature',
    secondaryOperation: 'review-item',
    refs: [], // No real diff/verify evidence refs provided on Work
  });

  const res = await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });

  assert.equal(res.outcome, 'drained');
  assert.equal(res.dispatched.length, 1);
  assert.equal(res.dispatched[0].outcome, 'stopped');
  assert.equal(res.dispatched[0].reason, 'review-item-missing-candidate-diff-and-verify-refs');

  const itemAfter = listWork(dir).work[id];
  assert.equal(itemAfter.status, 'blocked');
  assert.equal(itemAfter.workflowStep, 'executing');
  assert.equal(itemAfter.secondaryOperation ?? null, null);
});

test('Finding 5 regression test: scout-blast-radius/review-item assignment paths do not log duplicate cleanup failures', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir } = setup();
  const taskSpecDir = path.join(repoRoot, 'domains', 'coding', 'task-specs');
  fs.mkdirSync(taskSpecDir, { recursive: true });
  fs.writeFileSync(path.join(taskSpecDir, 'scout-blast-radius.md'), '# scout-blast-radius\n');

  const id = 'tsk-no-dup-cleanup';
  const executorScript = path.join(scriptDir, 'fake-scout-executor.mjs');
  fs.writeFileSync(
    executorScript,
    `
    import fs from 'node:fs';
    import path from 'node:path';
    const prompt = process.argv.slice(2).join(' ');
    // The loop's own worker prompt (# Goal) carries the claim line too, since it
    // runs as a Unit; only a driver operation's prompt is answered with a claim.
    const match = /Write structured JSON to (\\S+result-1\\.json)/.exec(prompt);
    const operationPrompt = match && !prompt.includes('# Goal');
    if (operationPrompt) {
      const resultPath = match[1];
      const runDir = path.dirname(resultPath);
      fs.mkdirSync(runDir, { recursive: true });
      fs.writeFileSync(path.join(runDir, 'report-1.md'), '# Scout Report\\nFiles: src/main.js\\nPosture: active\\n');
      fs.writeFileSync(resultPath, JSON.stringify({ status: 'done', files: ['src/main.js'], posture: 'active', summary: 'Scouted' }));
    }
    process.exit(0);
    `,
  );

  const cfg = configFor(executorScript);
  writeProjectConfig(repoRoot, { runner: cfg });

  seedItem(dir, {
    id,
    workflowStep: 'executing',
    status: 'todo',
    domain: 'coding',
    workflow: 'feature',
    secondaryOperation: 'scout-blast-radius',
  });

  const logs = [];
  const captureLog = (msg) => logs.push(msg);

  await runOnce({ repoRoot, config: cfg, worktreeDir, log: captureLog });

  const duplicateCleanupLogged = logs.some((l) => /is not a working tree/i.test(l) || /duplicate worktree cleanup/i.test(l));
  assert.equal(duplicateCleanupLogged, false, 'must not log duplicate worktree cleanup failures');
});

test('Finding 1 regression test: planning Work item with status doing (live claim) is not swept, validated, or moved by runOnce', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir } = setup();
  const id = 'plan-doing-item';
  const taskSpecDir = path.join(repoRoot, 'domains', 'coding', 'task-specs');
  fs.mkdirSync(taskSpecDir, { recursive: true });
  fs.writeFileSync(path.join(taskSpecDir, 'validate-plan.md'), '# validate-plan\n');

  const counterFile = path.join(scriptDir, 'counter.txt');
  const executorScript = writeCommittingExecutor(scriptDir, counterFile);
  const cfg = configFor(executorScript);

  seedItem(dir, {
    id,
    workflowStep: 'planning',
    status: 'doing',
    domain: 'coding',
    workflow: 'feature',
  });
  acquireClaim(dir, { id, actor: 'session', claimRole: 'session' });

  const res = await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });

  const dispatchedIds = res.dispatched.map((d) => d.id ?? d.workId);
  assert.equal(dispatchedIds.includes(id), false);

  const item = listWork(dir).work[id];
  assert.equal(item.status, 'doing');
  assert.equal(item.workflowStep, 'planning');
});

test('Fix Step 06 cli-spawn cwd selection for planning.validate-plan: runs assignment in worktree root when plan.md exists only in worktree', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir } = setup();
  const id = 'plan-wt-cwd-item';
  const taskSpecDir = path.join(repoRoot, 'domains', 'coding', 'task-specs');
  fs.mkdirSync(taskSpecDir, { recursive: true });
  fs.writeFileSync(path.join(taskSpecDir, 'validate-plan.md'), '# validate-plan\n');

  const docsRef = 'docs/history/plan-wt-cwd-item';
  const planContent = '# Plan in worktree\n## Reality gate\n- Mode fit: PASS (src/index.mjs)\n- Repo fit: PASS (src/index.mjs)\n- Assumptions: PASS (src/index.mjs)\n- Smaller path: PASS (src/index.mjs)\n- Proof surface: PASS (src/index.mjs)\n- Impact-analysis posture: PASS (src/index.mjs)\n## Feasibility matrix\n- medium risk: src/index.mjs\n';

  const wt = createWorktree(repoRoot, id, { worktreeDir });
  const wtPlanPath = path.join(wt.path, docsRef, 'plan.md');
  fs.mkdirSync(path.dirname(wtPlanPath), { recursive: true });
  fs.writeFileSync(wtPlanPath, planContent);
  execFileSync('git', ['add', docsRef], { cwd: wt.path });
  execFileSync('git', ['commit', '-m', 'add plan.md in worktree'], { cwd: wt.path });

  // A confined worker writes only its run's outbox, so it reports its own cwd in its report there.
  const executorScript = path.join(scriptDir, 'validate-wt-executor.mjs');
  fs.writeFileSync(
    executorScript,
    `
    import fs from 'node:fs';
    import path from 'node:path';
    const cwd = process.cwd();
    const match = /Write structured JSON to (\\S+result-1\\.json)/.exec(process.argv.slice(2).join(' '));
    if (match) {
      const runDir = path.dirname(match[1]);
      fs.mkdirSync(runDir, { recursive: true });
      fs.writeFileSync(path.join(runDir, 'report-1.md'), '# Validation Report\\nPlan in worktree is sound.\\ncwd: ' + cwd + '\\n');
      fs.writeFileSync(
        match[1],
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
    process.exit(0);
    `,
  );

  const cfg = configFor(executorScript);

  seedItem(dir, {
    id,
    workflowStep: 'planning',
    status: 'todo',
    domain: 'coding',
    workflow: 'feature',
    docsRef,
  });

  await runOnce({ repoRoot, config: cfg, worktreeDir, log: noLog });

  const [asgnId] = validatePlanDispatches(repoRoot).asgnIds;
  assert.ok(asgnId, 'executor was called');
  const report = fs.readFileSync(resolveWorkerArtifactPath(path.join(repoRoot, '.fgos', 'assignments', asgnId, 'runs', '01'), 'report-', '.md', 'report-1.md'), 'utf8');
  const executedCwd = /^cwd: (.*)$/m.exec(report)?.[1] ?? '';
  assert.ok(executedCwd, 'executor was called');
  assert.equal(fs.existsSync(path.join(executedCwd, docsRef, 'plan.md')), true, 'cwd was content root containing plan.md');
});

