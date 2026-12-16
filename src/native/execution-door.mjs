// Execution's one Node seam: what a Node caller above the Execution tier needs to reach the native unit run.
// Tier 0, so every layer may import it; it imports only Node built-ins.
//
// It holds the two error classes a caller branches on with `instanceof` (one declaration each, re-exported by
// their old modules, so an error thrown in process and one rethrown from a native result are the same class),
// the acknowledgement of a `run-unit` process's two events (framed JSON lines over its stdout and stdin,
// `packages/execution/contracts/admission-peer/admission-peer.v1.json`), and the rethrow of a native `run-unit`
// error result (`packages/execution/contracts/unit-run/run-unit.v1.json`), and the calls of the host's Execution
// operations (`fgos internal execution <op> --protocol 1`, `packages/execution/contracts/execution-routes/
// execution-routes.v1.json`): `executionOp`, `runUnitInHost`, `launchSessionInHost`, and the machine-probing reads
// `purposeSeatInHost` and `unservedToolAbilitiesOf`, one host process per call, spawned asynchronously.
// It also serves the Execution Core helpers a caller above the tier still asks in process (the case directory, the
// runner config, a pattern's loop, the unit check, the account pin, outcomes, the run result and the assignment
// layout, the hand-off path, executor facts), each one call of the native addon's `execution` namespace under the
// Node name it had. A helper no Node caller asks is deleted with its addon function (harden-next-round phase 3k).
// Besides Node built-ins it imports only the tier-0 host lookup (`src/native/host-bin-path.mjs`) and the tier-0
// addon door (`src/native/door.mjs`).
import { spawn, spawnSync } from 'node:child_process';
import readline from 'node:readline';
import { resolveActiveHostBin, routeEnv } from './host-bin-path.mjs';
import { DispatchError } from './dispatch-error.mjs';
import { withLegacyView } from './legacy-view.mjs';

import { nativeDoor } from './door.mjs';

export { DispatchError };

function commonDottedParent(paths) {
  if (!Array.isArray(paths) || paths.length === 0) return '';
  if (paths.length === 1) return paths[0];
  const split = paths.map((p) => p.split('.'));
  const first = split[0];
  const common = [];
  for (let i = 0; i < first.length; i++) {
    const seg = first[i];
    if (split.every((p) => p[i] === seg)) {
      common.push(seg);
    } else {
      break;
    }
  }
  return common.join('.');
}

function deriveSubpath(paths, path) {
  const allPaths = paths?.length ? paths : (path ? [path] : []);
  if (allPaths.length === 0) return undefined;
  if (allPaths.length === 1) {
    return allPaths[0].replace(/^runner\./, '');
  }
  const common = commonDottedParent(allPaths);
  return common.replace(/^runner\./, '') || undefined;
}

/** The error every runner-config and dispatch-admission refusal raises. */
export class RunnerConfigError extends Error {
  constructor(message, { code, phase, path, paths, detail } = {}) {
    super(message);
    this.name = 'RunnerConfigError';
    this.category = 'validation';
    if (code !== undefined) this.code = code;
    if (phase !== undefined) this.phase = phase;
    if (path !== undefined) this.path = path;
    if (paths !== undefined) this.paths = paths;
    else if (path !== undefined) this.paths = [path];
    if (detail !== undefined) this.detail = detail;
  }

  get subpath() {
    return deriveSubpath(this.paths, this.path);
  }
}

/** The refusal a unit run throws when the case admission port refuses; the port's own answer rides along as `refusal`. */
export class CaseAdmissionRefusedError extends RunnerConfigError {
  constructor(refusal) {
    super(`case admission refused ${refusal.code}: ${refusal.condition}`, { code: refusal.code });
    this.name = 'CaseAdmissionRefusedError';
    this.refusal = refusal;
  }
}

/** The prefix of a `run-unit` event line; any other line on the channel is stray output. */
const EVENT_PREFIX = '\u001eFGOS-ADMISSION-PEER ';
/** The protocol number every event frame carries. */
const EVENT_PROTOCOL = 1;
const HOST_VERSION_MISMATCH = 'host-version-mismatch';

