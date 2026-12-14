// The owning proof of the head request transport on the Node side: the client speaks the frames of
// head-request.v1.json to a socket this test serves, `startHead` is the one branch (confined asks through the socket,
// a confined worker with no socket is refused by name, anyone else calls the use case directly), and the payload entry
// turns one request into the one result line. What `session start` does stays in head-start.test.mjs; the supervisor's
// side of the wire is proven in packages/run-supervisor/rust/tests/head_request.rs.
import '../helpers/process-tmp-root.mjs';
import { ensureGitAddon } from '../helpers/git-addon.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import net from 'node:net';
import os from 'node:os';
import path from 'node:path';
import { HeadRequestError, MAX_FRAME_BYTES, MAX_REQUEST_BYTES, requestHead, requestHeadCanI, requestHeadFgos, requestHeadStart, requestHeadWrite } from '../../src/session-host/head-request-client.mjs';
import { rotateHead, runHeadRequest, startHead } from '../../src/session-host/head-request.mjs';
import { discussionBranchOf, discussionWorktreeOf } from '../../src/session-host/head-plan.mjs';
import { lineageDirOf, writeHeadPlacement } from '../../src/session-host/head-start.mjs';
import { fgosDirFromRoot } from '../../src/convention/fgos-file-registry.mjs';
import { HEAD_REQUEST_SOCKET_ENV } from '../../src/session-host/head-grants.mjs';

ensureGitAddon();

const scratch = (t) => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-head-req-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  return dir;
};

/** Serves one connection: reads one frame, answers with `reply(request)` as one frame. Returns the frames it saw. */
function serveOnce(t, socketPath, reply) {
  const seen = [];
  let handlerError;
  const server = net.createServer((conn) => {
    let received = Buffer.alloc(0);
    conn.on('data', async (chunk) => {
      received = Buffer.concat([received, chunk]);
      if (received.length < 4 || received.length < 4 + received.readUInt32BE(0)) return;
      try {
        const request = JSON.parse(received.subarray(4, 4 + received.readUInt32BE(0)).toString('utf8'));
        seen.push(request);
        const answer = await reply(request);
        const body = Buffer.from(JSON.stringify(answer));
        const head = Buffer.alloc(4);
        head.writeUInt32BE(body.length);
        conn.end(Buffer.concat([head, body]));
      } catch (err) {
        handlerError = err;
        conn.destroy();
      }
    });
  });
  server.listen(socketPath);
  t.after(() => {
    server.close();
    assert.ifError(handlerError);
  });
  return seen;
}

const listening = (server) => new Promise((resolve) => setImmediate(resolve, server));

test('the client sends one REQUEST frame, returns the data of a done reply and names a refusal by its code', async (t) => {
  const socketPath = path.join(scratch(t), 'req.sock');
  const seen = serveOnce(t, socketPath, (request) => (request.args.persona === 'planner'
    ? { type: 'REPLY', id: request.id, result: 'done', data: { key: 'head-planner-x-1' } }
    : { type: 'REPLY', id: request.id, result: 'refused', code: 'verb-failed', detail: 'bad-persona' }));
  await listening();
  assert.deepEqual(await requestHeadStart({ persona: 'planner', name: 'x' }, { socketPath }), { key: 'head-planner-x-1' });
  assert.equal(seen[0].type, 'REQUEST');
  assert.equal(seen[0].verb, 'session start');
  assert.match(seen[0].id, /^[a-f0-9]{16}$/);
  assert.deepEqual(seen[0].args, { persona: 'planner', name: 'x' });
});

test('the client sends session write with the whole content in one frame larger than a reply may be, and refuses one over the request limit', async (t) => {
  const socketPath = path.join(scratch(t), 'req.sock');
  const seen = serveOnce(t, socketPath, (request) => ({ type: 'REPLY', id: request.id, result: 'done', data: { path: request.args.path, bytes: request.args.content.length, commit: 'c0ffee' } }));
  await listening();
  const content = 'row\n'.repeat(MAX_FRAME_BYTES / 2);
  assert.deepEqual(await requestHeadWrite({ path: 'docs/backlog.md', content }, { socketPath }), { path: 'docs/backlog.md', bytes: content.length, commit: 'c0ffee' });
  assert.equal(seen[0].verb, 'session write');
  assert.deepEqual(seen[0].args, { path: 'docs/backlog.md', content });
  await assert.rejects(requestHeadWrite({ path: 'docs/backlog.md', content: 'x'.repeat(MAX_REQUEST_BYTES) }, { socketPath }), (err) => err.code === 'request-too-large');
});

