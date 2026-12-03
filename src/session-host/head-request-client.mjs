// head-request-client.mjs -- the client end of a head session's request socket, and nothing else.
//
// A leaf: the request socket's frame codec, the one `requestHead` call and its verbs. `head-request.mjs` (the
// supervisor's route entry and the per-verb branches) and `head-start.mjs` (whose rotation executor asks the old head's supervisor to restore
// its role) both import it, so neither imports the other.

import crypto from 'node:crypto';
import fs from 'node:fs';
import net from 'node:net';
import { HEAD_REQUEST_SOCKET_ENV } from './head-grants.mjs';

export const PROTOCOL = 1;
/** Largest reply frame (the GO channel's limit). */
export const MAX_FRAME_BYTES = 65_536;
/** Largest request frame: `session write` carries the whole new content of a granted file. */
export const MAX_REQUEST_BYTES = 4 * 1024 * 1024;
export const HEAD_START_VERB = 'session start';
export const HEAD_ROTATE_VERB = 'session rotate';
export const HEAD_ANSWERED_VERB = 'session answered';
export const HEAD_RESTORE_VERB = 'session restore role';
export const HEAD_WRITE_VERB = 'session write';
export const HEAD_QUESTIONS_ASK_VERB = 'questions ask';
export const HEAD_QUESTIONS_ACK_VERB = 'questions ack';
export const HEAD_QUESTIONS_CANCEL_VERB = 'questions cancel';
export const HEAD_QUESTIONS_ANSWER_VERB = 'questions answer';
/** The long verbs answer at once with a ticket (`{ticket, state: 'running'}`); `request result` reads it. */
export const HEAD_LAND_VERB = 'land';
export const HEAD_RUN_VERB = 'run';
export const HEAD_REQUEST_RESULT_VERB = 'request result';
export const HEAD_WORKTREE_CREATE_VERB = 'worktree create';
export const HEAD_STOP_VERB = 'session stop';
export const HEAD_SUPERVISOR_DONE_VERB = 'supervisor done';
/** Coordination evidence: the one policy verb that keeps the `fgos.coordination.*` kind rule in Node. */
export const HEAD_METRICS_RECORD_VERB = 'metrics record';
/**
 * The argv window: every verb that only forwards an `fgos` argv (reads of the event store, Identity or the lock root,
 * `session read|type`, `watcher tune`, `supervisor raise|handled|wake`, `friction record`, `config patch`, ...) is one `fgos`
 * frame carrying the caller's own words. The run supervisor decides it with the head permission table
 * (`packages/session-host/contracts/head-permissions.v1.json`) and runs the host `fgos` itself; `can-i` asks the same
 * table without running anything.
 */
export const HEAD_FGOS_VERB = 'fgos';
export const HEAD_CAN_I_VERB = 'can-i';
/** A reply may take as long as the supervisor lets the verb run (60 s) plus its own overhead. */
const DEFAULT_REPLY_TIMEOUT_MS = 70_000;
/** A write is also published (fetch, gates, commit, push), which waits on the target's merge slot and the network. */
const WRITE_REPLY_TIMEOUT_MS = 180_000;

export class HeadRequestError extends Error {
  constructor(code, message, extra = {}) {
    super(message);
    this.name = 'HeadRequestError';
    this.code = code;
    Object.assign(this, extra);
  }
}

// ---- the client ---------------------------------------------------------------------------------

function encodeFrame(frame) {
  const body = Buffer.from(JSON.stringify(frame), 'utf8');
  if (body.length > MAX_REQUEST_BYTES) throw new HeadRequestError('request-too-large', `a request frame is at most ${MAX_REQUEST_BYTES} bytes`);
  const head = Buffer.alloc(4);
  head.writeUInt32BE(body.length);
  return Buffer.concat([head, body]);
}

