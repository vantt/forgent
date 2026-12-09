// src/state/domain-registry.mjs — the Work-lifecycle domain registry
//
// A domain's registry.yaml declares what a Work item of that domain needs that is
// NOT a sequence of steps: status layer b/c names, park reasons, classification
// vocabulary, role graph, worktree policy. The steps a Work item walks, the skill
// and operations each step offers, and the legal step moves live in the domain's
// Workflow definition (domains/<domain>/workflows/*.yaml, src/workflow/definition.mjs);
// the helpers here only resolve a Work item's domain + kind to that Workflow.
//
// Architecture guard: kernel layer — may import src/workflow/{definition,steps}.mjs
// (also kernel) but nothing above it.

import fs from 'node:fs';
import { validateWorkflow } from '../workflow/definition.mjs';
import { domainCatalog, readCompiledDomain } from '../util/domain-dirs.mjs';
import {
  walkableSteps,
  stepForPhase as workflowStepForPhase,
  stepsForPhases,
  resolveStepAlias,
  isLegalStepMove as workflowIsLegalStepMove,
  skillForStep as workflowSkillForStep,
  taskSpecForStep as workflowTaskSpecForStep,
  operationsForStep as workflowOperationsForStep,
} from '../workflow/steps.mjs';

/** The domain every item without an explicit `domain` field belongs to. */
export const DEFAULT_DOMAIN = 'coding';

function deepFreezeEdges(roleGraph) {
  if (!roleGraph || typeof roleGraph !== 'object') return;
  if (Array.isArray(roleGraph.roles)) Object.freeze(roleGraph.roles);
  if (roleGraph.edges && typeof roleGraph.edges === 'object') {
    const frozenByArray = new Map();
    for (const key of Object.keys(roleGraph.edges)) {
      const origArr = roleGraph.edges[key];
      if (!Array.isArray(origArr)) continue;
      if (frozenByArray.has(origArr)) {
        roleGraph.edges[key] = frozenByArray.get(origArr);
      } else {
        const frozenArr = Object.freeze(origArr.map((e) => Object.freeze({ ...e })));
        frozenByArray.set(origArr, frozenArr);
        roleGraph.edges[key] = frozenArr;
      }
    }
    Object.freeze(roleGraph.edges);
  }
  Object.freeze(roleGraph);
}

function freezeRegistryData(registryData) {
  deepFreezeEdges(registryData.roleGraph);
  if (registryData.statusLayerB) Object.freeze(registryData.statusLayerB);
  if (registryData.statusLayerC) {
    for (const layerC of Object.values(registryData.statusLayerC)) {
      for (const entry of Object.values(layerC.names ?? {})) Object.freeze(entry);
      if (layerC.names) Object.freeze(layerC.names);
      if (layerC.defaults) Object.freeze(layerC.defaults);
      Object.freeze(layerC);
    }
    Object.freeze(registryData.statusLayerC);
  }
  if (registryData.parkReason) Object.freeze(registryData.parkReason);
  if (registryData.classification) {
    if (Array.isArray(registryData.classification.kind)) Object.freeze(registryData.classification.kind);
    if (Array.isArray(registryData.classification.risk)) Object.freeze(registryData.classification.risk);
    Object.freeze(registryData.classification);
  }
}

/**
 * Layer a: the fixed platform status set, one category per status. No domain may regroup them.
 * `doing` is derived from a claim and never written; it still has a category for display.
 * The category is a stored snapshot, never a decision input.
 */
export const STATUS_LAYER_A = Object.freeze({
  backlog: 'backlog',
  todo: 'todo',
  doing: 'in-progress',
  'awaiting-human': 'in-progress',
  'awaiting-approval': 'review',
  blocked: 'in-progress',
  paused: 'in-progress',
  wontfix: 'canceled',
  delivered: 'completed',
  done: 'completed',
});

/** The closed root stage list; Clarify belongs to intake and is never stored. */
export const ROOT_STAGES = Object.freeze([
  'init',
  'discover',
  'exploring',
  'plan',
  'execute',
  'retrospective',
  'cleanup',
]);

/** A workflow step `phase` mapped onto the root stage list (the old `clarify` phase is the root Exploring stage). */
export const PHASE_TO_ROOT_STAGE = Object.freeze({
  clarify: 'exploring',
  discover: 'discover',
  plan: 'plan',
  execute: 'execute',
});