test('a write that was made but not published is a HeadRequestError naming the land refusal, with the reply kept', async (t) => {
  const socketPath = path.join(scratch(t), 'req.sock');
  const publish = { refusal: 'land-remote-diverged', detail: 'the remote moved' };
  serveOnce(t, socketPath, (request) => ({ type: 'REPLY', id: request.id, result: 'done', data: { path: request.args.path, bytes: 1, publish } }));
  await listening();
  await assert.rejects(
    requestHeadWrite({ path: 'docs/backlog.md', content: 'x' }, { socketPath }),
    (err) => err instanceof HeadRequestError && err.code === 'write-not-published'
      && err.message === 'written, not published: land-remote-diverged the remote moved'
      && err.refusal === 'land-remote-diverged' && err.data.bytes === 1,
  );
});

test('a stale write base reaches the caller with the current and the given blob ids in the message', async (t) => {
  const socketPath = path.join(scratch(t), 'req.sock');
  const detail = 'docs/backlog.md is now aaaa, the write was based on bbbb; read it again and redo the edit';
  serveOnce(t, socketPath, (request) => ({ type: 'REPLY', id: request.id, result: 'refused', code: 'write-base-stale', detail }));
  await listening();
  await assert.rejects(
    requestHeadWrite({ path: 'docs/backlog.md', content: 'x', base: 'bbbb' }, { socketPath }),
    (err) => err.code === 'write-base-stale' && err.detail === detail && err.message.includes('is now aaaa') && err.message.includes('based on bbbb'),
  );
});

test('a refused reply is a HeadRequestError carrying the supervisor\'s code, or the use case\'s own code when verb-failed wraps it', async (t) => {
  const socketPath = path.join(scratch(t), 'req.sock');
  serveOnce(t, socketPath, (request) => ({ type: 'REPLY', id: request.id, result: 'refused', code: 'verb-failed', detail: 'bad-persona' }));
  await listening();
  await assert.rejects(requestHeadStart({ persona: 'Bad', name: 'x' }, { socketPath }), (err) => err instanceof HeadRequestError && err.code === 'bad-persona' && err.supervisorCode === 'verb-failed' && err.detail === 'bad-persona');
  const crashed = path.join(scratch(t), 'c.sock');
  serveOnce(t, crashed, (request) => ({ type: 'REPLY', id: request.id, result: 'refused', code: 'verb-failed', detail: 'exit 1' }));
  await listening();
  await assert.rejects(requestHeadStart({ persona: 'x', name: 'x' }, { socketPath: crashed }), (err) => err.code === 'verb-failed');
});

test('a socket that is gone is request-socket-unavailable, and an unset variable is no-request-socket', async (t) => {
  const dir = scratch(t);
  await assert.rejects(requestHeadStart({ persona: 'planner', name: 'x' }, { socketPath: path.join(dir, 'gone.sock') }), (err) => err.code === 'request-socket-unavailable');
  await assert.rejects(requestHeadStart({ persona: 'planner', name: 'x' }, { socketPath: undefined }), (err) => err.code === 'no-request-socket');
});

test('confined asks through its socket, a confined worker without one is refused, an unconfined caller starts the head itself', async () => {
  const asked = [];
  const request = async (args, { socketPath }) => { asked.push({ args, socketPath }); return { key: 'k' }; };
  const confined = { FGOS_CONFINED: '1', [HEAD_REQUEST_SOCKET_ENV]: '/run/s.sock' };
  assert.deepEqual(await startHead({ persona: 'planner', name: 'x', beside: 'cmd_1', projectRoot: '/p' }, { env: confined, request }), { key: 'k' });
  assert.deepEqual(asked, [{ args: { persona: 'planner', name: 'x', beside: 'cmd_1' }, socketPath: '/run/s.sock' }]);

  // A confined worker has no socket variable: the real client refuses it by name, nothing is started.
  await assert.rejects(startHead({ persona: 'planner', name: 'x' }, { env: { FGOS_CONFINED: '1' } }), (err) => err.code === 'no-request-socket');

  // Unconfined: straight into startHeadSession, which validates before it touches anything.
  await assert.rejects(startHead({ persona: 'Bad Persona', name: 'x', projectRoot: '/p' }, { env: {}, request }), (err) => err.code === 'bad-persona');
  assert.equal(asked.length, 1, 'an unconfined caller never goes through the socket');
});

