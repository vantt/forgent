import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import path from 'node:path';
import fs from 'node:fs';
import { fileURLToPath } from 'node:url';
import {
  DOMAINS,
  DEFAULT_DOMAIN,
  resolveDomainName,
  getDomain,
  resolveWorkflow,
  domainSteps,
  stepForPhase,
  discoverableSteps,
  effectiveStep,
  isLegalStepMove,
  skillForStep,
  bundleForStep,
  operationsForStep,
  parkReasonForStatus,
  statusCategoryFor,
  STATUS_LAYER_A,
  ROOT_STAGES,
  layerBNames,
  layerAStatusForB,
  layerBForC,
  defaultCForPosition,
  validateStatusLayers,
  classificationVocabulary,
  roleGraphFor,
  legalCallEdges,
} from '../../src/state/domain-registry.mjs';
import { resolveTaskSpecPath } from '../../src/runner/paths.mjs';
import { foldEvents } from '../../src/state/replay.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const FIXTURE_PATH = path.join(__dirname, '..', 'fixtures', 'phase1-events.jsonl');

test('DEFAULT_DOMAIN is "coding"', () => {
  assert.equal(DEFAULT_DOMAIN, 'coding');
});

test('DOMAINS has exactly four entries: "coding", "synthetic", "triage", and "fixture-marketing"', () => {
  assert.deepEqual(Object.keys(DOMAINS).sort(), ['coding', 'fixture-marketing', 'synthetic', 'triage']);
});

test('DOMAINS holds Work-lifecycle data only: no domain carries a stage graph of its own', () => {
  for (const [name, domain] of Object.entries(DOMAINS)) {
    for (const retired of ['stages', 'stepMap', 'transitions', 'skillMap', 'taskSpecMap', 'operationMap']) {
      assert.equal(Object.hasOwn(domain, retired), false, `${name} must not declare "${retired}"`);
    }
    assert.ok(domain.workflows && Object.keys(domain.workflows).length > 0, `${name} must declare a workflow`);
  }
});

test('DOMAINS is deeply frozen: the registry, each domain entry, and the Workflow data reject mutation', () => {
  assert.ok(Object.isFrozen(DOMAINS));
  assert.ok(Object.isFrozen(DOMAINS.coding));
  assert.ok(Object.isFrozen(DOMAINS.coding.workflows));
  const feature = DOMAINS.coding.workflows.feature;
  assert.ok(Object.isFrozen(feature));
  assert.ok(Object.isFrozen(feature.steps));
  assert.ok(Object.isFrozen(feature.steps[0]));
  assert.ok(Object.isFrozen(feature.transitions));
  assert.ok(Object.isFrozen(feature.transitions[0]));
  assert.ok(Object.isFrozen(feature.steps.find((s) => s.operations.length > 0).operations));
});

// --- the coding Workflow (domains/coding/workflows/feature.yaml) as the Work lifecycle reads it ---

test('coding/feature: the Work-walkable steps, in order — "clarify" is retired, "decompose" is only an alias', () => {
  const coding = getDomain('coding');
  assert.deepEqual(domainSteps(coding), ['discovery', 'exploring', 'planning', 'executing']);
  assert.deepEqual(resolveWorkflow(coding).aliases, { decompose: 'planning' });
});

test('coding/feature: every walkable step plays a phase, and the phases resolve to the expected steps', () => {
  const coding = getDomain('coding');
  assert.equal(stepForPhase(coding, 'clarify'), undefined);
  assert.equal(stepForPhase(coding, 'discover'), 'discovery');
  assert.equal(stepForPhase(coding, 'plan'), 'planning');
  assert.equal(stepForPhase(coding, 'execute'), 'executing');
  assert.deepEqual(discoverableSteps(coding), ['discovery', 'exploring']);
});

