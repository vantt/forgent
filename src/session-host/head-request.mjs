// head-request.mjs -- a head session asks the host for a verb through its one request socket.
//
// A confined head cannot reach herdr, so it cannot start another session itself, and it cannot write the rotation
// files either. Its own run supervisor listens on one socket that the sandbox gets read-only
// (`packages/run-supervisor/contracts/head-request.v1.json`), checks who asks and what the role may ask for, and runs
// the verb outside the sandbox through `fgos internal head-request`, which execs `runHeadRequest` below. Both ends of
// the transport live here: the client the head calls lives in `head-request-client.mjs`; here are the one branch a caller
// uses per verb (`startHead`, `rotateHead`: through the socket when confined, otherwise straight into the use case)
// and the payload entry the supervisor's route child runs. `startHeadSession` stays the one place a head is started
// and `requestRotation` the one entry that asks for a rotation; the socket is only a way to reach them.

import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { CONFINED_MARKER_ENV } from '../config/facade.mjs';
import { HEAD_REQUEST_SOCKET_ENV } from './head-grants.mjs';
import { headPersonas } from './head-grants.mjs';
import { HEAD_ANSWERED_VERB, HEAD_RESTORE_VERB, HEAD_ROTATE_VERB, HEAD_START_VERB, HEAD_STOP_VERB, HEAD_FGOS_VERB, MAX_REQUEST_BYTES, PROTOCOL, requestHead, requestHeadRotate, requestHeadStart } from './head-request-client.mjs';
import { assertHeadArgs, checkRequest, headRoleOf, lineageDirOf, resolveOrphan, startHeadSession } from './head-start.mjs';
import { HeadPlanError, isPlanHeadName, planOfHead, taskOfHead } from './head-plan.mjs';
import { listHeads } from './head-list.mjs';
import { stopHeadSession } from './head-stop.mjs';
import { activeReleaseEntry, envForRelease, spawnDetachedCli } from '../native/spawn-detached-fgos.mjs';
import { observe } from '../native/process-identity.mjs';
import { fgosDirFromRoot } from '../convention/fgos-file-registry.mjs';
import { installOnce, nativeDoor, replaceDurably } from '../native/door.mjs';
import { MAX_TEXT, NO_ROTATION_REASON, ROTATION_ID_PATTERN, fail, incident, readJson, recordStopTrace, rotationHolds, writeJson } from '../session-rotation/rotate.mjs';
import { redactText } from '../session-rotation/handoff-store.mjs';

const confined = (env) => env[CONFINED_MARKER_ENV] === '1';
// `projectRoot` is a path or a function that finds it; only the unconfined branch resolves it, because the lookup probes
// git and writes under the state root, which a sandbox keeps read-only.
const rootOf = (projectRoot) => (typeof projectRoot === 'function' ? projectRoot() : projectRoot);

/**
 * The one door to start a head, whoever asks. A confined session (`FGOS_CONFINED=1`, which the launch door sets in
 * every sandboxed agent) sends the request through its socket; anyone else calls `startHeadSession` directly. The
 * confinement fact is that marker alone, never the socket variable or a masked path: a confined worker has no socket
 * and is refused `no-request-socket`. `args` is `{ persona, name, beside?, forQuestion?, projectRoot? }`; `projectRoot` (a path or a resolver function) is used only
 * outside the sandbox (the supervisor starts a confined caller's head in its own project).
 */
export async function startHead({ persona, name, beside = null, forQuestion = null, projectRoot } = {}, { env = process.env, ports = {}, request = requestHeadStart } = {}) {
  if (confined(env)) {
    return request({ persona, name, ...(beside ? { beside } : {}), ...(forQuestion ? { forQuestion } : {}) }, { socketPath: env[HEAD_REQUEST_SOCKET_ENV] });
  }
  return startHeadSession({ persona, name, beside, forQuestion, projectRoot: rootOf(projectRoot) }, ports);
}

/**
 * The one door to ask for a rotation, whoever asks: a confined head sends `session rotate` through its socket, anyone else
 * calls `requestRotation` directly (`projectRoot` is then required). Returns `{ started, ... }` as `requestRotation` does.
 */
export async function rotateHead({ persona, name, reason, stopFacts, projectRoot } = {}, { env = process.env, ports = {}, request = requestHeadRotate } = {}) {
  if (confined(env)) {
    return request({ persona, name, reason, ...(stopFacts ? { stopFacts } : {}) }, { socketPath: env[HEAD_REQUEST_SOCKET_ENV] });
  }
  return requestRotation({ persona, name, reason, stopFacts, projectRoot: rootOf(projectRoot) }, ports);
}

