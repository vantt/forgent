// test/native/execution-door.test.mjs — Execution's Node seam: the run-unit event acknowledgement and rethrow.
//
// The Rust side of the event channel is proven in packages/execution/engine/tests/unit_run.rs against the same
// contract vectors; this file proves the Node side acknowledges them.

import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import {
  answerEventLine,
  CaseAdmissionRefusedError,
  RunnerConfigError,
  runUnitErrorOf,
  DispatchError,
  runDirOf,
  loadRunnerConfigForDir,
  judgeUnitRun,
  executionVocabulary,
  checkDeclaredSeats,
  validateRunnerLoopsShape,
  attributeRunnerConfigError,
  parseRunTimeout,
  seatKeyOf,
  interpretRunResult,
  runOutcome,
  listAssignmentRuns,
  seatSessionDir,
  assignmentDir,
} from '../../src/native/execution-door.mjs';
import { makeFixtureDir } from '../helpers/fixture-dir.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const readContract = (rel) => JSON.parse(fs.readFileSync(path.join(root, rel), 'utf8'));
const peerContract = readContract('packages/execution/contracts/admission-peer/admission-peer.v1.json');
const runUnitContract = readContract('packages/execution/contracts/unit-run/run-unit.v1.json');

const PREFIX = peerContract.framing.prefix;
const frame = (message) => `${PREFIX}${JSON.stringify(message)}`;
const unframe = (line) => JSON.parse(line.slice(PREFIX.length));

test('a run-unit caller acknowledges both contract events, ignores stray lines and refuses another protocol or a non-event', async () => {
  const events = [];
  const handlers = {
    onUnitRunCreated: (unitRunId) => events.push(['unitRunCreated', unitRunId]),
    onCaseAdmitted: (caseId, reservationId) => events.push(['caseAdmitted', caseId, reservationId]),
  };
  assert.equal(await answerEventLine('stray output of a body', handlers), null);
  let id = 0;
  for (const vector of peerContract.eventVectors) {
    const answer = unframe(await answerEventLine(frame({ protocol: 1, id: ++id, op: 'event', payload: { event: vector.event, data: vector.data } }), handlers));
    assert.deepEqual(answer, { protocol: 1, id, result: { acknowledged: true } }, vector.name);
  }
  assert.deepEqual(events, [['unitRunCreated', 'unit-run-1'], ['caseAdmitted', 'case-1', 'res-1']]);
  const codeOf = async (message) => unframe(await answerEventLine(frame(message), handlers)).error?.code;
  assert.equal(await codeOf({ protocol: 2, id: 9, op: 'event', payload: {} }), 'host-version-mismatch');
  assert.equal(await codeOf({ protocol: 1, id: 10, op: 'admit', payload: {} }), 'unknown-operation');
  assert.equal(await codeOf({ protocol: 1, id: 11, op: 'event', payload: { event: 'other' } }), 'unknown-event');
});

test('a native run-unit error result is rethrown as the Node class its tag names, with the class Node gave it', () => {
  // One class identity for an error thrown in process and one rethrown from a native result.
  const byName = Object.fromEntries(runUnitContract.vectors.map((v) => [v.name, runUnitErrorOf({ ok: false, error: v.error })]));
  const refused = byName['admission refused'];
  assert.ok(refused instanceof CaseAdmissionRefusedError);
  assert.ok(refused instanceof RunnerConfigError, 'Work branches on RunnerConfigError for an admission refusal too');
  assert.equal(refused.code, 'case-admission-busy');
  assert.deepEqual(refused.refusal, { code: 'case-admission-busy', condition: 'busy' });
  assert.equal(refused.message, 'case admission refused case-admission-busy: busy');
  assert.equal(refused.errorClass, undefined);

  const config = byName['runner config'];
  assert.ok(config instanceof RunnerConfigError);
  assert.ok(!(config instanceof CaseAdmissionRefusedError));
  assert.deepEqual([config.code, config.phase, config.message], ['nested-write-from-confined-worker', 'pre-admission', 'nested-write-from-confined-worker: refused']);

  const custody = byName['custody predecessor unknown'];
  assert.ok(!(custody instanceof RunnerConfigError));
  assert.equal(custody.errorClass, 'custody-predecessor-unknown', 'Workflow retries a writing unit on this class');

  // A holder-lock driver failure keeps the class and category Node's HolderLockError had: the CLI exits 2 for it.
  const lock = byName['holder-lock driver failure'];
  assert.deepEqual(
    [lock.name, lock.code, lock.category, lock.reason, lock.errorClass],
    ['HolderLockError', 'lock-driver-unavailable', 'precondition', 'no-driver', undefined],
  );

  // A failed Git or port call was a classless error in Node: the fanout batch reads `errorClass || 'error'`.
  for (const errorClass of ['git-error', 'case-admission-port-failed']) {
    const rethrown = runUnitErrorOf({ ok: false, error: { tag: 'Error', errorClass, message: 'failed' } });
    assert.equal(rethrown.errorClass || 'error', 'error', errorClass);
  }

  const dispatch = runUnitErrorOf({ ok: false, error: { tag: 'Error', errorClass: 'lease-conflict', code: 'lease-conflict', message: 'held', fields: { name: 'DispatchError', cwd: '/w' } } });
  assert.ok(dispatch instanceof DispatchError, 'a DispatchError-tagged result is rethrown as the one DispatchError class');
  assert.deepEqual([dispatch.name, dispatch.errorClass, dispatch.code, dispatch.cwd], ['DispatchError', 'lease-conflict', 'lease-conflict', '/w']);
  assert.deepEqual(dispatch.data, { cwd: '/w', code: 'lease-conflict' }, 'its details ride in data, as the constructor keeps them');
});

