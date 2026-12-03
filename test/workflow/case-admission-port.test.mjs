// test/workflow/case-admission-port.test.mjs — the Workflow's port: admit, settle and recheck under `advance`

import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { ensureScriptAddon } from '../../scripts/lib/git-ports.mjs';

import { createCaseAdmissionPort, activityUnitOf } from '../../src/workflow/case-admission-port.mjs';
import { readCaseProjection } from '../../src/workflow/case-projection.mjs';
import { digestSubject } from '../../src/workflow/ref-digests.mjs';
import { acquireAdvanceLock } from '../../src/workflow/case-lock.mjs';
import { acquireSync, createLockScope } from '../../src/holder-lock/index.mjs';
import { createPendingBinding, readBinding, listBindingRecords } from '../../src/workflow/case-bindings.mjs';
import { appendAll, FRAME, eventsOf, openCase, projectionOf, withHold, conductorWorkflow } from '../helpers/workflow-case-fixture.mjs';
import { makeFixtureDir } from '../helpers/fixture-dir.mjs';

/** Hold the live dispatch-cwd lock the case admission port reads as worktree custody. */
function acquireDispatchCwdLock(fgosDir, cwd) {
  const res = acquireSync(createLockScope('dispatch-cwd'), 'dispatch-cwd', { fgosDir, cwd });
  if (res.result !== 'acquired') throw new Error(`dispatch-cwd not acquired: ${res.result}`);
  return res.handle;
}


ensureScriptAddon();

// Tests assume the top-level process is not a confined dispatched worker.
delete process.env.FGOS_DISPATCH_DEPTH;
delete process.env.FGOS_CONFINED;

const planned = (options) => {
  const run = openCase(options);
  appendAll(run, [
    { type: 'reservation', payload: { reservationId: 'r-plan', activity: 'plan', writes: [], counters: { dispatches: 1, mutatingDispatches: 0 } } },
    { type: 'settle', payload: { reservationId: 'r-plan', outcome: 'pass', receipts: [], achieved: [{ milestone: 'plan-ready', subjectDigest: 'sha256:plan' }], seatLaunchesUsed: 1, activity: 'plan' } },
  ]);
  return run;
};
const proposal = (run, extra = {}) => ({
  unitRunId: 'unit-run-1',
  caseRef: { caseId: run.caseId, activity: 'scout' },
  activity: 'scout',
  writes: [],
  worktree: run.repoRoot,
  readOnly: true,
  pattern: 'solo',
  seatLaunches: 1,
  blind: false,
  handoffRefs: [],
  ...extra,
});
const types = (run) => eventsOf(run).map((e) => e.type);

// The four case operations of the admission peer (packages/execution/contracts/admission-peer); a port that lacks one
// is answered with an error by the peer (test/native/execution-door.test.mjs).
test('the port is complete: every case operation the admission peer asks is there', () => {
  const run = openCase();
  const port = createCaseAdmissionPort({ repoRoot: run.repoRoot });
  for (const op of ['resolveBinding', 'admit', 'recheckEffect', 'settle']) assert.equal(typeof port[op], 'function', op);
});

test('admit records route and reservation under advance, and lets go of advance', () => {
  const run = openCase();
  const port = createCaseAdmissionPort({ repoRoot: run.repoRoot });
  const answer = port.admit(proposal(run));
  assert.equal(answer.admitted, true, JSON.stringify(answer));
  assert.deepEqual(types(run).slice(-2), ['route', 'reservation']);
  assert.equal(projectionOf(run).liveReservations[0].unitRunId, 'unit-run-1');
  // The lock was taken for the section only.
  const hold = acquireAdvanceLock(run.repoRoot, run.caseId);
  hold.release();
});