test('the payload entry runs session start in the project of its envelope and reports one line', async (t) => {
  const runDir = scratch(t);
  fs.writeFileSync(path.join(runDir, 'envelope.json'), JSON.stringify({ v: 3, cwd: '/the/project', session: { role: 'head:secretary-miu', requestSocketPath: '/run/s.sock' } }));
  const calls = [];
  const ports = {
    host: { front: (placement) => { calls.push(placement); return { result: 'fronted' }; } },
    identity: () => ({ live: true }),
    rotationHolds: () => false,
  };
  // A live head is fronted instead of started: the whole use case runs, with its ports for Identity and the host faked.
  const lineage = path.join('/the/project', '.fgos', 'runtime', 'session-rotation', 'planner-x');
  assert.ok(lineage);
  const refused = await runHeadRequest({ runDir, request: { verb: 'session start', args: { persona: 'planner', name: 'x' } } }, ports);
  assert.equal(refused.exit, 70);
  assert.equal(refused.line.result, 'error');
  assert.equal(refused.line.code, 'placement-unknown', 'the use case ran in the envelope\'s project and found no recorded placement');

  const unknownVerb = await runHeadRequest({ runDir, request: { verb: 'session explode', args: {} } }, ports);
  assert.equal(unknownVerb.line.code, 'unknown-verb');
  const strayArg = await runHeadRequest({ runDir, request: { verb: 'session start', args: { persona: 'planner', name: 'x', projectRoot: '/etc' } } }, ports);
  assert.equal(strayArg.line.code, 'bad-args', 'the sandbox cannot choose the project');
  fs.writeFileSync(path.join(runDir, 'envelope.json'), JSON.stringify({ v: 3, cwd: '/p', session: null }));
  assert.equal((await runHeadRequest({ runDir, request: { verb: 'session start', args: {} } }, ports)).line.code, 'envelope-invalid');
});

test('a confined start or rotation never resolves the project root, an unconfined one resolves it through the resolver', async () => {
  let calls = 0;
  const projectRoot = () => { calls += 1; return '/p'; };
  const request = async () => ({ started: true, key: 'k' });
  const confined = { FGOS_CONFINED: '1', [HEAD_REQUEST_SOCKET_ENV]: '/s' };
  await startHead({ persona: 'planner', name: 'x', projectRoot }, { env: confined, request });
  await rotateHead({ persona: 'planner', name: 'x', reason: 'soft', projectRoot }, { env: confined, request });
  assert.equal(calls, 0);
  await assert.rejects(startHead({ persona: 'Bad Persona', name: 'x', projectRoot }, { env: {}, request }), (err) => err.code === 'bad-persona');
  await assert.rejects(rotateHead({ persona: 'planner', name: 'x', reason: 'never', projectRoot }, { env: {}, request }), (err) => err.code === 'bad-reason');
});

test('rotateHead is one branch: confined asks for session rotate through the socket, anyone else calls the one rotation entry', async () => {
  const asked = [];
  const request = async (args, options) => { asked.push({ args, socketPath: options.socketPath }); return { started: true, pid: 7 }; };
  const confined = { FGOS_CONFINED: '1', [HEAD_REQUEST_SOCKET_ENV]: '/run/s.sock' };
  assert.deepEqual(await rotateHead({ persona: 'planner', name: 'x', reason: 'soft', stopFacts: { delta: 'd' } }, { env: confined, request }), { started: true, pid: 7 });
  assert.deepEqual(asked, [{ args: { persona: 'planner', name: 'x', reason: 'soft', stopFacts: { delta: 'd' } }, socketPath: '/run/s.sock' }]);
  await assert.rejects(rotateHead({ persona: 'planner', name: 'x', reason: 'never', projectRoot: '/p' }, { env: {}, request }), (err) => err.code === 'bad-reason');
  assert.equal(asked.length, 1, 'an unconfined caller never goes through the socket');
});