const frame = (message) => `${EVENT_PREFIX}${JSON.stringify(message)}\n`;

/**
 * The framed acknowledgement of one line a `run-unit` process wrote, or null for a line that is no event (stray
 * output). `events` receives the two events (`onUnitRunCreated(unitRunId)`, `onCaseAdmitted(caseId, reservationId)`).
 */
export async function answerEventLine(line, events = {}) {
  if (!line.startsWith(EVENT_PREFIX)) return null;
  let message;
  try {
    message = JSON.parse(line.slice(EVENT_PREFIX.length));
  } catch {
    return null;
  }
  return frame(await answerEvent(message, events));
}

async function answerEvent(message, events) {
  const id = message?.id ?? null;
  const fail = (code, text) => ({ protocol: EVENT_PROTOCOL, id, error: { code, message: text } });
  if (message?.protocol !== EVENT_PROTOCOL) {
    return fail(HOST_VERSION_MISMATCH, `${HOST_VERSION_MISMATCH}: the run speaks protocol ${message?.protocol ?? 'none'}, this caller ${EVENT_PROTOCOL}`);
  }
  const { op, payload = {} } = message;
  if (op !== 'event') return fail('unknown-operation', `a run-unit caller answers only events, not "${op}"`);
  try {
    const data = payload?.data ?? {};
    if (payload?.event === 'unitRunCreated') await events.onUnitRunCreated?.(data.unitRunId);
    else if (payload?.event === 'caseAdmitted') await events.onCaseAdmitted?.(data.caseId, data.reservationId);
    else return fail('unknown-event', `a run-unit caller knows no event "${payload?.event}"`);
    return { protocol: EVENT_PROTOCOL, id, result: { acknowledged: true } };
  } catch (err) {
    return fail(typeof err?.code === 'string' && err.code ? err.code : 'event-failed', err?.message ?? String(err));
  }
}

/**
 * The classes the engine gives a failed port, Git, record or randomness call. Node threw each of those as an error
 * without an `errorClass`, so the rethrown error carries none and a caller reading `errorClass || 'error'` (the fanout
 * batch) reads `error`, as it did.
 */
const CLASSLESS_IN_NODE = new Set([
  'case-admission-port-failed',
  'canonical-json',
  'error',
  'git-error',
  'lock-registry-invalid',
  'random-unavailable',
  'unit-history-unreadable',
  'unit-record-not-written',
]);

/**
 * The error a native `run-unit` error result stands for, as the Node unit run threw it: an instance of the class its
 * tag names (`CaseAdmissionRefusedError`, `RunnerConfigError`, `HolderLockError`, else `Error`) with that class's
 * fields. No named class carries an `errorClass`; any other error carries the result's class
 * (`custody-predecessor-unknown` and the other run supervisor classes) unless it is one Node threw without one.
 */
export function runUnitErrorOf(result) {
  const error = result?.error ?? {};
  const fields = error.fields && typeof error.fields === 'object' ? error.fields : {};
  let thrown;
  if (error.tag === 'CaseAdmissionRefusedError') {
    thrown = new CaseAdmissionRefusedError(error.refusal ?? { code: error.code, condition: error.message });
    thrown.message = error.message;
  } else if (error.tag === 'RunnerConfigError') {
    thrown = new RunnerConfigError(error.message, {
      ...(error.code !== undefined ? { code: error.code } : {}),
      ...(error.phase !== undefined ? { phase: error.phase } : {}),
    });
  } else if (error.tag === 'HolderLockError') {
    // A holder-lock driver failure: the shape of src/holder-lock/protocol.mjs's HolderLockError, which this lower
    // layer cannot import; its `precondition` category is what the CLI exits by.
    thrown = new Error(error.message);
    thrown.name = 'HolderLockError';
    thrown.code = error.code;
    thrown.category = 'precondition';
  } else if (fields.name === 'DispatchError') {
    // A run supervisor DispatchError: its class is its code, its details its fields, all of them in `data` as the
    // constructor called with those details holds them.
    const details = Object.fromEntries(Object.entries(fields).filter(([key]) => !['name', 'message', 'stack'].includes(key)));
    thrown = new DispatchError(error.errorClass ?? error.code ?? 'error', error.message ?? 'run-unit failed', { ...details, ...(error.code !== undefined ? { code: error.code } : {}) });
  } else {
    thrown = new Error(error.message ?? 'run-unit failed');
    if (error.code !== undefined) thrown.code = error.code;
    if (error.phase !== undefined) thrown.phase = error.phase;
  }
  for (const [key, value] of Object.entries(fields)) {
    // `message` and `stack` are the error's own; `subpath` is derived from `path` and `paths`.
    if (key === 'message' || key === 'stack' || key === 'subpath' || (key === 'name' && thrown instanceof DispatchError)) continue;
    thrown[key] = value;
  }
  if (error.tag === 'Error' && typeof error.errorClass === 'string' && !CLASSLESS_IN_NODE.has(error.errorClass)) {
    thrown.errorClass = error.errorClass;
  }
  return thrown;
}

