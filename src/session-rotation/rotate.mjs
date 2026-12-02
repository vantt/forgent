// rotate.mjs -- replaces a long-lived head session by a fresh one in two steps, never one.
//
// The successor is started next to the old session (`placeHead`, the one launch path of a head) while the old one
// still holds the role. The successor takes the role only by answering: its own hook reports its first turn through
// the request socket (`session answered`), which lands in `markSuccessorAnswered` below, and its own supervisor then moves
// the role in Identity. The executor ends the old session only after it sees the answer on disk, Identity naming the
// successor as the holder, and the answer naming the question the old session had pending. A session is ended by asking
// its own supervisor to stop it (`cancel-requested.json`): the supervisor stops the agent and its release step closes
// the pane, which the Session Host's `retire` cannot do while an agent is the pane's foreground. Any failure ends the
// successor and leaves the old session alone, with one incident line under the lineage folder.
//
// Authority: Identity alone says who holds the role; this module owns the two-step replacement and the lineage files;
// the run supervisor only transports the verbs that reach it (`head-request.mjs`); `placeHead` starts the head.
//
// Files under `.fgos/runtime/session-rotation/<persona>-<name>/` (the folder the handoffs and the placement live in):
// `rotation.json` (the pending rotation: its id, successor key and generation, reason, the old session, its pending question),
// `answered.json` (the successor's first answer), `incidents.jsonl`, `rotation.log`, and `request-<id>.json` while a
// request waits for its executor. One lock per lineage (`session-rotation`) admits one rotation at a time.

import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { replaceDurably } from '../native/door.mjs';
import { judge, selfRecord } from '../native/process-identity.mjs';
import { listAssignmentRuns } from '../runner/dispatch/assignment-layout.mjs';
import { readConfig } from '../config/facade.mjs';
import { acquireSync, createLockScope, probe } from '../holder-lock/index.mjs';
import { requestCancel } from '../run-supervisor/cancel-registry.mjs';
import {
  activeActivationId, assertHeadArgs, headKeyOf, headRoleOf, identityHolder, lineageDirOf, nextHeadGeneration, placeHead, readHeadPlacement, slotKeyOf, writeHeadPlacement,
} from '../session-host/head-start.mjs';
import { taskOfHead } from '../session-host/head-plan.mjs';
import { requestHeadRestoreRole } from '../session-host/head-request-client.mjs';
import { readLastAssistantMessage } from '../session-host/client.mjs';
import { seatSessionDir } from '../runner/dispatch/confinement/authority.mjs';
import { activeReleaseEntry, envForRelease, spawnDetachedCli } from '../util/spawn-detached-fgos.mjs';
import { HANDOFF_REASONS, redactText, writeHandoff } from './handoff-store.mjs';
import { resolveActiveHostBin, routeEnv } from '../util/host-bin-path.mjs';
import { fgosDirFromRoot } from '../util/fgos-file-registry.mjs';
import { providerCapacityStatePaths, quarantineProviderAccount } from '../runner/dispatch/provider-capacity.mjs';

// Sleep writes a handoff but stops the head; it must never launch a rotation successor.
export const ROTATION_REASONS = Object.freeze(HANDOFF_REASONS.filter((reason) => reason !== 'sleep'));
/** The reason of a stop that measured below soft: nothing is rotated, the stop is only recorded. */
export const NO_ROTATION_REASON = 'none';
export const STOP_TRACE_FILE = 'stop-trace.jsonl';
const TRACE_MAX_BYTES = 256 * 1024;
const TRACE_KEEP_LINES = 500;
export const ROTATION_LOCK = 'session-rotation';
const ENTRY = fileURLToPath(import.meta.url);
const FILE_MODE = 0o600;
const POLL_MS = 1000;
const MAX_TEXT = 8000;
const MAX_LIST = 50;
const DEFAULT_ANSWER_WAIT_MS = 120_000;
const CLOSE_WAIT_MS = 60_000;
// How long a manual rotation waits for the old session to end the turn it asked for the rotation in, so the message
// it writes after the request (where the secretary batches its open questions) is the one handed over.
const FINAL_TURN_WAIT_MS = 60_000;
const STOP_FACT_KEYS = ['sessionId', 'portfolio', 'delta', 'lastAssistantMessage', 'pendingQuestion', 'sessionCrons', 'backgroundTasks', 'quota'];
const CRON_FACT_KEYS = ['schedule', 'prompt', 'recurring'];
const TASK_FACT_KEYS = ['id', 'command', 'description'];

export class RotationError extends Error {
  constructor(code, message, extra = {}) {
    super(message);
    this.name = 'RotationError';
    this.code = code;
    Object.assign(this, extra);
  }
}

const fail = (code, message) => { throw new RotationError(code, message); };

