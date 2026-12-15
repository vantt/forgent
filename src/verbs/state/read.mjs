import path from 'node:path';
import { listWork, graphMetrics, graphWhatIf, staleDoingAdvisory, stalePostDeliveryAdvisory, StoreError } from '../../state/store.mjs';
import { DEFAULT_DOMAIN, resolveDomainName, operationsForStep, getDomain, effectiveStep } from '../../state/domain-registry.mjs';
import { executionOp } from '../../native/execution-door.mjs';
import { isResolvedStatus } from '../../state/frontier.mjs';
import { paginate } from '../../state/cursor.mjs';
import { computeAwaitingContext } from '../../state/awaiting-context.mjs';
import { gateShow } from '../../native/human-gate-door.mjs';

export function graphUseCase({ dir }, { whatIfId } = {}) {
  if (whatIfId !== undefined) return graphWhatIf(dir, whatIfId);
  return graphMetrics(dir);
}

export function workflowUseCase(_ctx, { step, domain = DEFAULT_DOMAIN, workflow } = {}) {
  if (!step) {
    throw new StoreError('validation', 'workflow operations requires --step <step>');
  }
  const ops = operationsForStep(getDomain(domain), step, workflow);
  return {
    domain: resolveDomainName(domain),
    workflow: workflow || 'feature',
    step,
    operations: ops,
  };
}

export async function staleUseCase({ dir, repoRoot, cleanupTtlDays }, { reconcile = false } = {}) {
  const doing = staleDoingAdvisory(dir);
  const postDelivery = stalePostDeliveryAdvisory(dir, { ttlDays: cleanupTtlDays });
  // The host reads which runs lost their dispatch process and, with `reconcile`, records the verdict in run.json.
  const { orphans } = await executionOp('stale-runs', { fgosDir: dir, reconcile: Boolean(reconcile) }, { cwd: repoRoot });
  const orphanedRuns = orphans.map(({ runDir, ...row }) => ({ ...row, runDir: path.relative(repoRoot, runDir) }));
  return { ...doing, postDelivery, orphanedRuns, reconciled: Boolean(reconcile) };
}

export function parseListFlag(value) {
  if (value === undefined || value === true) return [];
  return value
    .split(',')
    .map((s) => s.trim())
    .filter(Boolean);
}

/**
 * The human gate door's state of Work items, read once: item id to `{pending[], granted[]}` (each entry names the
 * gate's ref; a pending one its q- id, a granted one its source, q- id and answer route). `work` reads one item.
 * Display only: nothing decides from it, and a door that cannot answer (no host, no repository) gives null.
 */
