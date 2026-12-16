// test/helpers/workflow-case-fixture.mjs — a conductor-shaped guide and helpers to put a case on a ledger, so a
// door is exercised over real ledger events and no worker. The ledger is written as the fixture data it is: one JSON
// line per event, `{ seq, ts, type, payload }`, in the case's run directory (the format the host's ledger reads,
// packages/workflow/rust/src/ledger/). The case is read back through the host (`fgos workflow status`).

import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { nativeDoor } from '../../scripts/lib/native-door.mjs';
import { makeFixtureDir } from './fixture-dir.mjs';
import { statusWorkflow } from './workflow-status.mjs';

/** A case's run directory, as the Execution crate names it. */
const runDirOf = (mainRoot, caseId) => nativeDoor().execution.runDirOf({ mainRoot, caseId });

export const FRAME = Object.freeze({ dispatches: 8, mutatingDispatches: 4, fallbackPerSeat: 2, deviationsBeforeAsk: 2, rigorFloor: 'standard' });

/**
 * A guide with a diagnostic milestone, two delivery milestones, a consent milestone and both kinds of decision point:
 * `conductorDefinition()` as the definition loader normalises it, frozen in
 * test/fixtures/workflow/conductor-case-fixture.normalised.json when the Node loader was retired (harden 5n). The
 * normalisation itself is proved by packages/workflow/rust/tests/definition.rs.
 */
const conductorWorkflow = () => JSON.parse(fs.readFileSync(new URL('../fixtures/workflow/conductor-case-fixture.normalised.json', import.meta.url), 'utf8'));

/** The guide's definition as a project registers it (a file under `core/workflows/`). */
export function conductorDefinition(extra = {}) {
  return {
    id: 'case-fixture',
    kind: 'guide',
    purpose: 'exercise the case model',
    milestones: [
      { id: 'request-received' },
      { id: 'plan-ready' },
      { id: 'findings-report', subject: 'what a scout found' },
      { id: 'child-built', subject: 'the tested paths of a child' },
      { id: 'integrated', subject: 'the integrated tree' },
      { id: 'approved', subject: 'the integrated tree as approved' },
    ],
    activities: [
      { id: 'plan', entry: ['request-received'], produces: ['plan-ready'], effects: 'none' },
      { id: 'scout', entry: ['request-received'], produces: ['findings-report'], effects: 'none' },
      { id: 'explore', entry: ['request-received'], produces: [], effects: 'none' },
      { id: 'build-a', entry: ['plan-ready'], produces: ['child-built'], effects: 'writes' },
      { id: 'build-b', entry: ['plan-ready'], produces: ['child-built'], effects: 'writes' },
      { id: 'late-rogue', entry: ['plan-ready'], produces: [], effects: 'none' },
      { id: 'rogue-write', entry: ['request-received'], produces: [], effects: 'writes' },
      { id: 'integrate', entry: ['child-built'], produces: ['integrated'], effects: 'writes' },
      { id: 'approve-gate', entry: ['integrated'], produces: ['approved'], effects: 'none' },
      { id: 'publish', entry: ['approved'], produces: [], effects: 'writes' },
    ],
    decisions: [
      { at: 'request-received', should: ['plan'], reason: 'plan before building', mayInstead: ['scout'] },
      { at: 'plan-ready', should: ['build-a', 'build-b'], reason: 'children build in parallel', listedRoutesOnly: true },
    ],
    must: [
      { id: 'child-receipt', guard: 'verify-receipt', subject: 'child-built', reason: 'a worker claim of passing tests is not a receipt' },
      { id: 'integration-receipt', guard: 'verify-receipt', subject: 'integrated', reason: 'tests on a child prove nothing about the integrated tree' },
      { id: 'consent-before-publish', guard: 'human-consent', subject: 'approved', reason: 'approving tree A is not approving tree B' },
      { id: 'no-overlap', guard: 'write-scope-isolation', reason: 'two writers never share a path' },
    ],
    frameDefaults: { dispatches: 8, mutatingDispatches: 4, fallbackPerSeat: 2, deviationsBeforeAsk: 2, rigorFloor: 'standard' },
    closure: ['integrated'],
    steps: [{ id: 'lifecycle' }],
    ...extra,
  };
}

/** Open a case on a fresh ledger: the run's start line, then `case.opened`. */
export function openCase({ workflow = conductorWorkflow(), frame = FRAME, repoRoot = makeFixtureDir('fgos-case-'), requestDigest = 'sha256:request' } = {}) {
  const caseId = `wf-run-${Date.now()}-${crypto.randomBytes(4).toString('hex')}`;
  const run = { repoRoot, caseId };
  fs.mkdirSync(runDirOf(repoRoot, caseId), { recursive: true });
  appendAll(run, [
    { type: 'workflow.start', payload: { workflowRunId: caseId, workflowId: workflow.id, workflow, configSnapshot: null, request: null, stanceOptions: [], contextRefs: [] } },
    { type: 'case.opened', payload: { caseId, kind: workflow.guide.kind, guide: { id: workflow.guide.id, sha256: 'sha256:guide' }, frame, requestDigest } },
  ]);
  return run;
}

const ledgerOf = (run) => path.join(runDirOf(run.repoRoot, run.caseId), 'events.jsonl');

/** The events of the case's ledger, in order. */
export const eventsOf = (run) => (fs.existsSync(ledgerOf(run)) ? fs.readFileSync(ledgerOf(run), 'utf8').split('\n').filter(Boolean).map((line) => JSON.parse(line)) : []);

/** Append several events, each the next `seq`. */
export function appendAll(run, events) {
  let seq = eventsOf(run).length;
  const lines = events.map(({ type, payload = {} }) => JSON.stringify({ seq: ++seq, ts: new Date().toISOString(), type, payload })).join('\n');
  fs.appendFileSync(ledgerOf(run), `${lines}\n`);
}

/** The case block of the host's status of the case. */
export const projectionOf = (run) => statusWorkflow(run.caseId, { repoRoot: run.repoRoot }).case;

/** A settle that achieved one milestone with the receipts given. */
export function settle(reservationId, { outcome = 'pass', milestone, subjectDigest, receipts = [], activity, blind = false, unitRunId } = {}) {
  return {
    type: 'settle',
    payload: { reservationId, outcome, receipts, achieved: milestone ? [{ milestone, subjectDigest }] : [], seatLaunchesUsed: 1, activity, blind, ...(unitRunId ? { unitRunId } : {}) },
  };
}

export const verifyReceipt = (milestone, subjectDigest, overrides = {}) => ({
  kind: 'verify', evaluator: 'harness-verify', passed: true, milestone, subjectDigest, paths: ['src/a'], ...overrides,
});

/**
 * The digest of a tree subject none of whose paths holds a file yet: `sha256:` over the JSON of `[[path, null], ...]`
 * (sorted paths), the rule packages/workflow/rust/src/digests.rs owns and proves.
 */
export const emptyTreeDigest = (paths) => `sha256:${crypto.createHash('sha256').update(JSON.stringify([...paths].sort().map((p) => [p, null]))).digest('hex')}`;