test('the argv window frames carry the callers own words: fgos asks the table to decide them and can-i asks without running', async (t) => {
  const dir = scratch(t);
  const socketPath = path.join(dir, 'req.sock');
  const seen = serveOnce(t, socketPath, (request) => ({ type: 'REPLY', id: request.id, result: 'done', data: { decision: 'allow', reason: 'x' } }));
  await listening();
  await requestHeadFgos(['session', 'read', 's1'], { socketPath });
  const decision = await requestHeadCanI(['session', 'read', 's1'], { socketPath });
  assert.deepEqual(seen.map((f) => [f.verb, f.args]), [['fgos', { argv: ['session', 'read', 's1'] }], ['can-i', { argv: ['session', 'read', 's1'] }]]);
  assert.equal(decision.decision, 'allow');
});

test('the client names any verb it is given in the REQUEST frame', async (t) => {
  const socketPath = path.join(scratch(t), 'req.sock');
  const seen = serveOnce(t, socketPath, (request) => ({ type: 'REPLY', id: request.id, result: 'done', data: {} }));
  await listening();
  await requestHead('session answered', { persona: 'planner', name: 'x' }, { socketPath });
  assert.equal(seen[0].verb, 'session answered');
});

test('the payload entry runs session rotate and session answered for the envelope\'s own lineage only', async (t) => {
  const project = scratch(t);
  const runDir = scratch(t);
  const role = 'head:planner-x';
  fs.writeFileSync(path.join(runDir, 'envelope.json'), JSON.stringify({ v: 3, cwd: project, unitRunId: 'head-planner-x-2', session: { role, requestSocketPath: '/run/s.sock' } }));
  const spawned = [];
  const ports = { rotation: { holds: () => false, activeRelease: () => ({ payloadRoot: '/releases/active', hostBin: '/releases/active/bin/fgos' }), spawn: (spec) => { spawned.push(spec); return { pid: 99 }; } } };

  const rotate = await runHeadRequest({ runDir, request: { verb: 'session rotate', args: { persona: 'planner', name: 'x', reason: 'soft' } } }, ports);
  assert.deepEqual(rotate, { exit: 0, line: { result: 'done', data: { started: true, pid: 99 } } });
  assert.equal(spawned[0].cwd, project, 'the rotation runs in the envelope\'s project');
  const other = await runHeadRequest({ runDir, request: { verb: 'session rotate', args: { persona: 'planner', name: 'y', reason: 'soft' } } }, ports);
  assert.equal(other.line.code, 'role-mismatch', 'a head cannot rotate another lineage');
  assert.equal(spawned.length, 1);

  const noRotation = await runHeadRequest({ runDir, request: { verb: 'session answered', args: { persona: 'planner', name: 'x', sessionId: 's1', rotationId: '0123456789abcdef', message: 'ready' } } }, ports);
  assert.equal(noRotation.line.code, 'no-rotation-pending');
  const dir = path.join(project, '.fgos', 'runtime', 'session-rotation', 'planner-x');
  fs.mkdirSync(dir, { recursive: true });
  fs.writeFileSync(path.join(dir, 'rotation.json'), JSON.stringify({ id: '0123456789abcdef', successorKey: 'head-planner-x-2', gen: 2 }));
  const answered = await runHeadRequest({ runDir, request: { verb: 'session answered', args: { persona: 'planner', name: 'x', sessionId: 's1', rotationId: '0123456789abcdef', message: 'ready' } } }, ports);
  assert.deepEqual(answered, { exit: 0, line: { result: 'done', data: { accepted: true, gen: 2 } } });
  assert.equal(JSON.parse(fs.readFileSync(path.join(dir, 'answered.json'), 'utf8')).key, 'head-planner-x-2', 'the key is the attempt\'s own, never the sandbox\'s');
  const restore = await runHeadRequest({ runDir, request: { verb: 'session restore role', args: { persona: 'planner', name: 'x' } } }, ports);
  assert.deepEqual(restore, { exit: 0, line: { result: 'done', data: {} } });
  const otherRestore = await runHeadRequest({ runDir, request: { verb: 'session restore role', args: { persona: 'planner', name: 'y' } } }, ports);
  assert.equal(otherRestore.line.code, 'role-mismatch');
  const stray = await runHeadRequest({ runDir, request: { verb: 'session answered', args: { persona: 'planner', name: 'x', sessionId: 's1', rotationId: '0123456789abcdef', message: 'm', key: 'head-planner-x-9' } } }, ports);
  assert.equal(stray.line.code, 'bad-args');
});

