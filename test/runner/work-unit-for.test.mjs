// test/runner/work-unit-for.test.mjs — workUnitFor: the one place a Work item becomes Unit data.
import '../helpers/process-tmp-root.mjs';
import { ensureScriptAddon } from '../../scripts/lib/git-ports.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';

import { workUnitFor, workRigorFor } from '../../src/runner/work-dispatch.mjs';
import { buildPrompt, workCapabilityHints } from '../../src/runner/work-compat.mjs';
import { DOMAINS, skillForStep, stepForPhase } from '../../src/state/domain-registry.mjs';
import { validateUnit, RunnerConfigError } from '../../src/native/execution-door.mjs';
// Configs already name executors and capabilities; dead work-seat-config only layered default-executor/tierFallback.
import { seedStubAgentClis } from '../helpers/agent-clis.mjs';

ensureScriptAddon();

seedStubAgentClis('claude');

function tmpRoot() {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-work-unit-for-'));
  execFileSync('git', ['init', '-q', dir]);
  return dir;
}

const item = (over = {}) => ({ id: 'tsk-abc', title: 'Add pagination', status: 'todo', domain: 'coding', ...over });

test('an executing item becomes a mutating solo Unit whose objective is the worker prompt', async () => {
  const work = item();
  const { unitData, declared, pinInputs, worktree } = await workUnitFor(work, { cfg: {}, worktree: '/wt/tsk-abc' });
  assert.deepEqual(unitData.writes, ['**']);
  assert.equal(unitData.pattern, 'solo');
  assert.equal(unitData.id, 'work-tsk-abc-executing');
  assert.equal(unitData.objective, buildPrompt(work, undefined, undefined));
  assert.equal(typeof unitData.capability, 'string');
  assert.ok(unitData.capability.length > 0);
  assert.equal(declared, undefined);
  assert.equal(pinInputs, undefined);
  assert.equal(worktree, '/wt/tsk-abc');
  validateUnit(unitData);
});

test('a step whose Workflow declares no skill refuses by name instead of pointing at skills/null', () => {
  // `coding` has no skill on its `assembling` step, so the skill-pointer templates have
  // nothing to point a session at. Before, `skillPath` rendered `.claude/skills/null/SKILL.md`
  // and the worker was told to read a file that cannot exist.
  assert.throws(
    () => buildPrompt(item({ workflowStep: 'assembling' })),
    (err) => {
      assert.ok(err instanceof RunnerConfigError, 'the refusal is a config error, not a crash');
      assert.match(err.message, /domain "coding"/);
      assert.match(err.message, /step "assembling"/);
      assert.match(err.message, /kind undefined/);
      assert.doesNotMatch(err.message, /skills\/null/);
      return true;
    },
  );
});

test('a Workflow step that declares no skill still renders the template that asks for none', () => {
  // The refusal is the skill pointer's own need, not a demand every prompt makes: a domain
  // whose template never names `{skillPath}` renders as before, with no skill resolved.
  const prompt = buildPrompt(item({ domain: 'synthetic' }));
  assert.ok(prompt.length > 0);
  assert.doesNotMatch(prompt, /skills\/null/);
});