/** The prefix of the answer line of an Execution operation; every other line is an event frame or stray output. */
const EXECUTION_PREFIX = '\u001eFGOS-EXECUTION ';
/** The protocol of `fgos internal execution`. */
const EXECUTION_PROTOCOL = 1;

/** A call of a host Execution operation that got no answer of the operation: no host, a dead host, a refusal. */
export class ExecutionRouteError extends Error {
  constructor(code, message) {
    super(message);
    this.name = 'ExecutionRouteError';
    this.code = code;
  }
}

function hostBinOf(cwd) {
  const { bin, tried } = resolveActiveHostBin({ cwd });
  if (!bin) throw new ExecutionRouteError('execution-no-host-binary', `no fgos host binary to run the Execution operation: looked at ${tried.join(', ')}`);
  return bin;
}

/**
 * One host Execution operation: `payload` goes to `fgos internal execution <op> --protocol 1` on its stdin; the
 * answer line's `result` comes back. `events` receives the two events a `run-unit` tells its caller over the
 * child's stdout and stdin. The child is spawned asynchronously
 * and never through a shell. A child that ends without an answer resolves `{ ended: { code, signal, stderr } }`
 * for the caller to judge; a refusal of the route (usage, protocol, request) throws ExecutionRouteError.
 */
async function callHost(op, payload, { cwd = process.cwd(), events = {} } = {}) {
  const bin = hostBinOf(cwd);
  const child = spawn(bin, ['internal', 'execution', op, '--protocol', String(EXECUTION_PROTOCOL)], {
    cwd,
    env: routeEnv(),
    stdio: ['pipe', 'pipe', 'pipe'],
    windowsHide: true,
  });
  let stderr = '';
  child.stderr.setEncoding('utf8');
  child.stderr.on('data', (chunk) => {
    if (stderr.length < 64 * 1024) stderr += chunk;
  });
  const ended = new Promise((resolve, reject) => {
    child.once('error', (err) => reject(new ExecutionRouteError('execution-no-host-binary', `cannot run ${bin}: ${err.message}`)));
    child.once('close', (code, signal) => resolve({ code, signal }));
  });
  // A host that exits before it reads the request closes the pipe; its exit and stderr say why.
  child.stdin.on('error', () => {});
  child.stdin.write(`${JSON.stringify(payload)}\n`);
  let answerLine = null;
  const lines = readline.createInterface({ input: child.stdout, crlfDelay: Infinity });
  for await (const line of lines) {
    if (line.startsWith(EXECUTION_PREFIX)) {
      try {
        answerLine = JSON.parse(line.slice(EXECUTION_PREFIX.length));
      } catch {
        answerLine = null;
      }
      continue;
    }
    const answered = await answerEventLine(line, events);
    if (answered !== null && child.stdin.writable) child.stdin.write(answered);
  }
  child.stdin.end();
  const { code, signal } = await ended;
  return judgeAnswer(op, bin, answerLine, { code, signal, stderr });
}