test('coding/feature: legal step moves are exactly the Workflow transitions; a clear discovery may skip exploring', () => {
  const coding = getDomain('coding');
  assert.equal(isLegalStepMove(coding, undefined, 'discovery', 'exploring'), true);
  assert.equal(isLegalStepMove(coding, undefined, 'discovery', 'planning'), true);
  assert.equal(isLegalStepMove(coding, undefined, 'exploring', 'planning'), true);
  assert.equal(isLegalStepMove(coding, undefined, 'planning', 'executing'), true);
  assert.equal(isLegalStepMove(coding, undefined, 'executing', 'planning'), false);
  assert.equal(isLegalStepMove(coding, undefined, 'discovery', 'executing'), false);
});

test('effectiveStep returns the recorded step as-is, resolves an older name, and defaults to the execute step when absent', () => {
  const coding = getDomain('coding');
  assert.equal(effectiveStep({ workflowStep: 'planning' }, coding), 'planning');
  assert.equal(effectiveStep({ workflowStep: 'decompose' }, coding), 'planning');
  assert.equal(effectiveStep({}, coding), 'executing');
  assert.equal(effectiveStep({}, getDomain('triage')), 'assembling');
});

test('skillForStep resolves each coding step to its skill, a status handled by a skill, and null otherwise', () => {
  const coding = getDomain('coding');
  assert.equal(skillForStep(coding, 'discovery'), 'fgos-coding-discovering');
  assert.equal(skillForStep(coding, 'exploring'), 'fgos-coding-exploring');
  assert.equal(skillForStep(coding, 'planning'), 'fgos-coding-planning');
  assert.equal(skillForStep(coding, 'executing'), 'fgos-coding-implement');
  assert.equal(skillForStep(coding, 'retrospective'), 'fgos-coding-knowledge');
  assert.equal(skillForStep(coding, 'no-such-step'), null);
  assert.equal(skillForStep(getDomain('synthetic'), 'assembling'), null);
});

test('skillForStep on a domain with no retrospective status skill returns null (synthetic, triage); fixture-marketing has its own', () => {
  assert.equal(skillForStep(getDomain('synthetic'), 'retrospective'), null);
  assert.equal(skillForStep(getDomain('triage'), 'retrospective'), null);
  assert.equal(skillForStep(getDomain('fixture-marketing'), 'retrospective'), 'fgos-fixture-retro');
});

test('bundleForStep resolves {skill, taskSpec} for a step or a status', () => {
  const coding = getDomain('coding');
  assert.deepEqual(bundleForStep(coding, 'executing'), { skill: 'fgos-coding-implement', taskSpec: 'implement-item' });
  assert.deepEqual(bundleForStep(coding, 'planning'), { skill: 'fgos-coding-planning', taskSpec: 'shape-plan' });
  assert.deepEqual(bundleForStep(coding, 'retrospective'), { skill: 'fgos-coding-knowledge', taskSpec: 'compound-learn' });
  assert.deepEqual(bundleForStep(coding, 'no-such-step'), { skill: null, taskSpec: null });
});

test('operationsForStep resolves the explicit operations a step declares, primary first', () => {
  const coding = getDomain('coding');
  assert.deepEqual(operationsForStep(coding, 'planning').map((o) => o.id), ['shape-plan', 'validate-plan', 'scout-blast-radius', 'resolve-question']);
  assert.deepEqual(operationsForStep(coding, 'discovery').map((o) => o.id), ['judge-ambiguity', 'resolve-question']);
  assert.deepEqual(operationsForStep(coding, 'exploring').map((o) => o.id), ['lock-decisions', 'answer-question', 'resolve-question']);
  assert.deepEqual(
    operationsForStep(coding, 'executing').map((o) => o.id),
    ['implement-item', 'review-item', 'fix-verify-red', 'scoped-subtask', 'scout-blast-radius', 'resolve-question'],
  );
  assert.equal(operationsForStep(coding, 'planning').find((o) => o.primary).id, 'shape-plan');
});