/** The root stage a workflow `phase` plays, or `undefined`. */
export function rootStageForPhase(phase) {
  return PHASE_TO_ROOT_STAGE[phase];
}

/** Layer-b names of `domain`: its `statusLayerB` keys, or the layer-a names when it declares none. */
export function layerBNames(domain) {
  return Object.keys(domain?.statusLayerB ?? STATUS_LAYER_A);
}

/** The layer-a status that layer-b name `bName` points at in `domain`, or `undefined`. */
export function layerAStatusForB(domain, bName) {
  if (!domain?.statusLayerB) return Object.hasOwn(STATUS_LAYER_A, bName) ? bName : undefined;
  return Object.hasOwn(domain.statusLayerB, bName) ? domain.statusLayerB[bName] : undefined;
}

/** The layer-b name that layer-c id `cId` of `workType` points at in `domain`; a workType with no layer c reads layer b. */
export function layerBForC(domain, workType, cId) {
  const names = domain?.statusLayerC?.[workType]?.names;
  if (!names) return layerAStatusForB(domain, cId) === undefined ? undefined : cId;
  return Object.hasOwn(names, cId) ? names[cId].b : undefined;
}

/** The default layer-c id for a position (layer-a `status`) of `workType`; with no layer c, the status name itself. */
export function defaultCForPosition(domain, workType, status) {
  const defaults = domain?.statusLayerC?.[workType]?.defaults;
  return defaults ? defaults[status] : status;
}

function layerError(domainName, message) {
  return new Error(`domain registry "${domainName}": ${message}`);
}

/**
 * Load-time checks for a domain's layer b and c: every mapping key names a known status
 * (layer a for b, layer b for c) and every position of a workType with layer c has a default c.
 */
export function validateStatusLayers(domainName, registryData) {
  const { statusLayerB, statusLayerC } = registryData;
  for (const [bName, status] of Object.entries(statusLayerB ?? {})) {
    if (!Object.hasOwn(STATUS_LAYER_A, status)) {
      throw layerError(domainName, `statusLayerB "${bName}" points at unknown status "${status}"`);
    }
  }
  const bToStatus = (b) => layerAStatusForB({ statusLayerB }, b);
  for (const [workType, layerC] of Object.entries(statusLayerC ?? {})) {
    const names = layerC?.names ?? {};
    const defaults = layerC?.defaults ?? {};
    for (const [cId, entry] of Object.entries(names)) {
      if (bToStatus(entry?.b) === undefined) {
        throw layerError(domainName, `statusLayerC ${workType}/${cId} points at unknown layer-b name "${entry?.b}"`);
      }
    }
    for (const key of Object.keys(defaults)) {
      if (!Object.hasOwn(STATUS_LAYER_A, key)) {
        throw layerError(domainName, `statusLayerC ${workType} default key "${key}" is not a known status`);
      }
    }
    for (const status of Object.keys(STATUS_LAYER_A)) {
      if (status === 'doing') continue; // derived from the claim, never a stored position
      const cId = defaults[status];
      if (cId === undefined) throw layerError(domainName, `statusLayerC ${workType} has no default c for position "${status}"`);
      if (!Object.hasOwn(names, cId)) throw layerError(domainName, `statusLayerC ${workType} default for "${status}" names unknown c "${cId}"`);
      if (names[cId].retired) throw layerError(domainName, `statusLayerC ${workType} default for "${status}" names retired c "${cId}"`);
      if (bToStatus(names[cId].b) !== status) {
        throw layerError(domainName, `statusLayerC ${workType} default "${cId}" does not map to status "${status}"`);
      }
    }
  }
}

// Each domain's registry.yaml and workflows/*.yaml are compiled to domains/<d>/compiled.json
// (scripts/build-domain-registry.mjs) and this module reads that file at import time, so a YAML typo
// cannot take down every verb and hook; `fgos doctor` (domain-registry-compiled) and a test report a
// compiled file that is stale or whose YAML does not parse.
function loadDomainsFromDisk() {
  const domains = {};
  for (const { name, compiledPath } of domainCatalog().domains) {
    if (!fs.existsSync(compiledPath)) continue;

    const { registry: registryData = {}, workflows: rawWorkflows = {} } = readCompiledDomain(compiledPath);
    const workflows = {};
    for (const [workflowName, raw] of Object.entries(rawWorkflows)) workflows[workflowName] = validateWorkflow(raw);

    validateStatusLayers(name, registryData);
    freezeRegistryData(registryData);
    domains[name] = Object.freeze({
      ...registryData,
      workflows: Object.freeze(workflows),
      defaultWorkflow: registryData.defaultWorkflow || 'feature',
      workflowFor: Object.freeze(registryData.workflowFor || {}),
    });
  }
  return domains;
}