export function gateStateOfWork(dir, work) {
  let subjects;
  try {
    subjects = gateShow(work ? { work } : {}, { dir }).subjects;
  } catch {
    return null;
  }
  const byWork = new Map();
  for (const subject of subjects) {
    const id = /^work:([^#]+)/.exec(subject.ref)?.[1];
    if (!id) continue;
    const state = byWork.get(id) ?? { pending: [], granted: [] };
    state.pending.push(...subject.pending.map((p) => ({ ref: subject.ref, askId: p.askId })));
    state.granted.push(...subject.grants.map((g) => ({ ref: subject.ref, source: g.source, ...(g.askId ? { askId: g.askId } : {}), ...(g.via ? { via: g.via } : {}), at: g.at })));
    byWork.set(id, state);
  }
  return byWork;
}

const withGate = (work, gates) =>
  gates
    ? Object.fromEntries(Object.entries(work).map(([id, item]) => [id, gates.has(id) ? { ...item, gate: gates.get(id) } : item]))
    : work;

export function withStepEffective(item) {
  return { ...item, workflowStepEffective: effectiveStep(item, getDomain(item.domain)) };
}

function childrenOf(view, id) {
  return Object.values(view.work ?? {}).filter((w) => w.parent === id);
}

const ALLOWED_ID_FIELDS = new Set([
  'workflowStep', 'status', 'holder', 'title', 'docsRef',
  'verify', 'parent', 'id', 'domain', 'kind', 'risk', 'tier',
]);

const scopedByIds = (section, idSet) =>
  section ? Object.fromEntries(Object.entries(section).filter(([id]) => idSet.has(id))) : {};

const scopeSideLogsTo = (view, idSet) => ({
  ...view,
  decisions: (view.decisions ?? []).filter((d) => idSet.has(d.id)),
  discovery: scopedByIds(view.discovery, idSet),
  gates: scopedByIds(view.gates, idSet),
  settlements: scopedByIds(view.settlements, idSet),
  outcomes: scopedByIds(view.outcomes, idSet),
  learnings: scopedByIds(view.learnings, idSet),
  decisionsById: scopedByIds(view.decisionsById, idSet),
});

export function listUseCase({ dir }, { id, fields, all = false, cursor, limit } = {}) {
  const rawView = listWork(dir);

  if (id !== undefined) {
    if (!id || typeof id !== 'string') {
      throw new StoreError('validation', 'list --id requires a non-empty work id');
    }
    const item = rawView.work[id];
    if (!item) {
      throw new StoreError('validation', `list: work "${id}" not found.`);
    }
    if (fields !== undefined) {
      const fieldList = Array.isArray(fields) ? fields : parseListFlag(fields);
      if (fieldList.length === 0) {
        throw new StoreError('validation', 'list --fields requires a non-empty comma-separated list of field names.');
      }
      for (const f of fieldList) {
        if (!ALLOWED_ID_FIELDS.has(f)) {
          throw new StoreError('validation', `list --fields: unknown field "${f}". Allowed fields: ${Array.from(ALLOWED_ID_FIELDS).join(', ')}.`);
        }
      }
      const fullItem = withStepEffective(item);
      const filteredItem = {};
      for (const f of fieldList) {
        if (fullItem[f] !== undefined) {
          filteredItem[f] = fullItem[f];
        }
      }
      const {
        decisions, discovery, gates, settlements, outcomes,
        learnings, decisionsById, callThreads,
        ...restView
      } = rawView;
      const singleView = {
        ...restView,
        work: { [id]: filteredItem },
      };
      if (item.status === 'awaiting-human') {
        const ctx = computeAwaitingContext(singleView, id);
        if (ctx) return { ...singleView, awaitingContext: { [id]: ctx } };
      }
      return singleView;
    }

    const scopedById = (section) => (section?.[id] !== undefined ? { [id]: section[id] } : {});
    const singleView = {
      ...rawView,
      work: withGate({ [id]: withStepEffective(item) }, gateStateOfWork(dir, id)),
      decisions: (rawView.decisions ?? []).filter((d) => d.id === id),
      discovery: scopedById(rawView.discovery),
      gates: scopedById(rawView.gates),
      settlements: scopedById(rawView.settlements),
      outcomes: scopedById(rawView.outcomes),
      learnings: scopedById(rawView.learnings),
      decisionsById: scopedById(rawView.decisionsById),
      callThreads: scopedById(rawView.callThreads),
    };
    if (item.status === 'awaiting-human') {
      const ctx = computeAwaitingContext(singleView, id);
      if (ctx) return { ...singleView, awaitingContext: { [id]: ctx } };
    }
    return singleView;
  }

  const showAll = Boolean(all);
  const filteredWork = showAll
    ? rawView.work
    : Object.fromEntries(Object.entries(rawView.work).filter(([, item]) => !isResolvedStatus(item)));
  const view = {
    ...rawView,
    work: Object.fromEntries(Object.entries(filteredWork).map(([itemId, item]) => [itemId, withStepEffective(item)])),
  };

  if (!showAll) {
    const isHideableChild = (item) =>
      item.parent !== undefined && item.parent !== null && item.parent in view.work && item.status !== 'awaiting-human';
    view.work = Object.fromEntries(
      Object.entries(view.work)
        .filter(([, item]) => !isHideableChild(item))
        .map(([itemId, item]) => {
          const children = childrenOf(rawView, itemId);
          if (children.length === 0) return [itemId, item];
          const done = children.filter((w) => w.status === 'done').length;
          return [itemId, { ...item, childProgress: { done, total: children.length } }];
        }),
    );
  }

  // Read once for the listed set.
  view.work = withGate(view.work, gateStateOfWork(dir));

  const awaitingContext = {};
  for (const item of Object.values(view.work)) {
    if (item.status !== 'awaiting-human') continue;
    const ctx = computeAwaitingContext(view, item.id);
    if (ctx) awaitingContext[item.id] = ctx;
  }
  const base = Object.keys(awaitingContext).length > 0 ? { ...view, awaitingContext } : view;

  if (cursor === undefined && limit === undefined) {
    if (showAll) return base;
    return scopeSideLogsTo(base, new Set(Object.keys(base.work)));
  }
  const entries = Object.entries(view.work).map(([itemId, item]) => ({ id: itemId, item }));
  const { items: pagedEntries, nextCursor } = paginate(entries, { cursor, limit, order: 'list-work-v1' });
  const workPage = Object.fromEntries(pagedEntries.map(({ id: itemId, item }) => [itemId, item]));
  const scoped = scopeSideLogsTo(base, new Set(pagedEntries.map(({ id: itemId }) => itemId)));
  return { ...scoped, work: { items: workPage, nextCursor } };
}