/** A confined read uses the existing argv request window; its permission stays the host's decision. */
export async function listHeadSessions({ projectRoot } = {}, { env = process.env, ports = {}, request = requestHead } = {}) {
  if (confined(env)) return request(HEAD_FGOS_VERB, { argv: ['session', 'list', '--json'] }, { socketPath: env[HEAD_REQUEST_SOCKET_ENV] });
  return listHeads({ projectRoot: rootOf(projectRoot) }, ports);
}

// ---- the payload entry the supervisor's route child runs ------------------------------------------

const emit = (line) => process.stdout.write(`${JSON.stringify({ v: 1, protocol: PROTOCOL, ...line })}\n`);

function readEnvelope(runDir) {
  const envelope = JSON.parse(fs.readFileSync(path.join(runDir, 'envelope.json'), 'utf8'));
  if (envelope?.v !== 3 || typeof envelope.cwd !== 'string' || envelope.session == null) throw Object.assign(new Error('the envelope is not a session attempt'), { code: 'envelope-invalid' });
  return envelope;
}

const badArgs = (message) => Object.assign(new Error(message), { code: 'bad-args' });

function exactKeys(args, allowed) {
  for (const key of Object.keys(args)) if (!allowed.includes(key)) throw badArgs(`unknown argument ${JSON.stringify(key)}`);
}

/** A lineage verb names `persona` and `name`; they must spell the envelope's own role, so a head acts on its lineage only. */
function ownLineage(args, envelope) {
  if (headRoleOf(args.persona, args.name) !== envelope.session.role) {
    throw Object.assign(new Error(`persona and name do not name this session's role ${envelope.session.role}`), { code: 'role-mismatch' });
  }
}

/** Slightly under the supervisor's 60 s verb bound, so this error, not a kill, is what the head reads. */
// ---- the session lineage verbs, and the ticket of a long `session start` -----------------------------

const ID_PATTERN = /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/;
const HOST_VERB_TIMEOUT_MS = 55_000;
/** A reply frame holds 65536 bytes with its own envelope; a host answer over this is refused rather than lost. */
const HOST_ANSWER_MAX_BYTES = 60_000;

const roleErr = (message) => Object.assign(new Error(message), { code: 'role-mismatch' });
const personaOf = (envelope) => envelope.session.persona ?? null;
/** The two coordinators may stop any head. */
const COORDINATORS = new Set(['secretary', 'supervisor']);

function hostBinOf(envelope) {
  const hostBin = envelope.requestHostBin ?? envelope.hostBin;
  if (typeof hostBin !== 'string' || hostBin === '') throw Object.assign(new Error('the request names no host binary'), { code: 'envelope-invalid' });
  return hostBin;
}

const lastJsonLine = (text) => {
  const whole = String(text ?? '').trim();
  // A host verb's `--json` answer is one pretty-printed document; the route lines (questions, tests) are one line each.
  try { const v = JSON.parse(whole); if (v !== null && typeof v === 'object') return v; } catch { /* more than one document: read it line by line */ }
  for (const line of whole.split('\n').reverse()) {
    try { const v = JSON.parse(line); if (v !== null && typeof v === 'object') return v; } catch { /* not the JSON line */ }
  }
  return null;
};

/**
 * Runs one host verb inside the verb limit and returns its JSON `data` (or the whole line). A non-zero exit throws with the
 * line's own `code` (or `host-failed`); `input` is the verb's stdin; `ports.hostCall({ hostBin, cwd, argv, input? })` replaces the process in a test.
 */
function hostCall({ envelope, projectRoot, argv, input }, ports) {
  const call = { hostBin: hostBinOf(envelope), cwd: projectRoot, argv, ...(input === undefined ? {} : { input }) };
  const run = ports.hostCall ? ports.hostCall(call) : spawnSync(call.hostBin, argv, { cwd: projectRoot, encoding: 'utf8', timeout: HOST_VERB_TIMEOUT_MS, maxBuffer: MAX_REQUEST_BYTES, ...(input === undefined ? {} : { input }) });
  const line = lastJsonLine(run.stdout);
  if (run.status === 0) {
    if (line === null) throw Object.assign(new Error('the host verb printed no JSON document'), { code: 'host-output-unreadable' });
    const data = line.data ?? line;
    const size = Buffer.byteLength(JSON.stringify(data));
    if (size > HOST_ANSWER_MAX_BYTES) throw Object.assign(new Error(`the host verb answered ${size} bytes, over the ${HOST_ANSWER_MAX_BYTES} one reply carries`), { code: 'reply-too-large' });
    return data;
  }
  const { code, message } = refusalOf(run, line);
  throw Object.assign(new Error((message ?? run.error?.message ?? `the host verb ended with exit ${run.status}`).slice(0, 500)), { code: code ?? 'host-failed' });
}