test('operationsForStep carries the role, reason, skills, dispatch mode and policy each operation declares', () => {
  const coding = getDomain('coding');
  const validate = operationsForStep(coding, 'planning').find((o) => o.id === 'validate-plan');
  assert.equal(validate.role, 'reviewer');
  assert.equal(validate.reason, 'review');
  assert.deepEqual(validate.skills, ['fgos-coding-validating']);
  assert.deepEqual(validate.policy, { rigor: 'standard' });
  const answer = operationsForStep(coding, 'exploring').find((o) => o.id === 'answer-question');
  assert.equal(answer.dispatch, 'human-only');
});

test('operationsForStep returns [] for a step with no operations and no skill, an unknown step, or no step, and never throws', () => {
  assert.deepEqual(operationsForStep(getDomain('synthetic'), 'assembling'), []);
  assert.deepEqual(operationsForStep(getDomain('coding'), 'no-such-step'), []);
  assert.deepEqual(operationsForStep(getDomain('coding'), undefined), []);
  assert.deepEqual(operationsForStep(undefined, 'planning'), []);
});

// --- fixture domains prove the lifecycle reads phases generically, not a coding literal ---

test('DOMAINS.triage maps exploring/plan/execute phases under non-coding step names', () => {
  const triage = getDomain('triage');
  assert.deepEqual(domainSteps(triage), ['triage', 'shaping', 'assembling']);
  assert.equal(stepForPhase(triage, 'exploring'), 'triage');
  assert.equal(stepForPhase(triage, 'plan'), 'shaping');
  assert.equal(stepForPhase(triage, 'execute'), 'assembling');
  assert.deepEqual(discoverableSteps(triage), ['triage']);
  assert.equal(isLegalStepMove(triage, undefined, 'triage', 'assembling'), true);
  assert.equal(isLegalStepMove(triage, undefined, 'triage', 'shaping'), true);
  assert.equal(isLegalStepMove(triage, undefined, 'shaping', 'assembling'), true);
  assert.equal(isLegalStepMove(triage, undefined, 'assembling', 'triage'), false);
});

test('DOMAINS.synthetic declares exactly one step, the execute step, and no legal move', () => {
  const synthetic = getDomain('synthetic');
  assert.deepEqual(domainSteps(synthetic), ['assembling']);
  assert.equal(stepForPhase(synthetic, 'execute'), 'assembling');
  assert.equal(stepForPhase(synthetic, 'clarify'), undefined);
  assert.equal(stepForPhase(synthetic, 'plan'), undefined);
  assert.deepEqual(resolveWorkflow(synthetic).transitions, []);
  assert.equal(synthetic.worktreeBacked, false);
});

test('adding fixture domains leaves DOMAINS.coding unchanged', () => {
  const coding = getDomain('coding');
  assert.equal(coding.worktreeBacked, true);
  assert.equal(coding.workerContract, '.agents/skills/_shared/coding-worker-contract.md');
  assert.equal(coding.defaultWorkflow, 'feature');
});

test('statusCategoryFor reads one category per status from the fixed layer-a table, the same for every domain', () => {
  assert.equal(statusCategoryFor('blocked'), 'in-progress');
  assert.equal(statusCategoryFor('paused'), 'in-progress');
  assert.equal(statusCategoryFor('delivered'), 'completed');
  assert.equal(statusCategoryFor('wontfix'), 'canceled');
  assert.equal(statusCategoryFor('retrospective'), undefined);
});

test('the root stage list is closed, never stores clarify, and is the one list the workflow loader checks', () => {
  assert.deepEqual([...ROOT_STAGES], ['init', 'discover', 'exploring', 'plan', 'execute', 'retrospective', 'cleanup']);
  assert.equal(ROOT_STAGES.includes('clarify'), false);
});