test('the coding execute capability follows the skill its Workflow declares for the execute step', () => {
  // The execute-step capability is read off the registry, never a `fgos-coding-implement`
  // literal in this module: the expected name comes from the Workflow itself here, so a
  // Workflow that renames its execute skill moves this check with it.
  const executeStep = stepForPhase(DOMAINS.coding, 'execute', 'feature');
  const executeSkill = skillForStep(DOMAINS.coding, executeStep, 'feature');
  assert.ok(executeSkill, 'the coding Workflow declares an execute skill');

  const byStep = workCapabilityHints({ work: item(), stage: executeStep });
  assert.equal(byStep.preferred, 'code:implement');
  assert.equal(byStep.fallbackLabel, executeSkill);
  assert.equal(workCapabilityHints({ work: item({ workflowStep: executeStep }) }).preferred, 'code:implement');
  assert.equal(
    workCapabilityHints({ work: item({ workflowStep: executeStep }), executorId: executeSkill }).preferred,
    'code:implement',
    'naming the Workflow execute skill reaches the same capability as naming the step',
  );
  // A stage the item is not at does not reach the capability through its executor id either.
  assert.equal(
    workCapabilityHints({ work: item(), stage: 'planning', executorId: executeSkill }).preferred,
    null,
    'the execute skill named as another step\'s executor is not read as the execute dispatch',
  );
  // The capability follows the registry: this module names no skill of its own, so a Workflow
  // that renames its execute skill cannot leave a stale literal behind here.
  const source = fs.readFileSync(path.resolve(import.meta.dirname, '../../src/runner/work-compat.mjs'), 'utf8');
  assert.doesNotMatch(source, /['"`]fgos-coding-/, 'work-compat.mjs names no coding skill of its own');
});

test('a non-execute step never claims the coding execute capability', () => {
  const planning = workCapabilityHints({ work: item(), stage: 'planning', executorId: 'fgos-coding-planning' });
  assert.equal(planning.preferred, null);
  assert.ok(!planning.candidates.includes('code:implement'));
  // A fixture domain whose execute step declares no skill reaches no `code:implement` either.
  const synthetic = workCapabilityHints({ work: item({ domain: 'synthetic' }) });
  assert.equal(synthetic.preferred, null);
  assert.ok(!synthetic.candidates.includes('code:implement'));
});

test('a mutating Unit with declared expected files writes exactly those files', async () => {
  const { unitData } = await workUnitFor(item(), { cfg: {}, worktree: '/wt', expectedFiles: ['src/a.mjs', 'test/a.test.mjs'] });
  assert.deepEqual(unitData.writes, ['src/a.mjs', 'test/a.test.mjs']);
});

test('the Unit id is ascii and stable for the same item and step', async () => {
  const a = (await workUnitFor(item({ id: 'Tsk_ÄB.9' }), { cfg: {}, worktree: '/wt' })).unitData.id;
  const b = (await workUnitFor(item({ id: 'Tsk_ÄB.9' }), { cfg: {}, worktree: '/wt' })).unitData.id;
  assert.equal(a, b);
  assert.match(a, /^[a-z0-9-]+$/);
});

test('rigor: risk heavy without an explicit rigor reads as high', async () => {
  const { unitData } = await workUnitFor(item({ risk: 'heavy' }), { cfg: {}, worktree: '/wt' });
  assert.equal(unitData.rigor, 'high');
});

test('rigor: an explicit work rigor wins over risk heavy, even when lower', async () => {
  const { unitData } = await workUnitFor(item({ risk: 'heavy', rigor: 'low' }), { cfg: {}, worktree: '/wt' });
  assert.equal(unitData.rigor, 'low');
});

test('rigor: no explicit source leaves the Unit rigor to the lower layer', async () => {
  const { unitData } = await workUnitFor(item(), { cfg: {}, worktree: '/wt' });
  assert.equal(unitData.rigor, undefined);
});

test('rigor: the operation policy rigor comes first and later sources only raise it', async () => {
  const stateRoot = tmpRoot();
  const raised = await workUnitFor(item({ rigor: 'high' }), { cfg: {}, stateRoot, stage: 'planning', operation: 'validate-plan' });
  assert.equal(raised.unitData.rigor, 'high');
  const notLowered = await workUnitFor(item({ rigor: 'low' }), { cfg: {}, stateRoot, stage: 'planning', operation: 'validate-plan' });
  assert.equal(notLowered.unitData.rigor, 'standard');
});

test('rigor: an invalid work rigor is refused', async () => {
  await assert.rejects(() => workUnitFor(item({ rigor: 'extreme' }), { cfg: {}, worktree: '/wt' }), RunnerConfigError);
});

test('feedback reaches the objective of a step Unit and of an operation Unit', async () => {
  const feedback = { answer: 'use the existing OAuth provider', reason: 'tests were missing' };
  const step = await workUnitFor(item(), { cfg: {}, worktree: '/wt', feedback });
  assert.match(step.unitData.objective, /use the existing OAuth provider/);
  assert.match(step.unitData.objective, /tests were missing/);
  const op = await workUnitFor(item(), { cfg: {}, stateRoot: tmpRoot(), stage: 'planning', operation: 'validate-plan', feedback });
  assert.match(op.unitData.objective, /^Execute planning\.validate-plan operation/);
  assert.match(op.unitData.objective, /use the existing OAuth provider/);
  assert.match(op.unitData.objective, /tests were missing/);
});

test('a read-only operation Unit writes nothing, declares its operation and pins the plan where it lives', async () => {
  const stateRoot = tmpRoot();
  const docsRef = 'docs/history/work-unit-for-fixture-plan';
  fs.mkdirSync(path.join(stateRoot, docsRef), { recursive: true });
  fs.writeFileSync(path.join(stateRoot, docsRef, 'plan.md'), '# plan\n');
  const work = item({ docsRef, refs: ['src/x.mjs', docsRef] });
  const { unitData, declared, pinInputs, worktree } = await workUnitFor(work, {
    cfg: {}, stateRoot, stage: 'planning', operation: 'validate-plan',
  });
  assert.deepEqual(unitData.writes, []);
  assert.equal(unitData.id, 'work-tsk-abc-validate-plan');
  assert.deepEqual(unitData.inputs, [docsRef, `${docsRef}/plan.md`, `${docsRef}/CONTEXT.md`, 'src/x.mjs']);
  assert.equal(declared.workId, 'tsk-abc');
  assert.equal(declared.title, 'Add pagination', 'the item title travels with the declaration, read from the item in hand');
  assert.equal(declared.domain, 'coding');
  assert.equal(declared.workflow, 'feature');
  assert.equal(declared.stage, 'planning');
  assert.equal(declared.operation, 'validate-plan');
  assert.ok(declared.operations.every((o) => o && typeof o === 'object' && typeof o.id === 'string'));
  assert.ok(declared.operations.some((o) => o.id === 'validate-plan'));
  assert.deepEqual(pinInputs, [path.join(stateRoot, docsRef, 'plan.md')]);
  assert.equal(worktree, stateRoot);
  validateUnit(unitData);
});

test('an operation Unit pins nothing when the plan file does not exist', async () => {
  const { pinInputs } = await workUnitFor(item({ docsRef: 'docs/history/work-unit-for-fixture-none' }), {
    cfg: {}, stateRoot: tmpRoot(), stage: 'planning', operation: 'validate-plan',
  });
  assert.deepEqual(pinInputs, []);
});

test('a mutating operation Unit runs in the worktree the caller names', async () => {
  const { unitData, worktree } = await workUnitFor(item(), {
    cfg: {}, stateRoot: tmpRoot(), stage: 'executing', operation: 'implement-item', worktree: '/wt/item',
  });
  assert.deepEqual(unitData.writes, ['**']);
  assert.equal(worktree, '/wt/item');
});

test('a mutating Unit without a worktree is refused', async () => {
  await assert.rejects(() => workUnitFor(item(), { cfg: {} }), RunnerConfigError);
});

test('an operation the step does not declare is refused', async () => {
  await assert.rejects(
    () => workUnitFor(item(), { cfg: {}, stateRoot: tmpRoot(), stage: 'planning', operation: 'implement-item' }),
    RunnerConfigError,
  );
});

test('work refs that are not safe repo-relative paths are skipped with a warning', async () => {
  const { unitData, warnings } = await workUnitFor(item({ refs: ['/etc/passwd', '../outside.md', 'ok.md'] }), { cfg: {}, worktree: '/wt' });
  assert.deepEqual(unitData.inputs, ['ok.md']);
  assert.equal(warnings.length, 2);
  validateUnit(unitData);
});

test('prefer names the step executor only when it is configured', async () => {
  const none = await workUnitFor(item(), { cfg: {}, worktree: '/wt' });
  assert.equal(none.unitData.prefer, undefined);
  const boundCfg = {
    executor: { command: 'claude', args: ['{prompt}'] },
    executors: { claude: { kind: 'agent', providerModel: 'claude', invocations: [{ id: 'claude-cli', via: 'cli', command: 'claude', args: ['{prompt}'] }] } },
    modelPolicies: { claude: { standard: 'sonnet' } },
    capabilities: { 'fgos-coding-implement': { prefer: 'claude' } },
  };
  const viaCapability = await workUnitFor(item(), { cfg: boundCfg, worktree: '/wt' });
  assert.deepEqual(viaCapability.unitData.prefer, ['claude'], 'the soft prefer is the executor Seat Binding binds for the step');
  const direct = await workUnitFor(item(), {
    cfg: { executors: { 'fgos-coding-implement': { invocations: [{ id: 'fgos-coding-implement-cli', via: 'cli', command: 'x' }]} } },
    worktree: '/wt',
  });
  assert.deepEqual(direct.unitData.prefer, ['fgos-coding-implement']);
});

test('a step purpose Seat Binding refuses leaves the Unit with no soft prefer, to be refused where it runs', async () => {
  const refusedCfg = {
    executor: { command: 'claude', args: ['{prompt}'] },
    executors: { claude: { kind: 'agent', providerModel: 'claude', invocations: [{ id: 'claude-cli', via: 'cli', command: 'claude', args: ['{prompt}'] }] } },
    modelPolicies: { claude: { standard: 'sonnet' } },
    capabilities: { 'fgos-coding-implement': { prefer: 'not-registered' } },
  };
  const { unitData } = await workUnitFor(item(), { cfg: refusedCfg, worktree: '/wt' });
  assert.equal(unitData.prefer, undefined);
});

test('work refs that name another run or a gate answer are skipped, never read as inputs', async () => {
  const { unitData, warnings } = await workUnitFor(
    item({ refs: ['unit-run:abc', 'gate-answer:run1/step1', 'unit-run:u1/producer', 'ok.md'] }),
    { cfg: {}, worktree: '/wt' },
  );
  assert.deepEqual(unitData.inputs, ['ok.md']);
  assert.equal(warnings.length, 3);
  validateUnit(unitData);
});

test('an unsafe docsRef is treated as absent: nothing outside the repo is pinned or chosen as worktree', async () => {
  const stateRoot = tmpRoot();
  const outside = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-work-unit-for-outside-'));
  fs.writeFileSync(path.join(outside, 'plan.md'), '# foreign\n');
  const docsRef = path.relative(stateRoot, outside);
  const { unitData, pinInputs, worktree, warnings } = await workUnitFor(item({ docsRef }), {
    cfg: {}, stateRoot, stage: 'planning', operation: 'validate-plan',
  });
  assert.deepEqual(unitData.inputs, []);
  assert.deepEqual(pinInputs, []);
  assert.equal(worktree, stateRoot);
  assert.ok(warnings.some((w) => w.includes('docsRef')));
});

test('a docsRef without refs gives exactly the folder, its plan and its context', async () => {
  const { unitData } = await workUnitFor(item({ docsRef: 'docs/history/x' }), { cfg: {}, worktree: '/wt' });
  assert.deepEqual(unitData.inputs, ['docs/history/x', 'docs/history/x/plan.md', 'docs/history/x/CONTEXT.md']);
});

test('rigor: risk heavy raises an operation above its own rigor', async () => {
  const { unitData } = await workUnitFor(item({ risk: 'heavy' }), { cfg: {}, stateRoot: tmpRoot(), stage: 'planning', operation: 'validate-plan' });
  assert.equal(unitData.rigor, 'high');
});

test('rigor: an invalid operation rigor is refused', async () => {
  assert.throws(() => workRigorFor(item(), { rigor: 'extreme' }), RunnerConfigError);
});

test('an operation Unit takes the operation capability, and a work-product operation falls back to the step capability', async () => {
  const review = await workUnitFor(item(), { cfg: { capabilities: { 'coding:review': {} } }, stateRoot: tmpRoot(), stage: 'planning', operation: 'validate-plan' });
  assert.equal(review.unitData.capability, 'coding:review');
  const step = await workUnitFor(item(), { cfg: {}, worktree: '/wt', stage: 'executing' });
  const product = await workUnitFor(item(), { cfg: {}, stateRoot: tmpRoot(), stage: 'executing', operation: 'implement-item', worktree: '/wt' });
  assert.equal(product.unitData.capability, step.unitData.capability);
});

test('an operation Unit without stateRoot is refused', async () => {
  await assert.rejects(() => workUnitFor(item(), { cfg: {}, stage: 'planning', operation: 'validate-plan' }), RunnerConfigError);
});

test('empty feedback adds no feedback section to an operation Unit', async () => {
  const { unitData } = await workUnitFor(item(), { cfg: {}, stateRoot: tmpRoot(), stage: 'planning', operation: 'validate-plan', feedback: { answer: ' ', reason: '' } });
  assert.equal(unitData.objective, 'Execute planning.validate-plan operation');
});

test('an item without an id is refused', async () => {
  await assert.rejects(() => workUnitFor(item({ id: undefined }), { cfg: {}, worktree: '/wt' }), RunnerConfigError);
});