/** `{ sessionId?, portfolio?, delta?, lastAssistantMessage?, pendingQuestion?, sessionCrons?, backgroundTasks?, quota? }` checked and bounded; anything else is refused. */
export function checkStopFacts(facts) {
  if (facts === undefined || facts === null) return {};
  if (typeof facts !== 'object' || Array.isArray(facts)) fail('bad-stop-facts', 'stopFacts must be an object');
  const out = {};
  for (const [key, value] of Object.entries(facts)) {
    if (!STOP_FACT_KEYS.includes(key)) fail('bad-stop-facts', `unknown stop fact ${JSON.stringify(key)}`);
    if (key === 'portfolio') {
      if (!Array.isArray(value) || value.length > MAX_LIST || value.some((p) => typeof p !== 'string' || p === '' || p.length > 300)) fail('bad-stop-facts', `portfolio must be at most ${MAX_LIST} paths`);
    } else if (key === 'sessionCrons' || key === 'backgroundTasks') {
      if (!Array.isArray(value) || value.length > 20) fail('bad-stop-facts', `${key} must be an array of at most 20 entries`);
      const allowed = key === 'sessionCrons' ? CRON_FACT_KEYS : TASK_FACT_KEYS;
      for (const item of value) {
        if (!item || typeof item !== 'object' || Array.isArray(item)) fail('bad-stop-facts', `${key} entries must be objects`);
        for (const [field, val] of Object.entries(item)) {
          if (!allowed.includes(field)) fail('bad-stop-facts', `unknown ${key} entry field ${JSON.stringify(field)}`);
          if (field === 'recurring') {
            if (typeof val !== 'boolean') fail('bad-stop-facts', `${key} entry field recurring must be a boolean`);
          } else if (typeof val !== 'string' || val.length > MAX_TEXT) {
            fail('bad-stop-facts', `${key} entry field ${field} must be a string of at most ${MAX_TEXT} characters`);
          }
        }
      }
    } else if (key === 'quota') {
      if (!value || typeof value !== 'object' || Array.isArray(value)) fail('bad-stop-facts', 'quota must be an object');
      for (const [field, val] of Object.entries(value)) {
        if (!['weeklyUsed', 'resetsAt'].includes(field)) fail('bad-stop-facts', `unknown quota field ${JSON.stringify(field)}`);
        if (field === 'weeklyUsed') {
          if (typeof val !== 'number' || !Number.isFinite(val)) fail('bad-stop-facts', 'quota field weeklyUsed must be a number');
        } else if (field === 'resetsAt') {
          if (val !== null && (typeof val !== 'string' || val.length > MAX_TEXT)) {
            fail('bad-stop-facts', 'quota field resetsAt must be a string');
          }
        }
      }
      if (typeof value.weeklyUsed !== 'number' || !Number.isFinite(value.weeklyUsed)) {
        fail('bad-stop-facts', 'quota field weeklyUsed must be a number');
      }
    } else if (value !== null && (typeof value !== 'string' || value.length > MAX_TEXT)) {
      fail('bad-stop-facts', `${key} must be a string of at most ${MAX_TEXT} characters`);
    }
    out[key] = value;
  }
  return out;
}

const MEASURE_SOURCES = ['sidecar', 'transcript'];

/** What a stop measured and decided: `{ fraction, source, stale, decision }`, or null when it measured nothing. Anything else is refused. */
export function checkMeasure(measure) {
  if (measure === undefined) return undefined;
  if (measure === null || typeof measure !== 'object' || Array.isArray(measure)) fail('bad-measure', 'measure must be an object');
  const extra = Object.keys(measure).filter((k) => !['fraction', 'source', 'stale', 'decision'].includes(k));
  if (extra.length) fail('bad-measure', `unknown measure field ${JSON.stringify(extra[0])}`);
  const { fraction, source, stale, decision } = measure;
  if (fraction !== null && !(typeof fraction === 'number' && Number.isFinite(fraction) && fraction >= 0)) fail('bad-measure', 'fraction must be a number of at least 0, or null');
  if (source !== null && !MEASURE_SOURCES.includes(source)) fail('bad-measure', `source must be ${MEASURE_SOURCES.join(' or ')}, or null`);
  if (typeof stale !== 'boolean') fail('bad-measure', 'stale must be a boolean');
  if (typeof decision !== 'string' || decision === '' || decision.length > 60) fail('bad-measure', 'decision must be a string of 1 to 60 characters');
  return { fraction, source, stale, decision };
}

function checkRequest({ persona, name, reason, stopFacts, projectRoot, measure }) {
  try { assertHeadArgs({ persona, name, projectRoot }); } catch (err) { fail(err.code ?? 'bad-args', err.message); }
  const checkedMeasure = checkMeasure(measure);
  const traceOnly = reason === NO_ROTATION_REASON && checkedMeasure !== undefined;
  if (!traceOnly && !ROTATION_REASONS.includes(reason)) fail('bad-reason', `reason must be one of ${ROTATION_REASONS.join(', ')}, got ${JSON.stringify(reason)}`);
  return { persona, name, reason, projectRoot, stopFacts: checkStopFacts(stopFacts), ...(checkedMeasure ? { measure: checkedMeasure } : {}) };
}

// ---- the token the answer must echo ---------------------------------------------------------------

const ROTATION_ID_PREFIX = 'Rotation id: ';
const ROTATION_ID_PATTERN = /^[a-f0-9]{16}$/;

/** The line of a handoff that carries the rotation id; the successor reads its id from it and echoes it exactly. */
export const rotationIdLine = (id) => `${ROTATION_ID_PREFIX}${id}`;

/** The rotation id a handoff text carries, or null. */
export function rotationIdOf(handoffText) {
  const match = new RegExp(`^${ROTATION_ID_PREFIX}([a-f0-9]{16})$`, 'm').exec(String(handoffText));
  return match ? match[1] : null;
}

// ---- lineage files ---------------------------------------------------------------------------------