test('a layer-a status with no layer-b name falls back to its layer-a name in both layer helpers (fixture-marketing done)', () => {
  const marketing = getDomain('fixture-marketing');
  assert.equal(layerAStatusForB(marketing, 'done'), 'done');
  assert.equal(layerBForC(marketing, 'feature', defaultCForPosition(marketing, 'feature', 'done')), 'done');
  assert.equal(layerAStatusForB(marketing, 'todo'), 'todo');
  assert.equal(layerAStatusForB(marketing, 'in-production'), 'todo');
  assert.ok(layerBNames(marketing).includes('done'));
});

test("coding's layer b names point at layer-a statuses, and a domain without layer b reads layer a", () => {
  const coding = getDomain('coding');
  assert.equal(layerAStatusForB(coding, 'proposed'), 'backlog');
  assert.equal(layerAStatusForB(coding, 'parked'), 'backlog');
  assert.equal(layerAStatusForB(coding, 'in-flight'), 'todo');
  assert.equal(layerAStatusForB(coding, 'dropped'), 'wontfix');
  assert.equal(layerAStatusForB(getDomain('synthetic'), 'blocked'), 'blocked');
  assert.equal(layerBForC(coding, 'feature', 'parked'), 'parked');
  assert.equal(defaultCForPosition(coding, 'feature', 'todo'), 'todo');
});

test('load-time checks refuse an unknown layer-a target, an unknown layer-b target and a position without a default c', () => {
  assert.throws(() => validateStatusLayers('x', { statusLayerB: { a: 'nonsense' } }), /unknown status/);
  assert.throws(() => validateStatusLayers('x', { statusLayerC: { t: { names: { c1: { b: 'nonsense' } }, defaults: {} } } }), /unknown layer-b/);
  assert.throws(() => validateStatusLayers('x', { statusLayerC: { t: { names: {}, defaults: {} } } }), /no default c/);
  const names = Object.fromEntries(Object.keys(STATUS_LAYER_A).map((s) => [`c-${s}`, { b: s }]));
  const defaults = Object.fromEntries(Object.keys(STATUS_LAYER_A).filter((s) => s !== 'doing').map((s) => [s, `c-${s}`]));
  validateStatusLayers('x', { statusLayerC: { t: { names, defaults } } });
  assert.throws(() => validateStatusLayers('x', { statusLayerC: { t: { names, defaults: { ...defaults, todo: 'c-done' } } } }), /does not map/);
  assert.throws(() => validateStatusLayers('x', { statusLayerC: { t: { names: { ...names, 'c-todo': { b: 'todo', retired: true } }, defaults } } }), /retired/);
});

// --- domain resolution ---

test('resolveDomainName treats an absent domain (undefined or null) as the default, silently (no onUnrecognized call)', () => {
  let called = false;
  assert.equal(resolveDomainName(undefined, { onUnrecognized: () => { called = true; } }), DEFAULT_DOMAIN);
  assert.equal(resolveDomainName(null, { onUnrecognized: () => { called = true; } }), DEFAULT_DOMAIN);
  assert.equal(called, false);
});

test('resolveDomainName passes through a recognized domain name unchanged', () => {
  for (const name of Object.keys(DOMAINS)) assert.equal(resolveDomainName(name), name);
});

test('resolveDomainName folds an unrecognized domain to the default and never throws', () => {
  assert.equal(resolveDomainName('bogus', { onUnrecognized: () => {} }), DEFAULT_DOMAIN);
});

test('resolveDomainName reports an unrecognized domain via onUnrecognized when supplied, with the bad value', () => {
  const seen = [];
  resolveDomainName('bogus', { onUnrecognized: (bad) => seen.push(bad) });
  assert.deepEqual(seen, ['bogus']);
});

test('resolveDomainName falls back to a bare console.warn (never throws) when no onUnrecognized is supplied', () => {
  const original = console.warn;
  const calls = [];
  console.warn = (...args) => calls.push(args);
  try {
    assert.equal(resolveDomainName('bogus'), DEFAULT_DOMAIN);
    assert.equal(calls.length, 1);
    assert.match(calls[0][0], /bogus/);
  } finally {
    console.warn = original;
  }
});