/** What a finished host call came to: its `{ result }`, `{ ended }` when no answer line came, or a thrown route refusal. */
function judgeAnswer(op, bin, answerLine, { code, signal, stderr }) {
  if (answerLine === null) {
    if (/unknown internal route|unknown verb "internal"/.test(stderr)) {
      throw new ExecutionRouteError(HOST_VERSION_MISMATCH, `${bin} has no execution route: the active release is older than this payload`);
    }
    return { ended: { code, signal, stderr: stderr.trim().slice(0, 2000) } };
  }
  if (answerLine.protocol !== EXECUTION_PROTOCOL) {
    throw new ExecutionRouteError(HOST_VERSION_MISMATCH, `${HOST_VERSION_MISMATCH}: the host speaks protocol ${answerLine.protocol ?? 'none'}, this payload ${EXECUTION_PROTOCOL}`);
  }
  if (answerLine.error) {
    throw new ExecutionRouteError(answerLine.error.code ?? 'execution-route-failed', `fgos internal execution ${op}: ${answerLine.error.message ?? 'refused'}`);
  }
  return { result: answerLine.result };
}

/** The result of a finished host call; one that ended without an answer throws `execution-route-no-answer`. */
function resultOf(op, called) {
  if (called.ended) {
    const { code, signal, stderr } = called.ended;
    throw new ExecutionRouteError('execution-route-no-answer', `fgos internal execution ${op} ended without an answer (${signal ? `signal ${signal}` : `exit ${code}`})${stderr ? `: ${stderr}` : ''}`);
  }
  return called.result;
}

/**
 * The result of one host Execution operation (`verify`, `sweep-attempts`, `cancel`; the contract names each payload
 * and result). A host that ends without an answer throws ExecutionRouteError `execution-route-no-answer`.
 */
export async function executionOp(op, payload, { cwd } = {}) {
  return resultOf(op, await callHost(op, payload, { cwd }));
}

/**
 * `executionOp` for an operation that asks nothing of its caller and must answer in line with synchronous code:
 * the host runs to its end before this returns. Same payload, answer and refusals as `executionOp`.
 */
function executionOpSync(op, payload, { cwd = process.cwd() } = {}) {
  const bin = hostBinOf(cwd);
  const ran = spawnSync(bin, ['internal', 'execution', op, '--protocol', String(EXECUTION_PROTOCOL)], {
    cwd,
    env: routeEnv(),
    input: `${JSON.stringify(payload)}\n`,
    encoding: 'utf8',
    maxBuffer: 64 * 1024 * 1024,
    windowsHide: true,
  });
  if (ran.error) throw new ExecutionRouteError('execution-no-host-binary', `cannot run ${bin}: ${ran.error.message}`);
  let answerLine = null;
  for (const line of String(ran.stdout).split('\n')) {
    if (!line.startsWith(EXECUTION_PREFIX)) continue;
    try {
      answerLine = JSON.parse(line.slice(EXECUTION_PREFIX.length));
    } catch {
      answerLine = null;
    }
  }
  return resultOf(op, judgeAnswer(op, bin, answerLine, { code: ran.status, signal: ran.signal, stderr: String(ran.stderr) }));
}

/**
 * The bwrap driver's preparation of a confinement request over the resources `resolve` names (op
 * `prepare-confinement`): the argv and env a caller spawns itself. Starts nothing; the Rust driver is the only one.
 */
export const prepareConfinementInHost = (resolve, request, backend, { cwd } = {}) => executionOpSync('prepare-confinement', { resolve, request, ...(backend ? { backend } : {}) }, { cwd });

/**
 * `runUnit(request)` run by the host's engine: the same options (plain data; `caseAdmissionRoot` (the project whose
 * case port the host asks in its own process), `onUnitRunCreated` and `onCaseAdmitted` are passed beside it) and the
 * same result. An error result is rethrown as the class its tag names (`runUnitErrorOf`), so `instanceof
 * RunnerConfigError` holds for a refusal and an admission refusal. A host that ends without an answer settles
 * nothing. When a unit run may exist (a reservation was admitted, `resumeUnitRunId` was given, or `onUnitRunCreated`
 * was called) it throws ExecutionRouteError `execution-route-unsettled` carrying
 * `unsettled: { reservationId, unitRunId, code, signal, stderr }`: the unit run and its reservation are left as they
 * stand for the next caller to resume or sweep. Otherwise it throws `execution-route-no-answer`.
 */