const readJson = (file) => {
  try { return JSON.parse(fs.readFileSync(file, 'utf8')); } catch (err) {
    if (err.code === 'ENOENT' || err instanceof SyntaxError) return null;
    throw err;
  }
};
const writeJson = (dir, file, value) => {
  fs.mkdirSync(dir, { recursive: true, mode: 0o700 });
  replaceDurably(dir, file, `${JSON.stringify(value)}\n`, FILE_MODE);
};
const incident = (dir, line) => {
  try {
    fs.mkdirSync(dir, { recursive: true, mode: 0o700 });
    fs.appendFileSync(path.join(dir, 'incidents.jsonl'), `${JSON.stringify({ at: new Date().toISOString(), ...line })}\n`, { mode: FILE_MODE });
  } catch { /* the incident line is best effort; the returned reason is the record that matters */ }
};

function logRotation(dir, message) {
  try {
    fs.mkdirSync(dir, { recursive: true, mode: 0o700 });
    const line = `[${new Date().toISOString()}] ${message}\n`;
    fs.appendFileSync(path.join(dir, 'rotation.log'), line, { mode: FILE_MODE });
  } catch { /* logging to rotation.log is best effort */ }
}

function findPredecessorLease(persona, name, gen, runtimeDir, ports) {
  if (ports?.predecessorLease) return ports.predecessorLease;
  if (!gen) return null;
  const assignmentId = headKeyOf(persona, name, gen);
  const statePath = (ports?.providerCapacityStatePaths ?? providerCapacityStatePaths)(runtimeDir).statePath;
  let state = null;
  try {
    if (fs.existsSync(statePath)) {
      state = JSON.parse(fs.readFileSync(statePath, 'utf8'));
    }
  } catch {
    state = null;
  }
  const assignments = state?.assignments ?? {};
  const heldKey = Object.keys(assignments).find((k) => k.endsWith(`:${assignmentId}`));
  if (!heldKey) return null;
  const provider = heldKey.slice(0, -(assignmentId.length + 1));
  const accountId = assignments[heldKey]?.accountId;
  if (!provider || !accountId) return null;
  return { provider, accountId };
}

/**
 * Appends one line for a stop to the lineage's `stop-trace.jsonl` (what the stop measured, decided and how the request
 * ended). Best effort like an incident line; the file is cut to its newest lines once it passes its byte bound.
 */
export function recordStopTrace(dir, line) {
  try {
    fs.mkdirSync(dir, { recursive: true, mode: 0o700 });
    const file = path.join(dir, STOP_TRACE_FILE);
    fs.appendFileSync(file, `${JSON.stringify({ at: new Date().toISOString(), ...line })}\n`, { mode: FILE_MODE });
    if (fs.statSync(file).size > TRACE_MAX_BYTES) {
      const kept = fs.readFileSync(file, 'utf8').split('\n').filter(Boolean).slice(-TRACE_KEEP_LINES);
      replaceDurably(dir, STOP_TRACE_FILE, `${kept.join('\n')}\n`, FILE_MODE);
    }
  } catch { /* the trace is best effort; the rotation itself never depends on it */ }
}

/** The newest measured fraction in append order, ignoring unmeasured or torn trace lines. Reads only. */
export function latestContextFraction(dir) {
  let text;
  try { text = fs.readFileSync(path.join(dir, STOP_TRACE_FILE), 'utf8'); } catch (err) {
    if (err.code === 'ENOENT') return null;
    throw err;
  }
  for (const line of text.split('\n').reverse()) {
    let fraction;
    try { ({ fraction } = JSON.parse(line)); } catch { continue; }
    if (typeof fraction === 'number' && Number.isFinite(fraction) && fraction >= 0) return fraction;
  }
  return null;
}

// ---- the successor's answer ------------------------------------------------------------------------

/**
 * Records the first answer of the successor, the one fact the executor waits for. Called through the request socket
 * (`session answered`) with the successor's own `key` (its attempt's unit run id, from the envelope, never from the
 * sandbox). Refused `no-rotation-pending` when this lineage has no rotation waiting for that key (the executor removes
 * `rotation.json` before it gives up, so a late answer is refused), and `answer-mismatch` when `rotationId` is not
 * exactly the pending rotation's id; the role does not move in either case. This is the one place the answer is
 * checked. `{ sessionId, rotationId, message }` are the successor's Identity session id, the id it read from its
 * handoff (`rotationIdLine`) and its last assistant message, kept as evidence.
 */
export function markSuccessorAnswered({ projectRoot, persona, name, key, sessionId, rotationId, message }, ports = {}) {
  const { now = () => new Date() } = ports;
  try { assertHeadArgs({ persona, name, projectRoot }); } catch (err) { fail(err.code ?? 'bad-args', err.message); }
  if (typeof sessionId !== 'string' || sessionId === '' || sessionId.length > 200) fail('bad-args', 'sessionId must be a non-empty string');
  if (typeof rotationId !== 'string' || !ROTATION_ID_PATTERN.test(rotationId)) fail('bad-args', 'rotationId must be the 16 hex characters of the handoff\'s rotation id line');
  if (typeof message !== 'string' || message.trim() === '' || message.length > MAX_TEXT) fail('bad-args', `message must be a non-empty string of at most ${MAX_TEXT} characters`);
  const dir = lineageDirOf(projectRoot, persona, name);
  if (resolveOrphan({ projectRoot, persona, name }, ports) === false) fail('rotation-in-progress', 'the orphan rotation is being resolved');
  const pending = readJson(path.join(dir, 'rotation.json'));
  if (!pending || pending.successorKey !== key) fail('no-rotation-pending', `${headRoleOf(persona, name)} has no rotation waiting for ${key}`);
  if (rotationId !== pending.id) fail('answer-mismatch', 'rotationId is not the id of the pending rotation');
  const record = { gen: pending.gen, key, sessionId, message: redactText(message), answeredAt: now().toISOString() };
  writeJson(dir, 'answered.json', record);
  return { accepted: true, gen: pending.gen };
}