test('admit passes the Unit\'s selected pattern to the predicate: a swap needs a reason, the declared pattern does not', () => {
  const run = openCase({ workflow: conductorWorkflow({
    milestones: [{ id: 'request-received' }, { id: 'review-done' }],
    activities: [{ id: 'review', entry: ['request-received'], produces: ['review-done'], effects: 'none', unit: { pattern: 'reviewed' } }],
    decisions: [{ at: 'request-received', should: ['review'], reason: 'review first' }],
    must: [],
    closure: ['review-done'],
  }) });
  const port = createCaseAdmissionPort({ repoRoot: run.repoRoot });
  const ask = (pattern, reason) => port.admit(proposal(run, { activity: 'review', caseRef: { caseId: run.caseId, activity: 'review', ...(reason ? { reason } : {}) }, pattern, ...(reason ? { reason } : {}) }));
  assert.equal(ask('solo').refused.code, 'route-reason-required');
  assert.equal(ask('solo', 'docs-only task').admitted, true);
  assert.equal(eventsOf(run).filter((e) => e.type === 'route').at(-1).payload.routeKind, 'unlisted');
});

test('two writers with overlapping writes: the second is refused at reservation, a disjoint one is admitted', (t) => {
  const run = planned();
  const port = createCaseAdmissionPort({ repoRoot: run.repoRoot });
  const wtA = makeFixtureDir('fgos-port-wt-a-');
  const wtB = makeFixtureDir('fgos-port-wt-b-');
  const wtC = makeFixtureDir('fgos-port-wt-c-');
  const write = (activity, writes, worktree, id) => port.admit(proposal(run, { activity, caseRef: { caseId: run.caseId, activity }, writes, worktree, readOnly: false, unitRunId: id }));
  assert.equal(write('build-a', ['src/a/**'], wtA, 'u1').admitted, true);
  // A running Unit holds its worktree's custody; a reservation nobody holds custody of is a dead one and is given back.
  const custody = acquireDispatchCwdLock(path.join(run.repoRoot, '.fgos'), wtA);
  t.after(() => custody.release());
  const second = write('build-b', ['src/a/deep.mjs'], wtB, 'u2');
  assert.equal(second.refused.code, 'writes-overlap');
  assert.equal(readBinding({ mainRoot: run.repoRoot, worktree: wtB, caseId: run.caseId }).answer, 'unbound', 'a refusal binds nothing');
  assert.equal(write('build-b', ['src/b/**'], wtC, 'u3').admitted, true);
  assert.equal(projectionOf(run).liveReservations.length, 2);
  assert.equal(readBinding({ mainRoot: run.repoRoot, worktree: wtA, caseId: run.caseId }).answer, 'bound');
});

test('the ceiling handed to a Unit is its planned seat launches times the frame\'s fallback allowance', () => {
  const run = planned({ frame: { ...FRAME, seatLaunchesPerDispatch: 4 } });
  const port = createCaseAdmissionPort({ repoRoot: run.repoRoot });
  // council-lite is a panel of three plus a synthesizer: four seats, whatever the fallback does.
  const seats = 4;
  assert.equal(seats, 4);
  const answer = port.admit(proposal(run, { seatLaunches: seats, pattern: 'panel' }));
  assert.equal(answer.seatLaunchCeiling, 8, 'four seats, two launches each at most');
  assert.equal(projectionOf(run).liveReservations[0].seatLaunchCeiling, 8);
  const tooMany = port.admit(proposal(run, { unitRunId: 'u2', seatLaunches: 5, pattern: 'panel' }));
  assert.equal(tooMany.refused.code, 'seat-launch-ceiling-exceeded');
});

test('a case that is held answers case-admission-busy; the same port with the holder\'s hold never refuses itself', () => {
  const run = openCase();
  const free = createCaseAdmissionPort({ repoRoot: run.repoRoot });
  withHold(run, (hold) => {
    assert.equal(free.admit(proposal(run)).refused.code, 'case-admission-busy');
    const own = createCaseAdmissionPort({ repoRoot: run.repoRoot, caseId: run.caseId, heldAdvance: hold });
    const answer = own.admit(proposal(run, { unitRunId: 'u-own' }));
    assert.equal(answer.admitted, true, JSON.stringify(answer));
    own.settle(answer.reservationId, { caseId: run.caseId, outcome: 'pass', unitRunId: 'u-own', results: [], seatLaunchesUsed: 1 });
  });
  assert.equal(types(run).filter((t) => t === 'settle').length, 1 + 0, 'settled with the same hold');
  assert.equal(projectionOf(run).liveReservations.length, 0);
});