export async function runUnitInHost(request, { caseAdmissionRoot, onUnitRunCreated, onCaseAdmitted } = {}) {
  const BESIDE = new Set(['caseAdmissionRoot', 'onUnitRunCreated', 'onCaseAdmitted']);
  const options = Object.fromEntries(Object.entries(request ?? {}).filter(([key, value]) => value !== undefined && !BESIDE.has(key)));
  let admitted = null;
  let createdUnitRunId = null;
  const events = {
    onUnitRunCreated: (unitRunId) => {
      createdUnitRunId = unitRunId;
      onUnitRunCreated?.(unitRunId);
    },
    onCaseAdmitted: async (caseId, reservationId) => {
      admitted = reservationId;
      await onCaseAdmitted?.({ caseId, reservationId });
    },
  };
  const payload = {
    request: { contract: { id: 'run-unit-request', version: 1 }, options },
    // The host asks the Workflow's case port of the project at `caseAdmissionRoot` in its own process.
    admission: typeof caseAdmissionRoot === 'string' && caseAdmissionRoot !== '' ? { root: caseAdmissionRoot } : false,
  };
  const called = await callHost('run-unit', payload, { cwd: typeof options.cwd === 'string' ? options.cwd : process.cwd(), events });
  if (called.ended) {
    const { code, signal, stderr } = called.ended;
    const how = `${signal ? `signal ${signal}` : `exit ${code}`})${stderr ? `: ${stderr}` : ''}`;
    const unitRunId = createdUnitRunId ?? (typeof options.resumeUnitRunId === 'string' ? options.resumeUnitRunId : null);
    if (admitted !== null || unitRunId !== null) {
      const thrown = new ExecutionRouteError('execution-route-unsettled', `fgos internal execution run-unit ended without an answer after its unit run began, nothing settled (${how}`);
      thrown.unsettled = { reservationId: admitted, unitRunId, code, signal, stderr };
      throw thrown;
    }
    throw new ExecutionRouteError('execution-route-no-answer', `fgos internal execution run-unit ended without an answer (${how}`);
  }
  if (called.result?.ok === false) throw runUnitErrorOf(called.result);
  const result = called.result?.result;
  for (const seat of Array.isArray(result?.results) ? result.results : []) {
    if (seat?.runResult && typeof seat.runResult === 'object') withLegacyView(seat.runResult);
  }
  return result;
}

/**
 * `launchSessionAttempt(request)` run by the host's engine (`launch-session`): the same request (plain data) and the
 * same result, `{ placement: { host: 'terminal', key }, runDir, attemptId }`, once the supervisor bound the session.
 * A launch refusal is rethrown as the error Node's launch threw: `name` SessionLaunchError, its `code` and `message`,
 * and its extra fields (`refusal` of a refused lease, `launchState` of an unbound supervisor).
 */
export async function launchSessionInHost(request) {
  const cwd = typeof request?.projectRoot === 'string' ? request.projectRoot : process.cwd();
  const result = await executionOp('launch-session', request, { cwd });
  if (result?.refused) {
    const { code, message, ...extra } = result.refused;
    const thrown = new Error(message);
    thrown.name = 'SessionLaunchError';
    thrown.code = code;
    Object.assign(thrown, extra);
    throw thrown;
  }
  return result;
}

// ---- the Execution Core helpers, served by the addon's `execution` namespace --------------------------------

/**
 * One call of the addon's `execution` namespace; a refusal (a `run-unit` error document in the error's message) is
 * rethrown as the class Node threw (`runUnitErrorOf`), any other failure as it came.
 */
// The parser of a refusal document, taken once: a refusal is the addon's message, never caller data.
const parseRefusal = JSON.parse;

function addon(name, request) {
  const call = nativeDoor().execution?.[name];
  if (typeof call !== 'function') throw new ExecutionRouteError(HOST_VERSION_MISMATCH, `the native addon has no execution.${name}: the active release is older than this payload`);
  try {
    return call(request);
  } catch (err) {
    let doc = null;
    try { doc = parseRefusal(err?.message); } catch { /* not a refusal document */ }
    const error = doc?.error ?? doc;
    if (error && typeof error === 'object' && typeof error.tag === 'string') throw runUnitErrorOf({ error });
    throw err;
  }
}