// ---- default ports ---------------------------------------------------------------------------------

const lockParams = (projectRoot, persona, name) => ({ fgosDir: fgosDirFromRoot(projectRoot), id: `${persona}-${name}` });

/** Whether a rotation of this lineage holds its lock right now (a shared try on the lock file; nothing is taken). */
export function rotationHolds({ projectRoot, persona, name }) {
  return probe(ROTATION_LOCK, lockParams(projectRoot, persona, name)).result === 'held';
}

/** The lock of one lineage, taken without waiting: `{ release }` or null when a rotation already holds it. */
function takeLock({ projectRoot, persona, name }) {
  const answer = acquireSync(createLockScope(ROTATION_LOCK), ROTATION_LOCK, lockParams(projectRoot, persona, name));
  return answer.result === 'acquired' ? { release: () => answer.handle.release() } : null;
}

function readRotationConfig(projectRoot) {
  return readConfig({ projectRoot, sections: ['sessionRotation'] }).value.sessionRotation;
}

/** Asks the old head's own supervisor, over its request socket, to register its role again; throws when it cannot. */
async function askRestoreRole({ runDir, persona, name }) {
  const socketPath = readJson(path.join(runDir, 'envelope.json'))?.session?.requestSocketPath;
  return requestHeadRestoreRole({ persona, name }, { socketPath });
}

/**
 * Whether the host's one activity classifier calls the head `role` logged out: `session read <role> --json` through the
 * active host binary, true only when its `activity` is `logged-out`. A missing host, a refusal, an unreadable answer or
 * any other activity is false. `run` and `resolveBin` are the test seams.
 */
export function hostSaysLoggedOut(role, projectRoot, { run = spawnSync, resolveBin = resolveActiveHostBin } = {}) {
  try {
    const { bin } = resolveBin({ cwd: projectRoot });
    if (!bin) return false;
    const out = run(bin, ['session', 'read', role, '--lines', '1', '--json'], { cwd: projectRoot, env: routeEnv(), encoding: 'utf8', timeout: 20_000 });
    if (out.error || out.status !== 0) return false;
    const answer = JSON.parse(out.stdout);
    return (answer?.data ?? answer)?.activity === 'logged-out';
  } catch { return false; }
}

const realClock = { now: () => Date.now(), sleep: (ms) => new Promise((resolve) => setTimeout(resolve, ms)) };

const CUT_MARKER = '…(earlier text cut)\n';
/**
 * `text` within `MAX_TEXT` UTF-16 units, keeping its END: a head batches its open questions at the end of its last
 * message, so a longer text loses its beginning, marked by `CUT_MARKER`, never inside a surrogate pair.
 */
const bounded = (text) => {
  if (text.length <= MAX_TEXT) return text;
  const tail = text.slice(text.length - (MAX_TEXT - CUT_MARKER.length));
  return `${CUT_MARKER}${/^[\uDC00-\uDFFF]/.test(tail) ? tail.slice(1) : tail}`;
};

/**
 * The old head's last assistant message, for a rotation no Stop hook carried it for (a manual one): read by the
 * session-host route from the newest transcript in the session folder the old launch kept or declared, after the
 * old session ended its turn (at most `FINAL_TURN_WAIT_MS`). When it cannot be read, the text says why, so the
 * handoff shows the gap instead of an empty section.
 */
async function lastMessageOfOld(old, ports, clock) {
  const sessionDir = ports.sessionDir ?? seatSessionDir;
  const read = ports.lastMessage ?? readLastAssistantMessage;
  const until = clock.now() + (ports.finalTurnWaitMs ?? FINAL_TURN_WAIT_MS);
  for (;;) {
    const projectsDir = sessionDir(old.runDir, old.placement?.key);
    if (!projectsDir) return '(not found: the old session\'s launch recorded no session folder)';
    let answer;
    try {
      answer = await read({ projectsDir });
    } catch (err) {
      const msg = String(err?.message ?? err);
      if (msg.includes('not a readable directory') && clock.now() < until) {
        await clock.sleep(ports.pollMs ?? POLL_MS);
        continue;
      }
      return `(not found: the old session's transcript could not be read: ${err?.code ?? err?.message ?? err})`;
    }
    if (answer.result !== 'found') {
      const detail = String(answer.detail ?? answer.result);
      if (detail.includes('not a readable directory') && clock.now() < until) {
        await clock.sleep(ports.pollMs ?? POLL_MS);
        continue;
      }
      return `(not found: ${answer.detail ?? answer.result})`;
    }
    if (answer.turnEnded || clock.now() >= until) {
      return typeof answer.message === 'string' && answer.message !== '' ? bounded(answer.message) : '(the old session wrote no assistant message)';
    }
    await clock.sleep(ports.pollMs ?? POLL_MS);
  }
}

/** The portfolio a successor of `persona` rereads: `sessionRotation.personas.<persona>.reload`, bounded as stop facts are. */
const reloadOf = (config, persona) => (config.personas?.[persona]?.reload ?? [])
  .filter((p) => typeof p === 'string' && p !== '' && p.length <= 300).slice(0, MAX_LIST);