/** Build a one-workflow fixture domain from a compact step list. */
function fixtureWorkflow(id, steps, { transitions = [], statusSkills } = {}) {
  return validateWorkflow({
    id,
    steps: steps.map(({ id: stepId, phase }) => ({ id: stepId, phase })),
    transitions,
    ...(statusSkills ? { statusSkills } : {}),
  });
}

const loadedDomains = loadDomainsFromDisk();

export const DOMAINS = Object.freeze({
  ...loadedDomains,
  // Illustrative, disposable fixture domains: they exist to prove the Work
  // lifecycle reads steps, phases and status tables from a domain generically
  // instead of a coding-specific literal. None of them loads a skill.
  synthetic: Object.freeze({
    workflows: Object.freeze({
      main: fixtureWorkflow('synthetic/main', [{ id: 'assembling', phase: 'execute' }]),
    }),
    defaultWorkflow: 'main',
    workflowFor: Object.freeze({}),
    worktreeBacked: false,
  }),
  triage: Object.freeze({
    workflows: Object.freeze({
      main: fixtureWorkflow(
        'triage/main',
        [
          { id: 'triage', phase: 'clarify' },
          { id: 'shaping', phase: 'plan' },
          { id: 'assembling', phase: 'execute' },
        ],
        {
          transitions: [
            { from: 'triage', to: 'assembling' },
            { from: 'triage', to: 'shaping' },
            { from: 'shaping', to: 'assembling' },
          ],
        },
      ),
    }),
    defaultWorkflow: 'main',
    workflowFor: Object.freeze({}),
    worktreeBacked: false,
  }),
  // A second production-shaped domain: it carries a retrospective status skill and a
  // fieldSchema, proving those generalize beyond coding.
  'fixture-marketing': Object.freeze({
    workflows: Object.freeze({
      main: fixtureWorkflow(
        'fixture-marketing/main',
        [
          { id: 'clarify', phase: 'clarify' },
          { id: 'decompose', phase: 'plan' },
          { id: 'executing', phase: 'execute' },
        ],
        {
          transitions: [
            { from: 'clarify', to: 'executing' },
            { from: 'clarify', to: 'decompose' },
            { from: 'decompose', to: 'executing' },
          ],
          statusSkills: { retrospective: { skill: 'fgos-fixture-retro' } },
        },
      ),
    }),
    defaultWorkflow: 'main',
    workflowFor: Object.freeze({}),
    worktreeBacked: false,
    // Layer b of its own: `rejected` and `cancelled` are its names for the platform `wontfix`.
    statusLayerB: Object.freeze({
      todo: 'todo',
      'in-production': 'todo',
      'awaiting-human': 'awaiting-human',
      'awaiting-approval': 'awaiting-approval',
      blocked: 'blocked',
      rejected: 'wontfix',
      cancelled: 'wontfix',
      wontfix: 'wontfix',
    }),
    fieldSchema: Object.freeze({ campaign: 'string', budget: 'number' }),
  }),
});

/**
 * The domain vocabulary `fgos-clarifying` classifies against: every directory under `domains/` (so a domain with
 * no compiled workflow, such as `marketing` or `council`, is still named) followed by every other `DOMAINS` key
 * (the test-only fixture domains, which have no `domains/` directory). `DOMAINS` stays the set that can run Work.
 */
export function clarifyingDomainVocabulary({ payloadRoot } = {}) {
  const names = domainCatalog(payloadRoot ? { payloadRoot } : undefined).domains.map((d) => d.name);
  return Object.freeze([...names, ...Object.keys(DOMAINS).filter((k) => !names.includes(k))]);
}

/**
 * Resolve a (possibly absent or unrecognized) domain name to a real key in
 * `DOMAINS`. Absent reads as `DEFAULT_DOMAIN` silently (every legacy item has no
 * `domain`); an unrecognized value also folds to the default but reports itself
 * through `onUnrecognized` or one `console.warn`. Never throws.
 */
export function resolveDomainName(name, { onUnrecognized } = {}) {
  if (name === undefined || name === null) return DEFAULT_DOMAIN;
  if (Object.hasOwn(DOMAINS, name)) return name;
  if (typeof onUnrecognized === 'function') {
    onUnrecognized(name);
  } else {
    console.warn(`fgos: unrecognized domain "${name}" — folding to "${DEFAULT_DOMAIN}".`);
  }
  return DEFAULT_DOMAIN;
}