test('a busy reply of the supervisor reaches the caller as the code busy, so the questions client can retry it', async (t) => {
  const socketPath = path.join(scratch(t), 'req.sock');
  serveOnce(t, socketPath, (request) => ({ type: 'REPLY', id: request.id, result: 'refused', code: 'busy' }));
  await listening();
  await assert.rejects(requestHead('questions ask', { input: {}, ref: 'plan:p' }, { socketPath }), (err) => err.code === 'busy');
});

test('a role-pending-rotation reply is retried with backoff until the role moves, then reports the code by name when the wait budget ends', async (t) => {
  const socketPath = path.join(scratch(t), 'req.sock');
  let calls = 0;
  const seen = serveOnce(t, socketPath, (request) => (++calls < 3
    ? { type: 'REPLY', id: request.id, result: 'refused', code: 'role-pending-rotation', detail: 'planner-x generation 1 still holds the role' }
    : { type: 'REPLY', id: request.id, result: 'done', data: { ok: true } }));
  await listening();
  assert.deepEqual(await requestHead('questions list', {}, { socketPath, rotationBackoffMs: 5 }), { ok: true });
  assert.equal(seen.length, 3);

  const stuck = path.join(scratch(t), 'stuck.sock');
  serveOnce(t, stuck, (request) => ({ type: 'REPLY', id: request.id, result: 'refused', code: 'role-pending-rotation', detail: 'planner-x generation 1 still holds the role' }));
  await listening();
  await assert.rejects(requestHead('questions list', {}, { socketPath: stuck, rotationBackoffMs: 5, rotationWaitMs: 60 }), (err) => err.code === 'role-pending-rotation' && err.detail.includes('generation 1'));
});

test('a refusal from the route child carries its bounded message to the caller, so a confined session start shows why', async (t) => {
  const socketPath = path.join(scratch(t), 'req.sock');
  serveOnce(t, socketPath, (request) => ({ type: 'REPLY', id: request.id, result: 'refused', code: 'verb-failed', detail: 'persona-not-found', message: 'no persona nope; known: planner, shaper' }));
  await listening();
  await assert.rejects(requestHeadStart({ persona: 'nope', name: 'x' }, { socketPath }), (err) => err.code === 'persona-not-found' && err.message.includes('known: planner, shaper') && err.message.includes('no persona nope'));
});

// ---- the session verbs the payload answers: the start ticket, stop, forQuestion ------------------

test('a head working in a linked worktree has its answer and its start ticket recorded under the project it was started in', async (t) => {
  const project = scratch(t);
  const worktree = scratch(t);
  const runDir = scratch(t);
  fs.mkdirSync(path.join(worktree, '.fgos'), { recursive: true });
  const role = 'head:shaper-x';
  fs.writeFileSync(path.join(runDir, 'envelope.json'), JSON.stringify({ v: 3, cwd: worktree, hostBin: '/the/fgos', unitRunId: 'head-shaper-x-2', session: { role, persona: 'shaper', name: 'x', writes: ['plans/p'], requestSocketPath: '/run/s.sock', projectRoot: project } }));
  const dir = path.join(project, '.fgos', 'runtime', 'session-rotation', 'shaper-x');
  fs.mkdirSync(dir, { recursive: true });
  fs.writeFileSync(path.join(dir, 'rotation.json'), JSON.stringify({ id: '0123456789abcdef', successorKey: 'head-shaper-x-2', gen: 2 }));
  const spawned = [];
  const ports = { planOf: async () => ({ dir: 'p', footprint: ['src/a/**'] }), discussionOf: async () => null, spawnRunner: (call) => { spawned.push(call); return { pid: 4242 }; }, observe: () => null };

  const answered = await runHeadRequest({ runDir, request: { verb: 'session answered', args: { persona: 'shaper', name: 'x', sessionId: 's1', rotationId: '0123456789abcdef', message: 'ready' } } }, ports);
  assert.deepEqual(answered, { exit: 0, line: { result: 'done', data: { accepted: true, gen: 2 } } });
  assert.ok(fs.existsSync(path.join(dir, 'answered.json')), 'the answer is in the project');
  assert.equal(fs.existsSync(path.join(worktree, '.fgos', 'runtime', 'session-rotation')), false, 'nothing is written under the worktree');

  const started = await runHeadRequest({ runDir, request: { id: 't1', verb: 'session start', args: { persona: 'planner', name: 'ds-aaaaaaaaaa' } } }, { ...ports, taskOfHead: async () => ({ kind: 'discussion', dir: 'ds-aaaaaaaaaa' }) });
  assert.equal(started.line.result, 'done');
  const ticket = path.join(fgosDirFromRoot(project), 'runtime', 'head-tickets', 'shaper-x', 't1.json');
  assert.ok(fs.existsSync(ticket), 'the start ticket is under the project');
  assert.equal(JSON.parse(fs.readFileSync(ticket, 'utf8')).cwd, project);
  assert.equal(spawned[0].cwd, project);
  assert.equal(fs.existsSync(path.join(worktree, '.fgos', 'runtime', 'head-tickets')), false, 'no ticket under the worktree');
});