/** The portfolio entries that exist in the project; a path the project does not have is left out quietly. */
/** The placement-record field naming the activation the project runs now (none when it cannot be read). */
const activationField = (projectRoot) => {
  const activationId = activeActivationId(projectRoot);
  return activationId ? { activationId } : {};
};

const existingIn = (projectRoot, portfolio) => portfolio.filter((p) => !path.isAbsolute(p) && fs.existsSync(path.join(projectRoot, p)));

// ---- orphan resolution -----------------------------------------------------------------------------

/** The launch may have finished just before the executor died, before it could save the returned placement. */
function orphanSuccessor(pending, projectRoot, persona) {
  if (pending.successor) return pending.successor;
  const run = [...listAssignmentRuns(fgosDirFromRoot(projectRoot))]
    .filter((r) => r.assignmentId === pending.successorKey)
    .sort((a, b) => a.attempt.localeCompare(b.attempt)).at(-1);
  const envelope = run && readJson(path.join(run.runDir, 'envelope.json'));
  if (!run) return null;
  if (!envelope?.slot?.key) return { runDir: run.runDir };
  return { key: envelope.slot.key, placement: { host: 'terminal', key: envelope.slot.key }, runDir: run.runDir, persona };
}

/** Malformed and legacy records are not process identities and must never reach the native judge. */
function executorVerdict(pending, ports) {
  const record = pending?.executor;
  if (!record || !Number.isInteger(record.pid) || record.pid <= 0 || typeof record.startTime !== 'string' || !record.startTime) return 'unknown';
  return (ports.judge ?? judge)(record);
}

/** Only a proven-dead executor is reclaimed. False means its recovery lock was busy. */
function resolveOrphan({ projectRoot, persona, name }, ports) {
  const dir = lineageDirOf(projectRoot, persona, name);
  const file = path.join(dir, 'rotation.json');
  const dead = (p) => executorVerdict(p, ports) === 'dead';
  if (!dead(readJson(file))) return;
  const lock = (ports.lock ?? takeLock)({ projectRoot, persona, name });
  if (!lock) return false;
  try {
    const pending = readJson(file);
    if (!dead(pending)) return;
    const role = headRoleOf(persona, name);
    const holder = (ports.identity ?? ((ask) => identityHolder(ask.role, ask.projectRoot)))({ role, projectRoot });
    const successor = orphanSuccessor(pending, projectRoot, persona);
    const answered = readJson(path.join(dir, 'answered.json'));
    const head = holder.record?.ids?.head;
    const holds = holder.live && (
      (answered?.gen === pending.gen && answered.key === pending.successorKey && holder.session === answered.sessionId)
      || (head?.persona === persona && head.name === name && head.gen === pending.gen)
      || (successor?.placement?.key && slotKeyOf(holder.record) === successor.placement.key)
    );
    const end = ports.end ?? ((runDir) => requestCancel(runDir, 'session-rotation'));
    const old = pending.old ?? readHeadPlacement(dir);
    const complete = holds && !!successor?.runDir;
    if (complete) {
      if (!successor.placement?.key) fail('placement-unknown', 'the orphan rotation has no recorded successor placement');
      if (!old?.runDir) fail('placement-unknown', 'the orphan rotation has no recorded head placement');
      (ports.recordPlacement ?? writeHeadPlacement)(dir, { role, gen: pending.gen, placement: successor.placement, runDir: successor.runDir, persona: successor.persona, startedAt: pending.startedAt, ...activationField(projectRoot) });
      if (!end(old.runDir)) fail('cancel-unwritable', 'the orphan rotation could not request the old head to stop');
    } else if (successor?.runDir && !end(successor.runDir)) {
      fail('cancel-unwritable', 'the orphan rotation could not request the successor to stop');
    }
    fs.rmSync(file, { force: true });
    incident(dir, { event: 'resolved-orphan', role, id: pending.id, outcome: complete ? 'completed' : 'abandoned' });
  } finally {
    lock.release();
  }
}

// ---- the executor ----------------------------------------------------------------------------------

/**
 * Rotates the head session of `persona` and `name` into a successor and returns `{ rotated: true, key, gen }`, or
 * `{ rotated: false, reason }` with the old session still alive. `reason` is `soft`, `hard` or `manual`; `stopFacts`
 * are what the old session's last stop knew (`sessionId`, `portfolio`, `delta`, `lastAssistantMessage`,
 * `pendingQuestion`) and go into the handoff, which also carries the rotation id the successor must echo.
 *
 * `ports` (all optional, for tests): `end(runDir) -> boolean` (asks that session attempt's supervisor to stop it),
 * `identity({ role, projectRoot }) -> { live, session, record }`, `lock(lineage) -> { release } | null`, `place` (`placeHead`),
 * `placePorts` (its ports), `config(projectRoot)`, `clock { now, sleep }`, `pollMs`, `selfRecord()` and `judge(record)`
 * (the process door; orphan recovery uses the synchronous Identity/lock/end ports like the answer entry), and for a manual rotation
 * `sessionDir(runDir, launchCommandId)` (`seatSessionDir`), `lastMessage({ projectsDir })` (the session-host route's
 * `last-message`) and `finalTurnWaitMs`. The handoff and `latest.json` record `reason` as the rotation kind, and a
 * handoff without a stop-fact portfolio lists the persona's `sessionRotation.personas.<persona>.reload`; an entry
 * the project does not have is left out. A rotation already running for the lineage is a no-op (`rotation-in-progress`).
 */