/** Resolve straight to the domain's registry entry — never `undefined`. */
export function getDomain(name, opts) {
  return DOMAINS[resolveDomainName(name, opts)];
}

/**
 * The domain's Workflow for a Work item of `kind` — `workflowFor[kind]` or the
 * domain's default. Folds an unknown kind to the default; `undefined` only when
 * the domain declares no workflow at all.
 */
export function resolveWorkflow(domain, kind) {
  if (!domain?.workflows) return undefined;
  const name = (kind !== undefined && domain.workflowFor?.[kind]) || domain.defaultWorkflow;
  return domain.workflows[name] ?? domain.workflows[domain.defaultWorkflow];
}

/** Step ids a Work item of `kind` can be at in `domain`. */
export function domainSteps(domain, kind) {
  return walkableSteps(resolveWorkflow(domain, kind));
}

/** The first step playing `phase` (clarify | discover | plan | execute) for a Work item of `kind`. */
export function stepForPhase(domain, phase, kind) {
  return workflowStepForPhase(resolveWorkflow(domain, kind), phase);
}

/** The steps `fgos discover` can act on: the clarify-phase step plus every discover-phase step. */
export function discoverableSteps(domain, kind) {
  return stepsForPhases(resolveWorkflow(domain, kind), ['clarify', 'discover']);
}

/**
 * The step a Work item is treated as being at, whether or not a step was ever
 * written: its recorded `workflowStep` (an older name resolved through the
 * workflow's aliases) or the workflow's execute-phase step.
 */
export function effectiveStep(item, domain) {
  const wf = resolveWorkflow(domain, item.kind);
  if (item.workflowStep !== undefined) return resolveStepAlias(wf, item.workflowStep);
  return workflowStepForPhase(wf, 'execute');
}

/** Whether a Work item of `kind` may move from step `from` to step `to`. */
export function isLegalStepMove(domain, kind, from, to) {
  return workflowIsLegalStepMove(resolveWorkflow(domain, kind), from, to);
}

/** Skill a session should load for a step (or a status handled by a skill); null when none. */
export function skillForStep(domain, stepOrStatus, kind) {
  return workflowSkillForStep(resolveWorkflow(domain, kind), stepOrStatus);
}

/** `{ skill, taskSpec }` for a step or status; either may be null. */
export function bundleForStep(domain, stepOrStatus, kind) {
  const wf = resolveWorkflow(domain, kind);
  return {
    skill: workflowSkillForStep(wf, stepOrStatus),
    taskSpec: workflowTaskSpecForStep(wf, stepOrStatus),
  };
}

/** Operations legal at a step for a Work item of `kind`. Never throws; [] when none. */
export function operationsForStep(domain, step, kind) {
  if (!step) return Object.freeze([]);
  return workflowOperationsForStep(resolveWorkflow(domain, kind), step, {
    defaultRole: domain?.roleGraph?.defaultRole || 'implementer',
  });
}

/** `domain`'s own `roleGraph`, or `undefined` when it declares none. */
export function roleGraphFor(domain) {
  return domain?.roleGraph;
}

/** `domain`'s own `workerContract` path, or `undefined` when it declares none. */
export function workerContractFor(domain) {
  return domain?.workerContract;
}

/** Legal call edges for `fromRole` at `step` within `domain`'s roleGraph; always an array. */
export function legalCallEdges(domain, step, fromRole) {
  const edgesForStep = domain?.roleGraph?.edges?.[step];
  if (!Array.isArray(edgesForStep)) return [];
  return edgesForStep.filter((edge) => edge.from === fromRole);
}

/** The category of layer-a `status` from the fixed table, or `undefined` for a name outside it. */
export function statusCategoryFor(status) {
  return Object.hasOwn(STATUS_LAYER_A, status) ? STATUS_LAYER_A[status] : undefined;
}

/** The stop-reason a park `status` represents in `domain`'s parkReason table, or `undefined`. */
export function parkReasonForStatus(domain, status) {
  return domain?.parkReason?.[status];
}

/** The vocabulary `field` ('kind' | 'risk') may take in `domain`'s classification, or `undefined`. */
export function classificationVocabulary(domain, field) {
  return domain?.classification?.[field];
}