test('a Unit that names a case that does not exist, or another case than the proposer\'s, is refused by name', () => {
  const run = openCase();
  const port = createCaseAdmissionPort({ repoRoot: run.repoRoot });
  assert.equal(port.admit(proposal(run, { caseRef: { caseId: 'wf-missing', activity: 'scout' } })).refused.code, 'authority-context-invalid');
  const bound = createCaseAdmissionPort({ repoRoot: run.repoRoot, caseId: run.caseId });
  assert.equal(bound.admit(proposal(run, { caseRef: { caseId: 'wf-other', activity: 'scout' } })).refused.code, 'authority-context-conflict');
});

test('settle appends once and releases the binding its worktree holds on the ledger; a repeat changes nothing', () => {
  const run = planned();
  const port = createCaseAdmissionPort({ repoRoot: run.repoRoot });
  const wt = makeFixtureDir('fgos-port-settle-');
  const admitted = port.admit(proposal(run, { activity: 'build-a', caseRef: { caseId: run.caseId, activity: 'build-a' }, writes: ['src/a'], worktree: wt, readOnly: false }));
  assert.equal(admitted.admitted, true);
  const result = { caseId: run.caseId, outcome: 'pass', unitRunId: 'unit-run-1', results: [{ role: 'verify', outcome: 'pass' }], evaluations: [{ kind: 'verify', seat: 'verify', round: 1, passed: true }], seatLaunchesUsed: 3, frameExhausted: true };
  port.settle(admitted.reservationId, result);
  port.settle(admitted.reservationId, result);
  const settles = eventsOf(run).filter((e) => e.type === 'settle' && e.payload.reservationId === admitted.reservationId);
  assert.equal(settles.length, 1);
  assert.deepEqual({ outcome: settles[0].payload.outcome, used: settles[0].payload.seatLaunchesUsed, exhausted: settles[0].payload.frameExhausted, receipts: settles[0].payload.receipts.map((r) => r.kind) }, { outcome: 'pass', used: 3, exhausted: true, receipts: ['verify'] });
  assert.equal(readBinding({ mainRoot: run.repoRoot, worktree: wt, caseId: run.caseId }).answer, 'unbound');
  assert.deepEqual(eventsOf(run).filter((e) => e.type === 'binding').map((e) => e.payload.state), ['bound', 'unbound']);
  assert.equal(projectionOf(run).liveReservations.length, 0);
  assert.equal(projectionOf(run).frameExhausted, true, 'frame-exhausted is recorded once, on settle');
  assert.equal(listBindingRecords(run.repoRoot).length, 0);
});

test('a settle that finds advance held leaves a settle-pending file the next holder folds in first', () => {
  const run = openCase();
  const port = createCaseAdmissionPort({ repoRoot: run.repoRoot });
  const admitted = port.admit(proposal(run));
  const linesBefore = eventsOf(run).length;
  withHold(run, () => {
    port.settle(admitted.reservationId, { caseId: run.caseId, outcome: 'pass', unitRunId: 'unit-run-1', results: [], seatLaunchesUsed: 1 });
    assert.equal(eventsOf(run).length, linesBefore, 'nothing is written while someone else holds advance');
  });
  assert.equal(fs.readdirSync(path.join(run.repoRoot, '.fgos', 'workflow-runs', run.caseId, 'settle-pending')).length, 1);
  assert.equal(projectionOf(run).liveReservations.length, 1, 'still reserved until the next holder folds the settle in');
  acquireAdvanceLock(run.repoRoot, run.caseId).release();
  assert.equal(projectionOf(run).liveReservations.length, 0);
  assert.equal(eventsOf(run).filter((e) => e.type === 'settle' && e.payload.reservationId === admitted.reservationId).length, 1);
});

test('a Unit asked again under the same unit id keeps its live reservation instead of taking a second one', () => {
  const run = openCase();
  const port = createCaseAdmissionPort({ repoRoot: run.repoRoot });
  const ask = (id) => port.admit(proposal(run, { unitRunId: id, caseRef: { caseId: run.caseId, activity: 'scout', unitId: 'unit-a' } }));
  const first = ask('unit-run-1');
  const again = ask('unit-run-2');
  assert.equal(again.reservationId, first.reservationId);
  assert.equal(projectionOf(run).liveReservations.length, 1);
  assert.equal(projectionOf(run).frameRemaining.dispatches, FRAME.dispatches - 1);
});