/** One frame off `buffer`, or null while it is partial. Throws on a length or body the contract refuses. */
function decodeFrame(buffer) {
  if (buffer.length < 4) return null;
  const length = buffer.readUInt32BE(0);
  if (length > MAX_FRAME_BYTES) throw new HeadRequestError('bad-reply', 'the reply frame is over the size limit');
  if (buffer.length < 4 + length) return null;
  let frame;
  try { frame = JSON.parse(buffer.subarray(4, 4 + length).toString('utf8')); } catch { frame = null; }
  if (frame === null || typeof frame !== 'object' || Array.isArray(frame)) throw new HeadRequestError('bad-reply', 'the reply frame is not one JSON object');
  return frame;
}

/**
 * A rotation successor's role-gated verb is refused `role-pending-rotation` while its predecessor still holds the
 * role; the client waits with doubling backoff for at most the rotation handover budget, then reports the code.
 */
const ROTATION_WAIT_MS = 60_000;
const ROTATION_BACKOFF_MS = 500;
const ROTATION_BACKOFF_MAX_MS = 4_000;

const USE_CASE_CODE = /^[a-z][a-z0-9-]*$/;

/**
 * The error of a refused reply. `verb-failed` only wraps the entry's own failure, whose code is `detail` (contract
 * `head-request.v1.json`): the error carries that code, so a confined caller sees the same codes as an unconfined one.
 * A `detail` that is not a code (the exit of a crashed entry) leaves `verb-failed` as the code.
 */
function refusalOf(verb, reply) {
  const wrapped = reply.code === 'verb-failed' && typeof reply.detail === 'string' && USE_CASE_CODE.test(reply.detail);
  const code = wrapped ? reply.detail : String(reply.code ?? 'refused');
  const why = typeof reply.message === 'string' && reply.message !== '' ? `: ${reply.message}` : '';
  return new HeadRequestError(code, `${verb} was refused: ${reply.code ?? 'no code'}${reply.detail ? ` (${reply.detail})` : ''}${why}`, { detail: reply.detail ?? null, supervisorCode: reply.code ?? null, replyMessage: reply.message ?? null });
}

/**
 * Asks for `verb` over the request socket and returns its `data`. A refusal throws `HeadRequestError` with the
 * supervisor's code (`verb-not-granted`, `role-not-held`, `busy`, ...; `role-pending-rotation` is retried first, see below), or for `verb-failed` the entry's own code
 * (`bad-persona`, `rotation-in-progress`, ...); a socket that is gone is `request-socket-unavailable`. The socket file must belong to this user.
 */
export async function requestHead(verb, args, options = {}) {
  const { rotationWaitMs = ROTATION_WAIT_MS, rotationBackoffMs = ROTATION_BACKOFF_MS } = options;
  const until = Date.now() + rotationWaitMs;
  for (let delay = rotationBackoffMs; ; delay = Math.min(delay * 2, ROTATION_BACKOFF_MAX_MS)) {
    try {
      return await requestHeadOnce(verb, args, options);
    } catch (err) {
      const left = until - Date.now();
      if (!(err instanceof HeadRequestError) || err.code !== 'role-pending-rotation' || left <= 0) throw err;
      await new Promise((resolve) => setTimeout(resolve, Math.min(delay, left)));
    }
  }
}