export async function rotateHeadSession(request, ports = {}) {
  const { persona, name, reason, projectRoot, stopFacts } = checkRequest(request);
  const role = headRoleOf(persona, name);
  const dir = lineageDirOf(projectRoot, persona, name);
  if (resolveOrphan({ projectRoot, persona, name }, ports) === false) return { rotated: false, reason: 'rotation-in-progress' };
  const lock = (ports.lock ?? takeLock)({ projectRoot, persona, name });
  if (!lock) return { rotated: false, reason: 'rotation-in-progress' };
  if (executorVerdict(readJson(path.join(dir, 'rotation.json')), ports) === 'alive') {
    lock.release();
    return { rotated: false, reason: 'rotation-in-progress' };
  }
  const end = ports.end ?? ((runDir) => requestCancel(runDir, 'session-rotation'));
  const recordPlacement = ports.recordPlacement ?? writeHeadPlacement;
  const clock = ports.clock ?? realClock;
  const whoHolds = ports.identity ?? ((ask) => identityHolder(ask.role, ask.projectRoot));
  const pendingFile = path.join(dir, 'rotation.json');
  let old = null;
  let gen = null;
  let successorKey = null;
  let successor = null;

  // The successor holds the role from here on and is never ended by this path: each step reports its own failure as an
  // incident and the next one still runs.
  const complete = (answered, how) => {
    const step = (name_, fn) => {
      try { return fn(); } catch (err) {
        incident(dir, { event: 'step-failed', step: name_, role, detail: String(err.message ?? err).slice(0, 300) });
        return false;
      }
    };
    step('record-placement', () => recordPlacement(dir, { role, gen, placement: successor.placement, runDir: successor.runDir, persona: successor.persona, startedAt: new Date(clock.now()).toISOString(), ...activationField(projectRoot) }));
    step('clear-pending', () => fs.rmSync(pendingFile, { force: true }));
    const oldEnded = step('end-old', () => end(old.runDir)) === true;
    if (!oldEnded) incident(dir, { event: 'old-not-ended', role, code: 'cancel-unwritable', detail: `no stop request could be written for ${old.runDir}` });
    if (how) incident(dir, { event: 'rotation-completed', role, how, session: answered.sessionId });
    return { rotated: true, key: successor.key, gen, oldEnded };
  };

  // After a rotation outcome exactly one live head holds the role. A take that landed on the successor after it was
  // asked to stop leaves nobody holding it: once its attempt has closed, the old head registers the role again through
  // its own supervisor (Identity refuses when any live session holds it); if the old head is gone too, say so and stop.
  const keepOneHolder = async () => {
    const closed = ports.closed ?? ((runDir) => fs.existsSync(path.join(runDir, 'closed.json')));
    const until = clock.now() + CLOSE_WAIT_MS;
    while (!closed(successor.runDir) && clock.now() < until) await clock.sleep(ports.pollMs ?? POLL_MS);
    if (!closed(successor.runDir)) incident(dir, { event: 'successor-not-closed', role, detail: `${successor.runDir} has no closed record after ${CLOSE_WAIT_MS} ms` });
    let holder;
    try { holder = await whoHolds({ role, projectRoot }); } catch (err) {
      incident(dir, { event: 'role-unchecked', role, detail: `Identity could not say who holds the role (${err.code ?? err.message})` });
      return;
    }
    if (holder.live) return;
    try {
      await (ports.restoreRole ?? askRestoreRole)({ runDir: old.runDir, persona, name });
      incident(dir, { event: 'role-restored', role, detail: 'a late take landed on the ended successor; the old head registered the role again' });
    } catch (err) {
      incident(dir, { event: 'no-live-head', role, detail: `nobody holds the role and the old head could not take it back (${err.code ?? err.message})` });
    }
  };

  // Identity is the authority on who holds the role: a deadline that passed while the role was moving finishes the
  // rotation instead of ending the role holder. rotation.json goes first, so no later `session answered` is accepted.
  const abandon = async (code, detail) => {
    fs.rmSync(pendingFile, { force: true });
    if (successor) {
      let holder = null;
      try { holder = await whoHolds({ role, projectRoot }); } catch (err) {
        incident(dir, { event: 'rotation-failed', role, code, detail, successor: 'kept', why: `Identity could not say who holds the role (${err.code ?? err.message}), so nothing was ended` });
        return { rotated: false, reason: code, detail, successor: 'kept' };
      }
      const answered = readJson(path.join(dir, 'answered.json'));
      if (holder.live && answered?.gen === gen && answered.key === successorKey && holder.session === answered.sessionId) {
        return complete(answered, `${code}, but Identity already named the successor holder`);
      }
      if (!end(successor.runDir)) incident(dir, { event: 'successor-not-ended', code, detail: `no stop request could be written for ${successor.runDir}` });
      else await keepOneHolder();
    }
    incident(dir, { event: 'rotation-failed', role, code, detail, successor: successor ? 'ended' : 'none' });
    return { rotated: false, reason: code, detail };
  };

  try {
    old = readHeadPlacement(dir);
    if (!old?.runDir) return await abandon('placement-unknown', `${role} has no recorded placement with its run directory under ${dir}`);
    const holder = await whoHolds({ role, projectRoot });
    if (!holder.live) return await abandon('old-not-live', `${role} is not held by a live session, there is nothing to rotate`);
    const config = (ports.config ?? readRotationConfig)(projectRoot);
    const bound = config.answerWaitMs ?? DEFAULT_ANSWER_WAIT_MS;

    const isOldRunStopped = () => {
      if (!old?.runDir) return false;
      if (ports.oldStopped) return ports.oldStopped(old.runDir);
      return fs.existsSync(path.join(old.runDir, 'cancel-requested.json')) || fs.existsSync(path.join(old.runDir, 'closed.json'));
    };

    if (isOldRunStopped()) {
      return await abandon('old-not-live', `${role}: the old run was asked to stop or had closed, there is nothing to rotate`);
    }

    // A head whose login is gone cannot finish a turn or write a handoff: it is not live, so it is stopped here and
    // its successor starts, instead of waiting on a turn that never ends.
    // The fact comes only from the host's one classifier, through `session read` (its `activity` field); any error or
    // unknown answer is "not logged out", so a head is never stopped on doubt.
    const oldLoggedOut = await (ports.loggedOut ?? (() => hostSaysLoggedOut(role, projectRoot)))(old, projectRoot);
    if (oldLoggedOut) {
      incident(dir, { event: 'old-logged-out', role, detail: `${role}'s pane shows an expired login; it is stopped without waiting for its final turn` });
      if (!end(old.runDir)) incident(dir, { event: 'old-not-ended', role, code: 'cancel-unwritable', detail: `no stop request could be written for ${old.runDir}` });
    }

    const id = crypto.randomBytes(8).toString('hex');
    const lastAssistantMessage = stopFacts.lastAssistantMessage
      ?? (oldLoggedOut ? '(not found: the old session\'s login had expired)'
        : reason === 'manual' ? await lastMessageOfOld(old, ports, clock) : null);
    let task = null;
    try {
      task = await (ports.taskOfHead ?? taskOfHead)(projectRoot, persona, name, ports);
    } catch (err) {
      incident(dir, { event: 'task-failed', role, code: err?.code ?? 'task-error', detail: String(err?.message ?? err).slice(0, 300) });
    }
    const taskPath = task?.path ?? null;
    const basePortfolio = stopFacts.portfolio ?? reloadOf(config, persona);
    const candidatePortfolio = taskPath
      ? [taskPath, ...basePortfolio.filter((p) => p !== taskPath)]
      : basePortfolio;
    const portfolio = existingIn(projectRoot, candidatePortfolio);
    const handoff = writeHandoff({
      fgosDir: fgosDirFromRoot(projectRoot), persona, name, sessionId: stopFacts.sessionId ?? old.placement.key,
      rotate: reason, keep: config.keep, portfolio,
      delta: `${rotationIdLine(id)}\n${stopFacts.delta ?? ''}`,
      lastAssistantMessage, pendingQuestion: stopFacts.pendingQuestion ?? null,
      sessionCrons: stopFacts.sessionCrons ?? [],
      backgroundTasks: stopFacts.backgroundTasks ?? [],
    });

    gen = nextHeadGeneration(projectRoot, persona, name);
    successorKey = headKeyOf(persona, name, gen);
    fs.rmSync(path.join(dir, 'answered.json'), { force: true });
    writeJson(dir, 'rotation.json', {
      id, successorKey, gen, reason, handoff: handoff.file, oldKey: old.placement.key, oldSession: holder.session ?? null,
      pendingQuestion: stopFacts.pendingQuestion ?? null, startedAt: new Date(clock.now()).toISOString(),
      executor: (ports.selfRecord ?? selfRecord)(), old,
    });

    if (stopFacts.quota) {
      const lease = findPredecessorLease(persona, name, old?.gen, ports.runtimeDir, ports);
      const resetsAt = stopFacts.quota.resetsAt;
      if (!lease) {
        logRotation(dir, `missing lease record for quota rotation of ${role}`);
      }
      if (!resetsAt || typeof resetsAt !== 'string' || !resetsAt.trim()) {
        logRotation(dir, `missing reset time for quota rotation of ${role}`);
      }
      if (lease && resetsAt && typeof resetsAt === 'string' && resetsAt.trim()) {
        try {
          const quarantine = ports.quarantineProviderAccount ?? quarantineProviderAccount;
          quarantine({
            provider: lease.provider,
            accountId: lease.accountId,
            reasonCode: 'quota-limit',
            until: resetsAt,
            resetKnown: true,
            runtimeDir: ports.runtimeDir,
          });
        } catch (err) {
          logRotation(dir, `failed to quarantine account ${lease.provider}/${lease.accountId}: ${err.message}`);
        }
      }
    }

    try {
      // The successor's tab opens beside the slot the role holder's Identity record names.
      successor = await (ports.place ?? placeHead)({ persona, name, projectRoot, beside: slotKeyOf(holder.record), gen }, { runtimeDir: ports.runtimeDir, ...(ports.placePorts ?? {}) });
      writeJson(dir, 'rotation.json', { ...readJson(pendingFile), successor });
    } catch (err) {
      if (!oldLoggedOut && isOldRunStopped()) {
        const errCode = err?.code ?? err?.message ?? String(err);
        return await abandon('old-not-live', `${role}: the old run was asked to stop or had closed (${errCode}), there is nothing to rotate`);
      }
      return await abandon(err.code ?? 'start-refused', String(err.message ?? err));
    }

    const deadline = clock.now() + bound;
    let answered = null;
    for (;;) {
      const record = readJson(path.join(dir, 'answered.json'));
      if (record && record.gen === gen && record.key === successorKey) {
        // Two holders seen while the role is being taken is transient: poll again until the deadline.
        let now = null;
        try { now = await whoHolds({ role, projectRoot }); } catch (err) { if (err?.code !== 'identity-ambiguous') throw err; }
        if (now?.live && now.session === record.sessionId) { answered = record; break; }
      }
      if (clock.now() >= deadline) return await abandon('no-answer', `no valid answer from ${successorKey} within ${bound} ms`);
      await clock.sleep(ports.pollMs ?? POLL_MS);
    }
    return complete(answered, null);
  } catch (err) {
    return await abandon(err.code ?? 'internal', String(err.message ?? err).slice(0, 500));
  } finally {
    lock.release();
  }
}