test('a Unit asked again after its controller died, then settled, leaves no binding behind', () => {
  const run = planned();
  const port = createCaseAdmissionPort({ repoRoot: run.repoRoot });
  const wt = makeFixtureDir('fgos-port-again-');
  // The first run left a resumable record, so the next hold does not take its reservation for dead.
  const recordDir = path.join(run.repoRoot, '.fgos', 'assignments', 'unit-run-1');
  fs.mkdirSync(recordDir, { recursive: true });
  fs.writeFileSync(path.join(recordDir, 'unit.json'), JSON.stringify({ execution: { status: 'running' } }));
  const ask = (id) => port.admit(proposal(run, { unitRunId: id, activity: 'build-a', caseRef: { caseId: run.caseId, activity: 'build-a', unitId: 'unit-a' }, writes: ['src/a'], worktree: wt, readOnly: false }));
  const first = ask('unit-run-1');
  assert.equal(first.admitted, true, JSON.stringify(first));
  acquireAdvanceLock(run.repoRoot, run.caseId).release();
  const again = ask('unit-run-2');
  assert.equal(again.reservationId, first.reservationId);
  assert.equal(readBinding({ mainRoot: run.repoRoot, worktree: wt, caseId: run.caseId }).answer, 'bound');

  port.settle(again.reservationId, { caseId: run.caseId, outcome: 'pass', unitRunId: 'unit-run-2', results: [], seatLaunchesUsed: 1 });
  assert.equal(readBinding({ mainRoot: run.repoRoot, worktree: wt, caseId: run.caseId }).answer, 'unbound');
  assert.equal(listBindingRecords(run.repoRoot).length, 0);
});

test('a worktree whose record another case left unsettled is refused naming that case and the verb that settles it; its records are not touched', () => {
  const repoRoot = makeFixtureDir('fgos-port-unsettled-');
  const mine = openCase({ repoRoot });
  const other = openCase({ repoRoot });
  const wt = makeFixtureDir('fgos-port-unsettled-wt-');
  createPendingBinding({ mainRoot: repoRoot, caseId: other.caseId, generation: 1, worktree: wt });
  const port = createCaseAdmissionPort({ repoRoot });
  const answer = port.admit(proposal(mine, { activity: 'build-a', caseRef: { caseId: mine.caseId, activity: 'build-a' }, writes: ['src/a'], worktree: wt, readOnly: false }));
  assert.equal(answer.refused.code, 'binding-unsettled');
  assert.ok(answer.refused.condition.includes(other.caseId), answer.refused.condition);
  assert.match(answer.refused.condition, /fgos workflow resume .*or.*close/);
  assert.equal(listBindingRecords(repoRoot).length, 1, 'the other case\'s record was left for that case to settle');
  assert.equal(eventsOf(other).filter((e) => e.type === 'binding').length, 0);
});

test('recheckEffect refuses a reservation that is not live', () => {
  const run = openCase();
  const port = createCaseAdmissionPort({ repoRoot: run.repoRoot });
  assert.equal(port.recheckEffect('rsv-nope', { caseId: run.caseId, paths: [] }).refused.code, 'reservation-not-live');
  const admitted = port.admit(proposal(run));
  assert.deepEqual(port.recheckEffect(admitted.reservationId, { caseId: run.caseId, paths: [] }), { ok: true });
});

test('the port resolves a binding for a standalone caller: unbound, or whose it is', () => {
  const run = openCase();
  const port = createCaseAdmissionPort({ repoRoot: run.repoRoot });
  const wt = makeFixtureDir('fgos-port-binding-');
  assert.equal(port.resolveBinding({ worktree: wt }).answer, 'unbound');
  assert.equal(port.resolveBinding({ worktree: path.join(wt, 'gone') }).answer, 'worktree-missing');
});