test('getDomain resolves straight to the registry entry, folding an unrecognized name to coding', () => {
  assert.equal(getDomain('triage'), DOMAINS.triage);
  assert.equal(getDomain('bogus', { onUnrecognized: () => {} }), DOMAINS.coding);
  assert.equal(getDomain(undefined), DOMAINS.coding);
});

// --- status / park reason / classification (Work-lifecycle data in registry.yaml) ---

test('parkReasonForStatus resolves each of coding\'s three park statuses to its own reason', () => {
  assert.equal(parkReasonForStatus(DOMAINS.coding, 'blocked'), 'system-error');
  assert.equal(parkReasonForStatus(DOMAINS.coding, 'awaiting-human'), 'human-question');
  assert.equal(parkReasonForStatus(DOMAINS.coding, 'awaiting-approval'), 'natural-finish');
});

test('parkReasonForStatus is undefined for a non-park coding status, a domain with no table, or no domain at all', () => {
  assert.equal(parkReasonForStatus(DOMAINS.coding, 'todo'), undefined);
  assert.equal(parkReasonForStatus(DOMAINS.synthetic, 'blocked'), undefined);
  assert.equal(parkReasonForStatus(undefined, 'blocked'), undefined);
  assert.equal(parkReasonForStatus(null, 'blocked'), undefined);
});

test('coding declares a classification vocabulary for both kind and risk; a domain that declares none imposes none', () => {
  assert.deepEqual(classificationVocabulary(DOMAINS.coding, 'kind'), ['bug', 'chore', 'design', 'docs', 'feature', 'task']);
  assert.deepEqual(classificationVocabulary(DOMAINS.coding, 'risk'), ['light', 'standard', 'heavy']);
  assert.equal(classificationVocabulary(DOMAINS.synthetic, 'risk'), undefined);
  assert.equal(classificationVocabulary(undefined, 'kind'), undefined);
});

test('the role graph is keyed by step id and the legacy "decompose" key is gone', () => {
  const graph = roleGraphFor(DOMAINS.coding);
  assert.deepEqual(Object.keys(graph.edges).sort(), ['discovery', 'executing', 'exploring', 'planning']);
  assert.ok(legalCallEdges(DOMAINS.coding, 'planning', 'implementer').length > 0);
  assert.deepEqual(legalCallEdges(DOMAINS.coding, 'decompose', 'implementer'), []);
});

// --- task-spec paths ---

test('resolveTaskSpecPath resolves task spec paths for domains, core, and custom cwd', () => {
  assert.equal(resolveTaskSpecPath('coding', 'implement-item'), path.join('domains', 'coding', 'task-specs', 'implement-item.md'));
  assert.equal(resolveTaskSpecPath('coding', 'implement-item', '/app'), path.join('/app', 'domains', 'coding', 'task-specs', 'implement-item.md'));
  assert.equal(resolveTaskSpecPath('core', 'fgos-routing'), path.join('core', 'task-specs', 'fgos-routing.md'));
});

// --- replay ---

test('rebuild-determinism: the fixture log (zero domain events) rebuilds to the exact pre-retrofit view — no item gains a "domain" or step key', () => {
  const view = foldEvents(fs.readFileSync(FIXTURE_PATH, 'utf8').trim().split('\n').map(JSON.parse));
  for (const item of Object.values(view.work)) {
    assert.equal('domain' in item, false);
    assert.equal('workflowStep' in item, false);
    assert.equal('stage' in item, false);
  }
  assert.deepEqual(Object.keys(view.work), ['setup-repo', 'design-api', 'build-feature']);
});