/** The directory of one case; refuses an id that is not a case id (`invalid-case-id`). */
export const runDirOf = (mainRoot, caseId) => addon('runDirOf', { mainRoot, caseId });

const RUNNER_CONFIG_ORIGINS = Symbol.for('fgos.runner.origins');
/**
 * The project's checked runner config: project over global over the standard, with the origins of its attributed
 * values kept (non-enumerable) under `Symbol.for('fgos.runner.origins')`. A refusal throws `RunnerConfigError` (or
 * the class of the rule that refused); an advisory finding is printed as a warning.
 */
export function loadRunnerConfigForDir(dir) {
  const { config, origins, warnings } = addon('loadRunnerConfig', { dir });
  for (const warning of warnings ?? []) console.warn(warning);
  Object.defineProperty(config, RUNNER_CONFIG_ORIGINS, { value: Object.freeze([...(origins ?? [])]), writable: false, enumerable: false, configurable: true });
  return config;
}

/** The loop a pattern name runs under `options` (`{ effective }`, a runner config or a pattern map), or null. */
export const loopOf = (name, options = {}) => addon('loopOf', { name: name ?? null, options: options ?? null });
/** The normalized unit, or the refusal that names what is wrong with it. */
export const validateUnit = (raw) => addon('validateUnit', { unit: raw ?? null });
/** `pool/account` split at the first `/`: `{ pool, id }`, or `{ refused: { reason, detail } }`. */
export const parseAccountPin = (value) => addon('parseAccountPin', { value: value ?? null });

// ---- outcomes and the runner config rules -------------------------------------------------------------------

let vocabularyOnce = null;
/**
 * The named values a caller compares with, read once: `NOT_STARTED_OUTCOME`, `RESERVED_PATTERN_NAMES` (a Set),
 * `SEAT_BINDING_MARKER_PATH`, `MODEL_POLICY_TIERS` (weakest first), and `CASE_ID_ENV` and `CASE_RESERVATION_ENV`
 * (the case a worker was launched into).
 */
export function executionVocabulary() {
  if (vocabularyOnce === null) {
    const v = addon('vocabulary');
    vocabularyOnce = Object.freeze({ ...v, RESERVED_PATTERN_NAMES: new Set(v.RESERVED_PATTERN_NAMES), MODEL_POLICY_TIERS: Object.freeze([...v.MODEL_POLICY_TIERS]) });
  }
  return vocabularyOnce;
}

/** The process exit code of an execution outcome: 0 for `pass`, the table's code, else 1. */
export const exitCodeForOutcome = (outcome) => addon('exitCodeForOutcome', { outcome: outcome ?? null });

/** `90m`, `5400s`, `2h`, `600000ms` as milliseconds, refused (`RunnerConfigError`) otherwise. */
export const parseRunTimeout = (text, label = '--timeout') => addon('parseRunTimeout', { ...(text === undefined ? {} : { text }), label });

// ---- the run result, the worker's claim and the assignment stamp -------------------------------------------

/**
 * The deterministic reading of a Run Result of any version: the record with its legacy `status` and `confidence`
 * (a version-3 record reads them from its classification, as a non-enumerable view) and `corrupt` when it cannot
 * be read soundly.
 */