/**
 * The host's refusal of a failed run: its JSON line's `code`/`message` (also under `error`), else the last stderr line
 * `fgos: <message> [<code>]` or `fgos: <code>: <message>` or `fgos: <message>` the host prints with nothing on stdout
 * (the "invocation fault recorded" note after it is not the refusal). A field the host did not give is undefined.
 */
function refusalOf(run, line) {
  const printed = String(run.stderr ?? '').split('\n').filter((l) => l.startsWith('fgos: ') && !l.startsWith('fgos: invocation fault recorded')).pop()?.slice(6).trim();
  const bracketed = printed === undefined ? null : /^(.*) \[([a-z][a-z0-9-]*)\]$/.exec(printed);
  const prefixed = printed === undefined || bracketed ? null : /^([a-z][a-z0-9-]*): (.*)$/.exec(printed);
  const code = line?.code ?? line?.error?.code ?? bracketed?.[2] ?? prefixed?.[1];
  const message = line?.message ?? line?.error?.message ?? bracketed?.[1] ?? prefixed?.[2] ?? printed;
  return { code: /^[a-z][a-z0-9-]*$/.test(code ?? '') ? code : undefined, message: typeof message === 'string' && message !== '' ? message : undefined };
}

// -- tickets

const HEAD_ROLE_PATTERN = /^head:[a-z][a-z0-9-]*$/;
const ticketDirOf = (projectRoot, role) => {
  if (typeof role !== 'string' || !HEAD_ROLE_PATTERN.test(role)) throw Object.assign(new Error(`${JSON.stringify(role)} is not a head role`), { code: 'bad-role' });
  return path.join(fgosDirFromRoot(projectRoot), 'runtime', 'head-tickets', role.replace(/^head:/, ''));
};

function writeTicket(file, ticket, { exclusive = false } = {}) {
  const dir = path.dirname(file);
  fs.mkdirSync(dir, { recursive: true, mode: 0o700 });
  const bytes = `${JSON.stringify(ticket)}\n`;
  if (!exclusive) {
    replaceDurably(dir, path.basename(file), bytes, 0o600);
  } else if (installOnce(dir, path.basename(file), bytes, 0o600) === 'already-exists') {
    throw Object.assign(new Error(`ticket ${ticket.id} already exists`), { code: 'ticket-used' });
  }
}

const readTicketFile = (file) => {
  try { return JSON.parse(fs.readFileSync(file, 'utf8')); } catch (err) {
    if (err.code === 'ENOENT' || err instanceof SyntaxError) return null;
    throw err;
  }
};

/** The ticket's runner is the host's (`fgos internal head-ticket`), which settles it and wakes the head. */
function spawnRunner({ ticketFile, cwd, hostBin }) {
  const env = { ...process.env };
  delete env.FGOS_DISPATCH_DEPTH;
  return spawnDetachedCli({ args: ['internal', 'head-ticket', '--ticket', ticketFile], executable: hostBin, cwd, env });
}


/**
 * Writes the ticket of a long verb and starts its detached runner; answers at once. The request id is the ticket id; a
 * second ticket with the same id is `ticket-used`. The host's runner is the file's only writer after this; `fgos request result`
 * reads it.
 */
function startTicket({ id, verb, argv, envelope, projectRoot, ports }) {
  if (typeof id !== 'string' || !ID_PATTERN.test(id)) throw badArgs('the request id is not a ticket id');
  const file = path.join(ticketDirOf(projectRoot, envelope.session.role), `${id}.json`);
  const ticket = { id, verb, state: 'running', runner: null, startedAt: new Date().toISOString(), hostBin: hostBinOf(envelope), argv, cwd: projectRoot };
  writeTicket(file, ticket, { exclusive: true });
  const started = (ports.spawnRunner ?? spawnRunner)({ ticketFile: file, cwd: projectRoot, hostBin: ticket.hostBin });
  if (!started?.pid) {
    writeTicket(file, { ...ticket, state: 'failed', code: 'spawn-failed', endedAt: new Date().toISOString() });
    throw Object.assign(new Error(`the runner of ticket ${id} did not start: ${started?.error ?? 'no pid'}`), { code: 'spawn-failed' });
  }
  // The runner's identity is on the ticket before the reply, so a runner that dies at once still reads `failed`/`runner-gone`.
  const identity = (ports.observe ?? observe)(started.pid);
  const current = readTicketFile(file);
  if (identity && current?.state === 'running' && !current.runner) writeTicket(file, { ...current, runner: identity });
  return { ticket: id, state: 'running' };
}