// The Rust work-state reader keeps its own copy of each domain's entry step (a contract file
// it embeds at build time). It must name the same step the Workflows declare.
test('packages/work-state/contracts/domain-entry-steps.json matches the entry step of every domain Workflow', async () => {
  const fs = await import('node:fs');
  const contract = JSON.parse(fs.readFileSync(path.join(__dirname, '..', '..', 'packages', 'work-state', 'contracts', 'domain-entry-steps.json'), 'utf8'));
  const expected = {};
  for (const [name, domain] of Object.entries(DOMAINS)) {
    expected[name] = stepForPhase(domain, 'clarify') ?? domainSteps(domain)[0];
  }
  assert.deepEqual(contract, expected);
});

test('the clarifying vocabulary is exactly the domain directories plus the registry keys that have no directory', async () => {
  const { clarifyingDomainVocabulary, DOMAINS } = await import('../../src/state/domain-registry.mjs');
  const dirs = fs
    .readdirSync(path.join(__dirname, '..', '..', 'domains'), { withFileTypes: true })
    .filter((e) => e.isDirectory())
    .map((e) => e.name);
  const fixtures = Object.keys(DOMAINS).filter((k) => !dirs.includes(k));
  assert.deepEqual([...fixtures].sort(), ['fixture-marketing', 'synthetic', 'triage']);
  const vocab = clarifyingDomainVocabulary();
  assert.deepEqual([...vocab].sort(), [...new Set([...dirs, ...fixtures])].sort());
  assert.ok(vocab.includes('marketing') && vocab.includes('council'));
  assert.equal(new Set(vocab).size, vocab.length);
});

// The other half of the vocabulary: what the classifier does when nothing in it fits. Its task spec
// names the unsure verdict and its skill returns that same verdict, asking the person instead of
// guessing a domain — both texts read the vocabulary above rather than carrying a list of their own.
test('the unsure verdict the clarifying skill returns is the one its task spec names, and its callers ask the person instead of picking a domain', async () => {
  const { clarifyingDomainVocabulary } = await import('../../src/state/domain-registry.mjs');
  // Same reader as the vocabulary case above: a repo-relative path off this file, wrapped onto one line
  // so a sentence that a skill wraps across lines still matches as one sentence.
  const read = (rel) => fs.readFileSync(path.join(__dirname, '..', '..', rel), 'utf8').replace(/\s+/g, ' ');
  const spec = read(path.join('core', 'task-specs', 'fgos-clarifying.md'));
  const skill = read(path.join('core', 'skills', 'fgos-clarifying', 'SKILL.md'));

  // One verdict shape, named the same way on both sides: the null domain plus its unsure flag.
  for (const [side, text] of [['task spec', spec], ['skill', skill]]) {
    assert.ok(text.includes('domain: null'), `${side} does not name the null domain an unsure verdict carries`);
    assert.ok(text.includes('domainUnsure'), `${side} does not name the unsure verdict key`);
  }
  assert.match(spec, /when no domain fits, the unsure verdict `domain: null`, `domainUnsure: true` with a one-line question naming the candidate domains/);
  assert.match(skill, /return the unsure verdict `domain: null`, `domainUnsure: true`, plus a one-line `question` naming the candidate domains/);

  // The caller rule: an unsure verdict is asked, never resolved by defaulting to a domain.
  assert.match(skill, /Callers ask the person that one line and never assume `coding`/);
  assert.match(skill, /an unsure domain is asked as one line, never assumed/);

  // The candidates that question names are the compiled vocabulary, not a list written into the text.
  for (const [side, text] of [['task spec', spec], ['skill', skill]]) {
    assert.ok(text.includes('`domains/`'), `${side} does not name the domain directories the vocabulary is read from`);
  }
  const vocab = clarifyingDomainVocabulary();
  const named = skill
    .match(/every `domains\/` directory — today: (.*?) — plus/)?.[1]
    .match(/`[^`]+`/g)
    .map((s) => s.slice(1, -1));
  assert.ok(named?.length > 0, 'the skill no longer names the `domains/` directories it classifies against');
  for (const domain of named) {
    assert.ok(vocab.includes(domain), `the skill names \`${domain}\`, which is not in the clarifying vocabulary`);
  }
});