export function interpretRunResult(input, options = {}) {
  const expectedRunId = typeof options === 'string' ? options : options?.expectedRunId;
  const { record } = addon('interpretRunResult', { input: input ?? null, ...(typeof expectedRunId === 'string' ? { expectedRunId } : {}) });
  return Object.hasOwn(record, 'status') ? record : withLegacyView(record);
}
/** The one outcome of a Run Result: `{ category, executed, verdict, refused, evidence, satisfied, infraFailure, failure }`. */
export const runOutcome = (result, { evidenceFloor } = {}) => Object.freeze(addon('runOutcome', { result: result ?? null, ...(evidenceFloor && typeof evidenceFloor === 'object' ? { evidenceFloor } : {}) }));
/** `{ valid, reason? }` of an untrusted worker claim, under the claim context `{ role, operation, posture }`. */
export const validateAgentResultClaim = (value, context = {}) => addon('validateAgentResultClaim', { value: value ?? null, context: { role: context.role ?? context.assignment?.role, operation: context.operation ?? context.assignment?.operation, posture: context.posture ?? context.assignment?.posture } });
/** Whether a report says something beyond placeholders and headings. */
export const isSubstantiveReportText = (text) => addon('isSubstantiveReportText', { text: typeof text === 'string' ? text : null });
/** Whether an assignment is read-only, from the `mutation` stamped at build time. */
export const isReadOnlyAssignment = (assignment) => addon('isReadOnlyAssignment', { assignment: assignment ?? null });
/** The declared stamp of an assignment: `{ mutation, evidence: { required }, resultKind, onAdvance? }`. */
export const stampDeclaredAssignment = ({ role, operation } = {}) => Object.freeze(addon('stampDeclaredAssignment', { ...(typeof role === 'string' ? { role } : {}), ...(typeof operation === 'string' ? { operation } : {}) }));
/** Where a worker's claim (`result-`, `.json`, `agent-result.json`) or report (`report-`, `.md`, `agent-report.md`) is. */
export const resolveWorkerArtifactPath = (runDir, roundPrefix, roundSuffix, legacyName) => addon('resolveWorkerArtifactPath', { runDir, roundPrefix, roundSuffix, legacyName });
/** The directory of an assignment, or null for an id that is no safe nested path under `assignments/`. */
export const assignmentDir = (fgosDir, assignmentId) => addon('assignmentDir', { fgosDir, assignmentId: typeof assignmentId === 'string' ? assignmentId : null });
/** Every attempt directory under `assignments/`: `{ assignmentId, attempt, runDir, hasAssignmentJson }`. */
export const listAssignmentRuns = (fgosDir) => addon('listAssignmentRuns', { fgosDir });

const deepFreeze = (value) => {
  if (value === null || typeof value !== 'object' || Object.isFrozen(value)) return value;
  Object.freeze(value);
  for (const inner of Object.values(value)) deepFreeze(inner);
  return value;
};
let shippedOnce = null;
/** The bundled standard's pattern catalog `{ patterns, loops }`, frozen and read once per process. */
export function shippedCatalog() {
  if (shippedOnce === null) shippedOnce = deepFreeze(addon('shippedCatalog'));
  return shippedOnce;
}

// ---- the hand-off -------------------------------------------------------------------------------------------

/**
 * The path one hand-off input names: a `unit-run:<id>/<seat>` input the report it hands over, only while it keeps
 * the bytes settlement recorded unless `accept` covers the revision (`'any'`, or an array of the digests a person
 * approved; any other value accepts nothing); a
 * `gate-answer:<case>/<step>` input the owner's answer file; any other input itself. One that cannot be handed over
 * throws `RunnerConfigError` with its `reason`.
 */
export const handoffRef = (input, mainRoot, { accept } = {}) => addon('handoffRef', { input, mainRoot, ...(accept !== undefined ? { accept } : {}) });

// ---- executor facts a Work caller reads ---------------------------------------------------------------------

/** The executor block a name resolves to (`command`, `provider`, `governance`, ...); a refusal is `RunnerConfigError`. */
export const resolveExecutorConfig = (runnerConfig, executorId, { contentCarries, resolvedAgentType, invocationId } = {}) => addon('resolveExecutorConfig', { runnerConfig: runnerConfig ?? {}, ...Object.fromEntries(Object.entries({ executorId, contentCarries, resolvedAgentType, invocationId }).filter(([, v]) => typeof v === 'string')) });
/** `{ capability, anchorCapability }`: the canonical capability of a dispatch, from its hints. */
export const resolveCapabilityDetailsFromHints = ({ cfg, executorId, resolvedExecutor, purpose, hints } = {}) => addon('resolveCapabilityDetailsFromHints', { runnerConfig: cfg ?? {}, ...(typeof executorId === 'string' ? { executorId } : {}), ...(resolvedExecutor ? { resolvedExecutor } : {}), ...(typeof purpose === 'string' ? { purpose } : {}), hints: hints ?? {} });