const PLAN = { dir: 'p', footprint: ['src/a/**', 'docs/x.md'] };

/** An attempt directory of a head `persona`-`name` in `project`, and the ports a ticket verb needs (no real runner or git). */
function headCase(t, { persona = 'lead', name = 'proj-p', writes = ['plans/p'] } = {}) {
  const runDir = scratch(t);
  const project = scratch(t);
  fs.writeFileSync(path.join(runDir, 'envelope.json'), JSON.stringify({ v: 3, cwd: project, hostBin: '/the/fgos', unitRunId: 'head-x-1', session: { role: `head:${persona}-${name}`, persona, name, writes, requestSocketPath: '/run/s.sock' } }));
  const spawned = [];
  const ports = { planOf: async () => PLAN, spawnRunner: (call) => { spawned.push(call); return { pid: 4242 }; }, observe: () => null };
  const ask = (verb, args, id = 't1', extra = {}) => runHeadRequest({ runDir, request: { id, verb, args } }, { ...ports, ...extra });
  const ticketFile = (id) => path.join(fgosDirFromRoot(project), 'runtime', 'head-tickets', `${persona}-${name}`, `${id}.json`);
  return { runDir, project, spawned, ask, ticketFile, ports };
}

test('a client call of a new verb reaches the route as one REQUEST frame and returns its data', async (t) => {
  const socketPath = path.join(scratch(t), 'req.sock');
  const seen = serveOnce(t, socketPath, (request) => ({ type: 'REPLY', id: request.id, result: 'done', data: { ticket: request.id, state: 'running' } }));
  await listening();
  const answer = await requestHead('land', { paths: ['plans/p/a.md'], message: 'docs: a' }, { socketPath });
  assert.equal(answer.state, 'running');
  assert.equal(seen[0].verb, 'land');
});

test('a planner start that claims a discussion or row answers a ticket the host runner starts it from, and a planner with no claim starts inline', async (t) => {
  const { ask, spawned, ticketFile } = headCase(t, { persona: 'planner', name: 'proj-ds-aaaaaaaaaa', writes: [] });
  const claims = { taskOfHead: async () => ({ kind: 'discussion', dir: 'ds-aaaaaaaaaa', path: 'plans/discussions/ds-aaaaaaaaaa/DISCUSSION.md' }) };
  const started = await ask('session start', { persona: 'planner', name: 'ds-aaaaaaaaaa', forQuestion: 'q-1' }, 't1', claims);
  assert.deepEqual(started, { exit: 0, line: { result: 'done', data: { ticket: 't1', state: 'running' } } });
  assert.equal(spawned.length, 1, 'one detached runner holds the claim wait');
  const written = JSON.parse(fs.readFileSync(ticketFile('t1'), 'utf8'));
  assert.deepEqual([written.verb, written.argv], ['session start', ['session', 'start', 'planner', '--name', 'ds-aaaaaaaaaa', '--for-question', 'q-1', '--json']]);
  assert.deepEqual([written.state, written.hostBin, spawned[0].hostBin], ['running', '/the/fgos', '/the/fgos'], 'the host runner of the ticket is the request host');

  // A draft plan claims nothing, so the inline start answers (here its own refusal, no ticket and no runner).
  const draft = await ask('session start', { persona: 'planner', name: 'ds-aaaaaaaaaa' }, 't2', { taskOfHead: async () => ({ kind: 'plan', dir: 'p', path: 'plans/p/plan.md' }), claimPlanner: () => assert.fail('no claim for a draft plan') });
  assert.equal(spawned.length, 1);
  assert.equal(draft.line.data?.ticket, undefined);
  assert.equal(fs.existsSync(ticketFile('t2')), false);
});