// ---- the one entry callers use ------------------------------------------------------------------------

/**
 * The one entry that asks for a rotation, for every caller (the request socket's `session rotate`, `fgos session rotate`, a
 * hook outside the sandbox): checks the request, writes it under the lineage folder and starts `rotateHeadSession`
 * as a detached process through the one detach door, then returns at once; a Stop hook never waits for a rotation.
 * Returns `{ started: true, pid }`, or `{ started: false, reason }` for `rotation-in-progress` or `spawn-failed`.
 */
export function requestRotation(request, ports = {}) {
  let checked;
  let dir;
  let outcome;
  try {
    checked = checkRequest(request);
    dir = lineageDirOf(checked.projectRoot, checked.persona, checked.name);
    outcome = startRotation(checked, dir, ports);
  } catch (err) {
    if (request?.measure !== undefined) {
      try {
        // A malformed measure still belongs to a Stop, but an invalid lineage must never become a write path.
        assertHeadArgs(request);
        dir ??= lineageDirOf(request.projectRoot, request.persona, request.name);
        incident(dir, { event: 'stop-failed', code: err.code ?? 'internal', detail: String(err.message ?? err).slice(0, 300) });
      } catch { /* recording a failed Stop is best effort, like every incident */ }
    }
    throw err;
  }
  if (checked.measure) {
    const { fraction, source, stale, decision } = checked.measure;
    recordStopTrace(dir, { fraction, source, stale, decision, reason: checked.reason, outcome: outcome.started ? 'started' : outcome.reason });
  }
  return outcome;
}