// ---- what serves a purpose, asked of the machine ------------------------------------------------------------

/**
 * What serves a purpose (a capability row name, or an executor id), asked of the host (`purpose-seat`): a registered
 * executor of that name; else the tools serving it, by their live presence; else the seat Seat Binding binds for a
 * row with a `prefer` pool of its own; else nothing configured. `{ configured, executorId, executor?, bindingSource,
 * tool?, invocationId?, binding?, refused? }`. A failure of the model is rethrown (`RunnerConfigError` by its name).
 */
export async function purposeSeatInHost(runnerConfig, purpose, { repoRoot } = {}) {
  const { seat, error } = await executionOp('purpose-seat', {
    runnerConfig: runnerConfig ?? {},
    ...(typeof purpose === 'string' ? { purpose } : {}),
    ...(repoRoot ? { repoRoot } : {}),
  }, { cwd: repoRoot });
  if (error) {
    if (error.name === 'RunnerConfigError') throw new RunnerConfigError(error.message, { code: error.code ?? undefined });
    throw Object.assign(new Error(error.message), { name: error.name, ...(error.code ? { code: error.code } : {}) });
  }
  return seat;
}

/**
 * The capabilities of `capabilities` that name a tool ability no tool is present to serve (`tool-abilities`), as
 * `{ <capability>: <registered name> }`. A capability no tool executor declares is a label and is never in it. No
 * capability asks nothing of the host.
 */
export async function unservedToolAbilitiesOf(runnerConfig, capabilities, { repoRoot } = {}) {
  const asked = [...new Set([...capabilities].filter((c) => typeof c === 'string' && c !== ''))];
  if (asked.length === 0) return {};
  const { unserved } = await executionOp('tool-abilities', { runnerConfig: runnerConfig ?? {}, capabilities: asked, ...(repoRoot ? { repoRoot } : {}) }, { cwd: repoRoot });
  return unserved;
}

// ---- a head's seat and the lease state it leases from ------------------------------------------------------

/**
 * The binding of a head's seat over the live lease state (`bind-head-seat`): `bind()`'s answer, a refusal in it as
 * `{ refused }`. A bypass invocation may be bound, as only a head is. A failure of the model is rethrown
 * (`RunnerConfigError` by its name).
 */
export async function bindHeadSeatInHost(runnerConfig, ask, session, { runtimeDir } = {}) {
  const { binding, error } = await executionOp('bind-head-seat', {
    ask: ask ?? {},
    runnerConfig: runnerConfig ?? {},
    session: session ?? {},
    ...(runtimeDir ? { runtimeDir } : {}),
  });
  if (error) {
    if (error.name === 'RunnerConfigError') throw new RunnerConfigError(error.message, { code: error.code ?? undefined });
    throw Object.assign(error.name === 'RangeError' ? new RangeError(error.message) : new Error(error.message), error.code ? { code: error.code } : {});
  }
  return binding;
}

/** Where the lease state lives (`provider-capacity-paths`): `{ runtimeDir, statePath, auditPath }`. */
export const providerCapacityStatePathsInHost = (runtimeDir) => executionOp('provider-capacity-paths', runtimeDir ? { runtimeDir } : {});

/**
 * Quarantine an account in the lease state (`quarantine-account`), under the state lock: `{ provider, accountId,
 * reasonCode, until?, resetKnown?, quarantineKind?, detail?, runtimeDir? }`. Returns the quarantine written.
 */
export async function quarantineAccountInHost({ provider, accountId, reasonCode, until, resetKnown, quarantineKind, detail, runtimeDir } = {}) {
  const { quarantine } = await executionOp('quarantine-account', {
    provider,
    accountId,
    reasonCode,
    ...(typeof until === 'string' ? { until } : {}),
    ...(typeof resetKnown === 'boolean' ? { resetKnown } : {}),
    ...(typeof quarantineKind === 'string' ? { kind: quarantineKind } : {}),
    ...(detail !== undefined && detail !== null ? { detail } : {}),
    ...(runtimeDir ? { runtimeDir } : {}),
  });
  return quarantine;
}