test('the addon helpers answer under their Node names: a refusal comes back as the Node class with its code, a runner config keeps its origins', () => {
  const dir = makeFixtureDir('execution-door-addon');
  assert.throws(() => runDirOf(dir, '../escape'), (err) => err instanceof RunnerConfigError && err.code === 'invalid-case-id' && /is not a case id/.test(err.message));
  assert.equal(runDirOf(dir, 'case-1'), path.join(dir, '.fgos', 'workflow-runs', 'case-1'));
  const cfg = loadRunnerConfigForDir(dir);
  assert.equal(typeof cfg, 'object');
  assert.ok(Array.isArray(cfg[Symbol.for('fgos.runner.origins')]), 'the origins ride along, out of the enumerable keys');
  assert.equal(Object.keys(cfg).includes(Symbol.for('fgos.runner.origins').toString()), false);
  assert.deepEqual(judgeUnitRun(path.join(dir, '.fgos'), 'unit-run-none', { caseId: 'case-1' }), { gone: true });
  assert.deepEqual(judgeUnitRun(path.join(dir, '.fgos'), '../x', { caseId: 'case-1' }), { keep: 'unsafe-path', blocks: true });
});

test('the outcome, seat and runner config rules answer under their Node names: a seat refusal keeps its class name and code, a loops refusal is a RunnerConfigError with its paths and attributes to its origin', () => {
  const v = executionVocabulary();
  assert.ok(v.RESERVED_PATTERN_NAMES instanceof Set && v.RESERVED_PATTERN_NAMES.has('seatBinding'));
  assert.ok(v.MODEL_POLICY_TIERS.length > 0 && typeof v.NOT_STARTED_OUTCOME === 'string');
  assert.equal(seatKeyOf({}), undefined, 'a result with no seat reads undefined, as the old reader returned');
  assert.throws(() => checkDeclaredSeats([], 'seats'), (err) => err.name === 'SeatResolutionError' && err.code === 'invalid-seats');
  assert.equal(parseRunTimeout('90m'), 5400000);
  assert.throws(() => parseRunTimeout('90'), (err) => err instanceof RunnerConfigError);
  let refusal;
  assert.throws(() => validateRunnerLoopsShape({ reviewed: { bounds: { nope: { min: 1 } } } }, 'runner.loops'), (err) => { refusal = err; return err instanceof RunnerConfigError && err.path === 'runner.loops.reviewed.bounds.nope'; });
  const origins = [{ path: 'runner.loops.reviewed.bounds.nope', layer: 'project', file: 'project:config.yaml', line: 7 }];
  assert.match(attributeRunnerConfigError(refusal, origins, '/p').message, /^runner config \(.*config\.yaml:7 loops\.reviewed\.bounds\.nope\) is not a parameter/);
});

test('the run result reader answers under its Node name: a version-3 record reads its legacy status as a non-enumerable view, a corrupt one fails closed, and the assignment layout lists attempts and finds a seat\'s kept session folder', () => {
  const v3 = interpretRunResult({ contract: { id: 'assignment-run-result', version: 3 }, runId: 'r', classification: { execution: { status: 'completed', exitCode: 0 }, assessment: { verdict: 'pass' }, confidence: { level: 'reported', basis: [] }, failure: null, policy: { disposition: 'allow', code: null }, delivery: { mode: 'fresh' }, provenance: 'native-v3', outcome: { category: 'ok', reason: 'x' } } });
  assert.equal(v3.status, 'done');
  assert.equal(Object.keys(v3).includes('status'), false, 'the legacy status stays out of the enumerable keys');
  assert.equal(runOutcome('not a record').category, 'corrupt');
  const dir = makeFixtureDir('execution-door-layout');
  fs.mkdirSync(path.join(dir, 'assignments', 'a', 'runs', 'run-1'), { recursive: true });
  assert.deepEqual(listAssignmentRuns(dir).map((r) => [r.assignmentId, r.attempt]), [['a', 'run-1']]);
  assert.equal(assignmentDir(dir, '../x'), null);
  const runDir = path.join(dir, 'assignments', 'a', 'runs', 'run-1');
  assert.equal(seatSessionDir(runDir, 'cmd-1'), null, 'no kept copy and no finalization descriptor: no session folder');
  fs.mkdirSync(path.join(runDir, 'protected', 'session', 'projects'), { recursive: true });
  assert.equal(seatSessionDir(runDir, 'cmd-1'), path.join(runDir, 'protected', 'session'));
});