test('discussionBranchOf and discussionWorktreeOf build the discussion checkout names', () => {
  assert.equal(discussionBranchOf('topic-1'), 'discussion/topic-1');
  assert.equal(discussionWorktreeOf('/home/u/project', 'topic-1'), '/home/u/project-worktrees/topic-1');
  assert.equal(discussionWorktreeOf('/home/u/project/', 'topic-1'), '/home/u/project-worktrees/topic-1');
});

/** A head of `persona` (a planner unless named: neither coordinator may stop any head), a stoppable `lead-proj-p` lineage with a placement, and the stop ports that end it. */
function stopCase(t, persona = 'planner') {
  const c = headCase(t, { persona, name: 'proj', writes: [] });
  writeHeadPlacement(lineageDirOf(c.project, 'lead', 'proj-p'), { role: 'head:lead-proj-p', gen: 1, placement: { host: 'terminal', key: 'k1' }, runDir: '/r', persona: 'lead', startedAt: '2026-11-19T00:00:00Z' });
  const stop = { identity: () => ({ live: true }), host: { retireAsync: async () => ({ result: 'retired' }) }, end: () => true, closed: () => true, sleep: async () => {} };
  return { ...c, ports: { stop, plan: { handle: 'proj' }, askerAnswered: () => false } };
}

test('session stop of a lead of this project stops it', async (t) => {
  const { ask, ports } = stopCase(t);
  assert.deepEqual((await ask('session stop', { persona: 'lead', name: 'proj-p', reason: 'plan done' }, 's1', ports)).line.data, { stopped: true });
});

test('session stop of a persona-name that is no plan head of this project is refused role-mismatch', async (t) => {
  const { ask, ports } = stopCase(t);
  assert.equal((await ask('session stop', { persona: 'secretary', name: 'miu' }, 's2', ports)).line.code, 'role-mismatch');
  assert.equal((await ask('session stop', { persona: 'lead', name: 'other-p' }, 's3', ports)).line.code, 'role-mismatch');
});

test('session stop of the asker of an answered question is allowed', async (t) => {
  const { ask, ports } = stopCase(t);
  const answered = await ask('session stop', { persona: 'secretary', name: 'miu' }, 's4', { ...ports, askerAnswered: (role) => role === 'head:secretary-miu' });
  assert.equal(answered.line.data.stopped, false);
});

test('session stop by the asker of an answered question works in a project with no handle', async (t) => {
  const { ask, ports } = stopCase(t);
  const answered = await ask('session stop', { persona: 'secretary', name: 'miu' }, 's4b', { ...ports, plan: {}, askerAnswered: (role) => role === 'head:secretary-miu' });
  assert.equal(answered.line.data.stopped, false);
});

test('session stop of the caller own role is allowed', async (t) => {
  const { ask, ports } = stopCase(t);
  assert.equal((await ask('session stop', { persona: 'planner', name: 'proj' }, 's5', ports)).line.data.stopped, false);
});

test('session stop with a persona that is not a name is bad-persona', async (t) => {
  const { ask, ports } = stopCase(t);
  assert.equal((await ask('session stop', { persona: '../x', name: 'p' }, 's6', ports)).line.code, 'bad-persona');
});

test('the asker of an answered question is found in the asker roles of the host rows, and a host failure surfaces with its code', async (t) => {
  const { ask, ports } = stopCase(t);
  const { askerAnswered: _unused, ...withoutPort } = ports;
  const rows = { status: 0, stdout: JSON.stringify({ data: { questions: [{ id: 'q1', asker: { handle: 'claude-1@m', roles: ['head:secretary-miu'] } }] } }) };
  const calls = [];
  const hostCall = (call) => { calls.push(call.argv); return rows; };
  const found = await ask('session stop', { persona: 'secretary', name: 'miu' }, 's7', { ...withoutPort, hostCall });
  assert.equal(found.exit, 0);
  assert.deepEqual(calls[0], ['questions', '--answered', '--json']);
  const nobody = await ask('session stop', { persona: 'secretary', name: 'zed' }, 's8', { ...withoutPort, hostCall });
  assert.equal(nobody.line.code, 'role-mismatch');
  const failing = await ask('session stop', { persona: 'secretary', name: 'miu' }, 's9', { ...withoutPort, hostCall: () => ({ status: 1, stdout: '{"code":"store-unreadable","message":"x"}\n' }) });
  assert.equal(failing.line.code, 'store-unreadable');
});