test('activityUnitOf: answers the pattern and params a case\'s pinned activity declares, or null when it declares no pattern', () => {
  const workflow = conductorWorkflow({
    activities: [
      { id: 'act-pattern-params', entry: ['request-received'], produces: [], effects: 'none', unit: { pattern: 'reviewed', params: { reviewer: 'human' } } },
      { id: 'act-pattern-bare', entry: ['request-received'], produces: [], effects: 'none', unit: { pattern: 'solo' } },
      { id: 'act-pattern-whitespace', entry: ['request-received'], produces: [], effects: 'none', unit: { pattern: '   ' } },
      { id: 'act-integrate', entry: ['request-received'], produces: [], effects: 'writes', unit: { kind: 'integrate' } },
      { id: 'act-no-unit', entry: ['request-received'], produces: [], effects: 'none' },
      { id: 'act-playbook', entry: ['request-received'], produces: [], effects: 'none', unit: { step: 'step-a', units: ['unit-1'] } },
    ],
  });
  const run = openCase({ workflow });

  // 1. with unit: { pattern, params }
  assert.deepEqual(
    activityUnitOf({ mainRoot: run.repoRoot, caseId: run.caseId, activity: 'act-pattern-params' }),
    { pattern: 'reviewed', params: { reviewer: 'human' } },
  );

  // with unit: { pattern } (params defaults to {})
  assert.deepEqual(
    activityUnitOf({ mainRoot: run.repoRoot, caseId: run.caseId, activity: 'act-pattern-bare' }),
    { pattern: 'solo', params: {} },
  );

  // with unit: { pattern: '   ' } (whitespace only is not a valid non-empty string)
  assert.equal(
    activityUnitOf({ mainRoot: run.repoRoot, caseId: run.caseId, activity: 'act-pattern-whitespace' }),
    null,
  );

  // 2. with unit: { kind: 'integrate' }
  assert.equal(
    activityUnitOf({ mainRoot: run.repoRoot, caseId: run.caseId, activity: 'act-integrate' }),
    null,
  );

  // 3. without unit
  assert.equal(
    activityUnitOf({ mainRoot: run.repoRoot, caseId: run.caseId, activity: 'act-no-unit' }),
    null,
  );

  // 4. playbook-derived (unit is { step, units })
  assert.equal(
    activityUnitOf({ mainRoot: run.repoRoot, caseId: run.caseId, activity: 'act-playbook' }),
    null,
  );

  // 5. unknown activity id
  assert.equal(
    activityUnitOf({ mainRoot: run.repoRoot, caseId: run.caseId, activity: 'act-unknown' }),
    null,
  );

  // plus: missing case id
  assert.equal(
    activityUnitOf({ mainRoot: run.repoRoot, caseId: 'wf-missing-case-id', activity: 'act-pattern-params' }),
    null,
  );

  // reads without taking advance: succeeds even when advance lock is held
  withHold(run, () => {
    assert.deepEqual(
      activityUnitOf({ mainRoot: run.repoRoot, caseId: run.caseId, activity: 'act-pattern-params' }),
      { pattern: 'reviewed', params: { reviewer: 'human' } },
    );
  });
});

test('activityUnitOf: corrupt ledger propagates rather than returning null', () => {
  const run = openCase();
  const eventsFile = path.join(run.repoRoot, '.fgos', 'workflow-runs', run.caseId, 'events.jsonl');
  fs.appendFileSync(eventsFile, 'not-valid-json\n');
  assert.throws(
    () => activityUnitOf({ mainRoot: run.repoRoot, caseId: run.caseId, activity: 'plan' }),
    { code: 'workflow-ledger-corrupt' },
  );
});