/** Whether a `session start` is a planner that claims a discussion or a backlog row before launch (a draft plan, a shaper and every other persona claim nothing). A task that does not resolve is the inline start's refusal to give. */
async function claimsItem({ persona, name, beside, projectRoot, ports }) {
  if (persona !== 'planner' || typeof name !== 'string' || beside) return false;
  try {
    const task = await (ports.taskOfHead ?? ((root, p, n) => taskOfHead(root, p, n, { planOfHead: ports.planOfHead })))(projectRoot, persona, name);
    return task?.kind === 'discussion' || task?.kind === 'backlog';
  } catch { return false; }
}

// -- session stop

/** The asker of an answered owner question holds `role`: the host's `questions --answered --json` rows carry `asker.roles`. A host failure surfaces with its own code. */
function askerAnswered({ envelope, projectRoot, role, ports }) {
  if (ports.askerAnswered) return ports.askerAnswered(role);
  const rows = hostCall({ envelope, projectRoot, argv: ['questions', '--answered', '--json'] }, ports);
  const list = Array.isArray(rows) ? rows : (rows.questions ?? []);
  return Array.isArray(list) && list.some((q) => Array.isArray(q?.asker?.roles) && q.asker.roles.includes(role));
}

async function stopVerb({ args, envelope, projectRoot, ports }) {
  exactKeys(args, ['persona', 'name', 'reason', 'wakeAt', 'plan', 'phase']);
  if (args.reason !== undefined && (typeof args.reason !== 'string' || args.reason.length > 200)) throw badArgs('reason must be a string of at most 200 characters');
  assertHeadArgs({ persona: args.persona, name: args.name, projectRoot });
  const role = headRoleOf(args.persona, args.name);
  const planHead = () => {
    try { return isPlanHeadName(projectRoot, args.persona, args.name, ports.plan ?? {}); } catch (err) {
      if (err instanceof HeadPlanError) return false; // a project without a handle has no plan heads; the other rules still apply
      throw err;
    }
  };
  // The two coordinators may end any head; this door ends heads only, so a persona that holds no head grant is not theirs.
  const coordinator = COORDINATORS.has(personaOf(envelope));
  const heads = headPersonas(ports.table ?? nativeDoor().sessionHost);
  if (coordinator && !heads.includes(args.persona)) {
    throw Object.assign(new Error(`${role} is not a head: "${args.persona}" is no head persona (${heads.join(', ')}), so this door cannot stop it`), { code: 'stop-target-not-head' });
  }
  const allowed = coordinator || role === envelope.session.role || planHead() || askerAnswered({ envelope, projectRoot, role, ports });
  if (!allowed) throw roleErr(`${role} is not a lead or planner of this project, the asker of an answered question, or this session's own role`);
  return stopHeadSession({ persona: args.persona, name: args.name, projectRoot, reason: args.reason ?? null, wakeAt: args.wakeAt ?? null, plan: args.plan ?? null, phase: args.phase ?? null }, ports.stop ?? {});
}

/**
 * Runs the verb of one request for the attempt in `runDir`, in this attempt's project: `session start`, `session rotate`,
 * `session answered`, `session restore role` (which only checks its arguments: the supervisor registers the role) and
 * `session stop`. The host answers every other verb itself (the `questions *` verbs and the relay verbs `land`, `run`,
 * ...: `packages/run-supervisor/rust/src/head_relay.rs`; the verbs that only forward an `fgos` argv:
 * `packages/session-host/rust`). Returns `{ exit, line }`: the one JSON line to print, `{result: 'done', data}` or
 * `{result: 'error', code, message}`, and the exit code (0 done, 70 error). Who may ask and for what was decided by
 * the supervisor before it ran this; the verb arguments are re-checked here because they come from the sandbox.
 * `session rotate` returns at once (the rotation runs detached); `session answered` is the one verb of a successor that does
 * not hold the role yet: it records the answer, and the supervisor moves the role after this line says done.
 */