function startRotation(checked, dir, ports) {
  if (checked.reason === NO_ROTATION_REASON) return { started: false, reason: 'below-threshold' };
  if ((ports.holds ?? rotationHolds)(checked)) return { started: false, reason: 'rotation-in-progress' };
  const file = path.join(dir, `request-${crypto.randomBytes(6).toString('hex')}.json`);
  writeJson(dir, path.basename(file), { ...checked, requestedAt: new Date().toISOString() });
  // The executor, and with it the successor it starts, runs from the active release, never the payload this process sits in.
  let release;
  try { release = (ports.activeRelease ?? activeReleaseEntry)(checked.projectRoot); } catch (err) {
    fs.rmSync(file, { force: true });
    incident(dir, { event: 'rotation-not-started', code: err.code ?? 'activation-unreadable', detail: String(err.message ?? err).slice(0, 300) });
    return { started: false, reason: err.code ?? 'activation-unreadable' };
  }
  const rotatePath = path.join(release.payloadRoot, 'src', 'session-rotation', 'rotate.mjs');
  const spawned = (ports.spawn ?? spawnDetachedCli)({
    executable: process.execPath, args: [rotatePath, '--request', file], cwd: checked.projectRoot, env: envForRelease(ports.env ?? process.env, release), logPath: path.join(dir, 'rotation.log'),
  });
  if (spawned.pid === null) {
    fs.rmSync(file, { force: true });
    incident(dir, { event: 'rotation-not-started', code: 'spawn-failed', detail: spawned.error ?? null });
    return { started: false, reason: 'spawn-failed' };
  }
  return { started: true, pid: spawned.pid };
}

/** The detached process: reads its request file (and removes it), runs the executor and prints one result line. */
async function main(argv) {
  const at = argv.indexOf('--request');
  const file = at >= 0 ? argv[at + 1] : undefined;
  if (!file) { process.stderr.write('usage: rotate.mjs --request <file>\n'); return 2; }
  let request;
  try { request = JSON.parse(fs.readFileSync(file, 'utf8')); } catch (err) {
    process.stdout.write(`${JSON.stringify({ rotated: false, reason: 'bad-request', detail: String(err.message) })}\n`);
    return 1;
  } finally {
    fs.rmSync(file, { force: true });
  }
  const result = await rotateHeadSession(request);
  process.stdout.write(`${JSON.stringify(result)}\n`);
  return result.rotated || result.reason === 'rotation-in-progress' ? 0 : 1;
}

// No top-level await: head-request.mjs imports this module, and the role-restore path imports head-request.mjs while
// the executor runs. An entry still evaluating (awaiting `main`) would wait on that import, which waits on the entry.
if (process.argv[1] && fs.realpathSync(process.argv[1]) === fs.realpathSync(ENTRY)) {
  main(process.argv.slice(2)).then((code) => { process.exitCode = code; }, (err) => {
    process.stderr.write(`${err?.stack ?? err}\n`);
    process.exitCode = 1;
  });
}