test('a delivery milestone settles on the digest verify tested, not on the tree as it is at settle; an edit between them leaves it stale', () => {
  const run = planned();
  const port = createCaseAdmissionPort({ repoRoot: run.repoRoot });
  const wt = makeFixtureDir('fgos-port-tested-');
  const admitted = port.admit(proposal(run, { activity: 'build-a', caseRef: { caseId: run.caseId, activity: 'build-a' }, writes: ['src/a'], worktree: wt, readOnly: false }));
  assert.equal(admitted.admitted, true);
  fs.mkdirSync(path.join(wt, 'src', 'a'), { recursive: true });
  fs.writeFileSync(path.join(wt, 'src', 'a', 'x.txt'), 'tested');
  const tested = digestSubject({ tree: ['src/a'] }, wt);
  // The tree is edited after verify ran and before the settle.
  fs.writeFileSync(path.join(wt, 'src', 'a', 'x.txt'), 'edited after verify');
  const edited = digestSubject({ tree: ['src/a'] }, wt);
  assert.notEqual(tested, edited);
  port.settle(admitted.reservationId, { caseId: run.caseId, outcome: 'pass', unitRunId: 'unit-run-1', results: [{ role: 'verify', outcome: 'pass' }], evaluations: [{ kind: 'verify', seat: 'verify', round: 1, passed: true, testedDigest: tested }], seatLaunchesUsed: 1 });
  const settle = eventsOf(run).find((e) => e.type === 'settle' && e.payload.reservationId === admitted.reservationId).payload;
  assert.deepEqual(settle.achieved, [{ milestone: 'child-built', subjectDigest: tested }]);
  assert.deepEqual(settle.receipts.map((r) => [r.kind, r.milestone, r.subjectDigest]), [['verify', 'child-built', tested]]);
  assert.equal(projectionOf(run).milestones['child-built'].state, 'achieved');
  assert.equal(readCaseProjection(run.repoRoot, run.caseId).projection.milestones['child-built'].state, 'stale', 'the reader sees the tree edited after verify');
  fs.writeFileSync(path.join(wt, 'src', 'a', 'x.txt'), 'tested');
  assert.equal(readCaseProjection(run.repoRoot, run.caseId).projection.milestones['child-built'].state, 'achieved', 'the tree is as tested again');
});

test('a refused settle with another write scope after the accepted one leaves the delivery milestone achieved', () => {
  const run = planned();
  const port = createCaseAdmissionPort({ repoRoot: run.repoRoot });
  const wt = makeFixtureDir('fgos-port-refused-');
  const admitted = port.admit(proposal(run, { activity: 'build-a', caseRef: { caseId: run.caseId, activity: 'build-a' }, writes: ['src/a'], worktree: wt, readOnly: false }));
  fs.mkdirSync(path.join(wt, 'src', 'a'), { recursive: true });
  fs.writeFileSync(path.join(wt, 'src', 'a', 'x.txt'), 'tested');
  const tested = digestSubject({ tree: ['src/a'] }, wt);
  port.settle(admitted.reservationId, { caseId: run.caseId, outcome: 'pass', unitRunId: 'unit-run-1', results: [], evaluations: [{ kind: 'verify', seat: 'verify', round: 1, passed: true, testedDigest: tested }], seatLaunchesUsed: 1 });
  appendAll(run, [
    { type: 'reservation', payload: { reservationId: 'r-other', activity: 'build-a', writes: ['src/b'], worktree: wt, counters: { dispatches: 1, mutatingDispatches: 1 }, seatLaunchCeiling: null } },
    { type: 'settle', payload: { reservationId: 'r-other', outcome: 'findings', receipts: [], achieved: [{ milestone: 'child-built', subjectDigest: 'sha256:other' }], seatLaunchesUsed: 1, activity: 'build-a', blind: false } },
  ]);
  const read = readCaseProjection(run.repoRoot, run.caseId);
  assert.equal(read.projection.refusedAchievements.length, 1, 'the second settle was refused by the fold');
  assert.equal(read.projection.milestones['child-built'].state, 'achieved');
});

test('a verify result without a tested digest leaves the delivery milestone unreached', () => {
  const run = planned();
  const port = createCaseAdmissionPort({ repoRoot: run.repoRoot });
  const wt = makeFixtureDir('fgos-port-nodigest-');
  const admitted = port.admit(proposal(run, { activity: 'build-a', caseRef: { caseId: run.caseId, activity: 'build-a' }, writes: ['src/a'], worktree: wt, readOnly: false }));
  port.settle(admitted.reservationId, { caseId: run.caseId, outcome: 'pass', unitRunId: 'unit-run-1', results: [], evaluations: [{ kind: 'verify', seat: 'verify', round: 1, passed: true }], seatLaunchesUsed: 1 });
  const settle = eventsOf(run).find((e) => e.type === 'settle' && e.payload.reservationId === admitted.reservationId).payload;
  assert.deepEqual(settle.achieved, []);
});