export async function runHeadRequest({ runDir, request, requestHostBin }, ports = {}) {
  try {
    // A per-request context only: the verified attempt envelope on disk and its hostBin/payloadRoot stay immutable.
    // The Rust handover supplies this host out of band, never from the sandbox's request frame.
    const envelope = { ...readEnvelope(runDir), requestHostBin };
    const args = request?.args;
    if (args === null || typeof args !== 'object' || Array.isArray(args)) throw badArgs('args must be an object');
    const projectRoot = typeof envelope.session.projectRoot === 'string' && path.isAbsolute(envelope.session.projectRoot) ? envelope.session.projectRoot : envelope.cwd;
    let data;
    switch (request?.verb) {
      case HEAD_START_VERB:
        exactKeys(args, ['persona', 'name', 'beside', 'forQuestion']);
        if (args.beside !== undefined && typeof args.beside !== 'string') throw badArgs('beside must be a string');
        if (args.forQuestion !== undefined && typeof args.forQuestion !== 'string') throw badArgs('forQuestion must be a string');
        if (await claimsItem({ persona: args.persona, name: args.name, beside: args.beside, projectRoot, ports })) {
          // The claim waits for the merge slot as long as a land does, which no request route lives that long: the start is a ticket.
          const argv = ['session', 'start', args.persona, '--name', args.name, ...(args.forQuestion ? ['--for-question', args.forQuestion] : []), '--json'];
          data = startTicket({ id: request.id, verb: HEAD_START_VERB, argv, envelope, projectRoot, ports });
          break;
        }
        data = await startHeadSession({ persona: args.persona, name: args.name, beside: args.beside ?? null, forQuestion: args.forQuestion ?? null, projectRoot }, {
          rotationHolds: (lineage) => rotationHolds({ projectRoot, ...lineage }), ...ports,
        });
        break;
      case HEAD_ROTATE_VERB: {
        exactKeys(args, ['persona', 'name', 'reason', 'stopFacts', 'measure']);
        ownLineage(args, envelope);
        data = requestRotation({ persona: args.persona, name: args.name, reason: args.reason, stopFacts: args.stopFacts, measure: args.measure, projectRoot }, ports.rotation ?? {});
        break;
      }
      case HEAD_ANSWERED_VERB:
        exactKeys(args, ['persona', 'name', 'sessionId', 'rotationId', 'message']);
        ownLineage(args, envelope);
        data = markSuccessorAnswered({ projectRoot, persona: args.persona, name: args.name, key: envelope.unitRunId, sessionId: args.sessionId, rotationId: args.rotationId, message: args.message });
        break;
      case HEAD_RESTORE_VERB:
        exactKeys(args, ['persona', 'name']);
        ownLineage(args, envelope);
        data = {};
        break;
      case HEAD_STOP_VERB:
        data = await stopVerb({ args, envelope, projectRoot, ports });
        break;
      default:
        throw Object.assign(new Error(`unknown verb ${JSON.stringify(request?.verb)}`), { code: 'unknown-verb' });
    }
    return { exit: 0, line: { result: 'done', data } };
  } catch (err) {
    return { exit: 70, line: { result: 'error', code: String(err?.code ?? 'internal'), message: String(err?.message ?? err).slice(0, 500) } };
  }
}

async function readStdin() {
  const chunks = [];
  let size = 0;
  for await (const chunk of process.stdin) {
    size += chunk.length;
    if (size > MAX_REQUEST_BYTES) throw new Error('the request is over the size limit');
    chunks.push(chunk);
  }
  return JSON.parse(Buffer.concat(chunks).toString('utf8'));
}

const flagValue = (name) => {
  const at = process.argv.indexOf(name);
  return at > 0 ? process.argv[at + 1] : undefined;
};

if (process.argv[1] && fs.realpathSync(process.argv[1]) === fs.realpathSync(fileURLToPath(import.meta.url))) {
  const runDir = flagValue('--run-dir');
  if (!runDir) {
    process.stderr.write('usage: head-request.mjs --run-dir <attemptDir>\n');
    process.exitCode = 2;
  } else {
    let request;
    try { request = await readStdin(); } catch (err) {
      emit({ result: 'error', code: 'bad-frame', message: String(err.message).slice(0, 500) });
      process.exitCode = 70;
    }
    if (request !== undefined) {
      const { exit, line } = await runHeadRequest({ runDir: path.resolve(runDir), request, requestHostBin: process.env.FGOS_HEAD_REQUEST_HOST_BIN });
      emit(line);
      process.exitCode = exit;
    }
  }
}

// ---- rotation: the request half ---------------------------------------------------------------------------------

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
  const rotatePath = path.join(release.payloadRoot, 'src', 'session-host', 'head-start.mjs');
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