test('session start passes forQuestion down to the opening, and the opening carries one line naming the question', async (t) => {
  const project = scratch(t);
  const seen = [];
  const ports = {
    taskOfHead: async () => ({ kind: 'discussion', dir: 'ds-aaaaaaaaaa-q', path: 'plans/discussions/ds-aaaaaaaaaa-q/DISCUSSION.md' }),
    pin: async () => ({ name: 'planner', text: '' }), handoff: async () => null, runnerConfig: async () => ({}), bind: async () => ({ cli: 'x' }),
    // The scratch project is not a git repository, so the real planner claim has no origin to land on.
    claimPlanner: async () => ({ claim: 'claimed' }),
    opening: async ({ request }) => { seen.push(request.payloads.find((p) => p.kind === 'for-question')?.questionId); return 'opening'; },
    launch: async () => ({ placement: { host: 'terminal', key: 'k' }, runDir: '/r' }), identity: () => ({ live: false }), host: {},
  };
  await startHead({ persona: 'planner', name: 'q', forQuestion: 'q-42', projectRoot: project }, { env: {}, ports });
  assert.deepEqual(seen, ['q-42']);
  await assert.rejects(startHead({ persona: 'planner', name: 'q', forQuestion: 'bad id!', projectRoot: project }, { env: {}, ports }), (err) => err.code === 'bad-question');
});

test('the coordinators stop any head but never a persona that holds no head grant', async (t) => {
  for (const persona of ['supervisor', 'secretary']) {
    const { ask, ports } = stopCase(t, persona);
    assert.deepEqual((await ask('session stop', { persona: 'lead', name: 'other-p' }, 'c1', ports)).line.data, { stopped: false, reason: 'not-live' }, `${persona} may end a lead of any plan`);
    assert.equal((await ask('session stop', { persona: 'forgent-1d', name: 'x' }, 'c2', ports)).line.code, 'stop-target-not-head', persona);
  }
  const { ask, ports } = stopCase(t, 'planner');
  assert.equal((await ask('session stop', { persona: 'lead', name: 'other-p' }, 'c3', ports)).line.code, 'role-mismatch', 'another head keeps the plan-head rule');
});

test('a session stop frame carries wakeAt, plan and phase to the stop door instead of refusing them as unknown keys', async (t) => {
  const { ask, ports } = stopCase(t);
  const reply = await ask('session stop', { persona: 'lead', name: 'proj-p', wakeAt: '2026-12-02T00:00:00Z', plan: 'plans/p', phase: '01' }, 's9', ports);
  assert.match(JSON.stringify(reply.line), /wake-at-invalid/);
});

test('a session stop with reason sleep carries wakeAt, plan and phase through to a stopped head', async (t) => {
  const { ask, ports } = stopCase(t);
  const reply = await ask('session stop', { persona: 'lead', name: 'proj-p', reason: 'sleep', wakeAt: '2099-01-01T00:00:00Z', plan: 'plans/p', phase: '01' }, 's10', ports);
  assert.deepEqual(reply.line.data, { stopped: true });
});

test('release check and release run frames carry keepCheckout without dropping it', async (t) => {
  const socketPath = path.join(scratch(t), 'req.sock');
  const seen = serveOnce(t, socketPath, (request) => ({ type: 'REPLY', id: request.id, result: 'done', data: { ticket: request.id, state: 'running' } }));
  await listening();
  assert.deepEqual(await requestHead('release check', { worktree: '/work/wt', keepCheckout: true }, { socketPath }), { ticket: seen[0].id, state: 'running' });
  assert.deepEqual(await requestHead('release run', { keepCheckout: true }, { socketPath }), { ticket: seen[1].id, state: 'running' });
  assert.deepEqual(seen.map((f) => [f.verb, f.args]), [
    ['release check', { worktree: '/work/wt', keepCheckout: true }],
    ['release run', { keepCheckout: true }],
  ]);
});