function requestHeadOnce(verb, args, { socketPath = process.env[HEAD_REQUEST_SOCKET_ENV], timeoutMs = DEFAULT_REPLY_TIMEOUT_MS } = {}) {
  if (typeof socketPath !== 'string' || socketPath === '') {
    return Promise.reject(new HeadRequestError('no-request-socket', `${HEAD_REQUEST_SOCKET_ENV} is not set: this session has no request socket, so it holds no verbs`));
  }
  let stat;
  try { stat = fs.statSync(socketPath); } catch (err) {
    return Promise.reject(new HeadRequestError('request-socket-unavailable', `the request socket ${socketPath} is gone (${err.code ?? err.message}); its supervisor has ended, restart this session`));
  }
  if (typeof process.getuid === 'function' && stat.uid !== process.getuid()) {
    return Promise.reject(new HeadRequestError('request-socket-foreign', `the request socket ${socketPath} is not owned by this user`));
  }
  const id = crypto.randomBytes(8).toString('hex');
  let request;
  try { request = encodeFrame({ type: 'REQUEST', id, verb, args }); } catch (err) { return Promise.reject(err); }
  return new Promise((resolve, reject) => {
    const socket = net.createConnection(socketPath);
    let received = Buffer.alloc(0);
    let settled = false;
    const finish = (fn, value) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      socket.destroy();
      fn(value);
    };
    const timer = setTimeout(() => finish(reject, new HeadRequestError('reply-timeout', `no reply within ${timeoutMs} ms`)), timeoutMs);
    socket.on('connect', () => socket.write(request));
    socket.on('data', (chunk) => {
      received = Buffer.concat([received, chunk]);
      let reply;
      try { reply = decodeFrame(received); } catch (err) { finish(reject, err); return; }
      if (reply === null) return;
      if (reply.type !== 'REPLY' || (reply.id !== id && reply.id !== null)) {
        finish(reject, new HeadRequestError('bad-reply', `unexpected reply ${JSON.stringify({ type: reply.type, id: reply.id })}`));
      } else if (reply.result === 'done') {
        finish(resolve, reply.data ?? {});
      } else {
        finish(reject, refusalOf(verb, reply));
      }
    });
    socket.on('error', (err) => finish(reject, new HeadRequestError('request-socket-unavailable', `the request socket ${socketPath} did not answer (${err.code ?? err.message})`)));
    socket.on('close', () => finish(reject, new HeadRequestError('bad-reply', 'the supervisor closed the connection without a reply')));
  });
}

/** One `fgos` argv (the verb words and flags, no program name) through the window: the host's JSON data, or `argv-not-allowed`, or `asked` with the question id as `detail`. */
export const requestHeadFgos = (argv, options) => requestHead(HEAD_FGOS_VERB, { argv }, options);
/** What the head permission table decides for `argv`: `{ decision: 'allow' | 'ask' | 'deny', reason }`. Runs and files nothing. */
export const requestHeadCanI = (argv, options) => requestHead(HEAD_CAN_I_VERB, { argv }, options);

/** `session start` over the socket. */
export const requestHeadStart = (args, options) => requestHead(HEAD_START_VERB, args, options);
/** `session rotate` over the socket: the old head asks for its own rotation; `args` is `{ persona, name, reason, stopFacts? }`. */
export const requestHeadRotate = (args, options) => requestHead(HEAD_ROTATE_VERB, args, options);
/** `session answered` over the socket: the successor reports its first turn; `args` is `{ persona, name, sessionId, rotationId, message }`. */
export const requestHeadAnswered = (args, options) => requestHead(HEAD_ANSWERED_VERB, args, options);

/** `session restore role` over the socket: asks that head's supervisor to register its role again (the effect is the supervisor's). */
export const requestHeadRestoreRole = (args, options) => requestHead(HEAD_RESTORE_VERB, args, options);

/**
 * `session write` over the socket: the head's supervisor replaces the granted file `path` (project-relative, exactly a
 * `writes` entry of its grant) with `content` atomically, then publishes it through the paths land; the sandbox keeps
 * that file read-only. Returns `{path, bytes, commit}` once the commit is pushed. A file that was written but not
 * published is a HeadRequestError `write-not-published` (message `written, not published: <refusal> <detail>`,
 * `refusal`, `detail` and `data` on the error): the file stays written and uncommitted. `base` is the git blob id of the
 * copy the writer edited (`git hash-object --no-filters <copy>`); a file that differs from it after the supervisor's
 * catch-up is refused `write-base-stale` and nothing is written. Without `base` only a move during that catch-up is caught.
 */
export async function requestHeadWrite({ path, content, base }, options = {}) {
  const args = base === undefined ? { path, content } : { path, content, base };
  const data = await requestHead(HEAD_WRITE_VERB, args, { timeoutMs: WRITE_REPLY_TIMEOUT_MS, ...options });
  if (data?.publish) {
    const { refusal, detail } = data.publish;
    throw new HeadRequestError('write-not-published', `written, not published: ${refusal} ${detail}`, { refusal, detail, data });
  }
  return data;
}
