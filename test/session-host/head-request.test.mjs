// The owning proof of the head request transport on the Node side: the client speaks the frames of
// head-request.v1.json to a socket this test serves, `startHead` is the one branch (confined asks through the socket,
// a confined worker with no socket is refused by name, anyone else calls the use case directly), and the payload entry
// turns one request into the one result line. What `session start` does stays in head-start.test.mjs; the supervisor's
// side of the wire is proven in packages/run-supervisor/rust/tests/head_request.rs.
import '../helpers/process-tmp-root.mjs';
import { ensureGitAddon } from '../helpers/git-addon.mjs';
import { writeRawProjectConfig } from '../helpers/config-fixture.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import net from 'node:net';
import os from 'node:os';
import path from 'node:path';
import { HeadRequestError, MAX_FRAME_BYTES, MAX_REQUEST_BYTES, requestHead, requestHeadCanI, requestHeadFgos, requestHeadStart, requestHeadWrite } from '../../src/session-host/head-request-client.mjs';
import { HEAD_SUPERVISOR_WIDEN_VERB, requestResult, rotateHead, runHeadRequest, runStopSelf, runTicket, startHead } from '../../src/session-host/head-request.mjs';
import { discussionBranchOf, discussionWorktreeOf } from '../../src/session-host/head-plan.mjs';
import { parseArgs } from '../../src/cli/parse-args.mjs';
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

test('the payload entry hands each questions verb to the host route with the envelope\'s own run directory and returns its answer or its refusal code', async (t) => {
  const runDir = scratch(t);
  const project = scratch(t);
  fs.writeFileSync(path.join(runDir, 'envelope.json'), JSON.stringify({ v: 3, cwd: project, hostBin: '/the/fgos', session: { role: 'head:secretary-miu', requestSocketPath: '/run/s.sock' } }));
  const calls = [];
  const ports = { questions: (call) => { calls.push(call); if (call.request.verb === 'questions cancel') throw Object.assign(new Error('not yours'), { code: 'not-asker' }); return { id: 'q-1' }; } };
  for (const verb of ['questions ask', 'questions ack', 'questions answer']) {
    const done = await runHeadRequest({ runDir, request: { verb, args: { id: 'q-1', role: 'head:shaper-x' } } }, ports);
    assert.deepEqual(done, { exit: 0, line: { result: 'done', data: { id: 'q-1' } } });
  }
  assert.deepEqual(calls[0], { hostBin: '/the/fgos', runDir, cwd: project, request: { verb: 'questions ask', args: { id: 'q-1', role: 'head:shaper-x' } } });
  const refused = await runHeadRequest({ runDir, request: { verb: 'questions cancel', args: { id: 'q-1', reason: 'r' } } }, ports);
  assert.deepEqual(refused, { exit: 70, line: { result: 'error', code: 'not-asker', message: 'not yours' } });
  const notAnObject = await runHeadRequest({ runDir, request: { verb: 'questions ask', args: [] } }, ports);
  assert.equal(notAnObject.line.code, 'bad-args');
});

test('the default host call runs `internal head-questions --run-dir` with the request on stdin and reads its one line', async (t) => {
  const runDir = scratch(t);
  const project = scratch(t);
  const bin = path.join(scratch(t), 'fake-fgos');
  fs.writeFileSync(bin, '#!/bin/sh\ncat > "$0.stdin"\necho "$@" > "$0.argv"\nif [ -f "$0.fail" ]; then echo \'{"result":"error","code":"answer-not-owner","message":"no"}\'; exit 70; fi\necho \'{"result":"done","data":{"id":"q-9"}}\'\n', { mode: 0o755 });
  fs.writeFileSync(path.join(runDir, 'envelope.json'), JSON.stringify({ v: 3, cwd: project, hostBin: bin, session: { role: 'head:secretary-miu', requestSocketPath: '/run/s.sock' } }));
  const done = await runHeadRequest({ runDir, request: { verb: 'questions ack', args: { id: 'q-9' } } });
  assert.deepEqual(done, { exit: 0, line: { result: 'done', data: { id: 'q-9' } } });
  assert.equal(fs.readFileSync(`${bin}.argv`, 'utf8').trim(), `internal head-questions --run-dir ${runDir}`);
  assert.deepEqual(JSON.parse(fs.readFileSync(`${bin}.stdin`, 'utf8')), { v: 1, verb: 'questions ack', args: { id: 'q-9' } });
  fs.writeFileSync(`${bin}.fail`, '');
  const refused = await runHeadRequest({ runDir, request: { verb: 'questions answer', args: { id: 'q-9', option: 'A' } } });
  assert.deepEqual(refused, { exit: 70, line: { result: 'error', code: 'answer-not-owner', message: 'no' } });
  fs.writeFileSync(path.join(runDir, 'envelope.json'), JSON.stringify({ v: 3, cwd: project, hostBin: path.join(project, 'missing'), session: { role: 'head:secretary-miu' } }));
  assert.equal((await runHeadRequest({ runDir, request: { verb: 'questions ack', args: { id: 'q-9' } } })).line.code, 'internal');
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

// ---- the confined door for long verbs: tickets, bindings, host verbs, stop, forQuestion ------------------

test('a head working in a linked worktree has its answer and its land ticket recorded under the project it was started in', async (t) => {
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

  const started = await runHeadRequest({ runDir, request: { id: 't1', verb: 'land', args: { paths: ['plans/p/a.md'], message: 'docs(p): a' } } }, ports);
  assert.equal(started.line.result, 'done');
  const ticket = path.join(fgosDirFromRoot(project), 'runtime', 'head-tickets', 'shaper-x', 't1.json');
  assert.ok(fs.existsSync(ticket), 'the land ticket is under the project');
  assert.equal(JSON.parse(fs.readFileSync(ticket, 'utf8')).cwd, project);
  assert.equal(spawned[0].cwd, project);
  assert.equal(fs.existsSync(path.join(worktree, '.fgos', 'runtime', 'head-tickets')), false, 'no ticket under the worktree');
});

test('an envelope without a session project root acts on its own cwd', async (t) => {
  const { ask, project, spawned, ticketFile } = headCase(t);
  const started = await ask('land', { paths: ['plans/p/a.md'], message: 'docs(p): a' });
  assert.equal(started.line.result, 'done');
  assert.ok(fs.existsSync(ticketFile('t1')));
  assert.equal(spawned[0].cwd, project);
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

test('a land answers a ticket at once, the runner finishes it and request result reads the outcome', async (t) => {
  const { ask, spawned, ticketFile } = headCase(t);
  const started = await ask('land', { paths: ['plans/p/a.md'], message: 'docs(p): a', tests: ['test/a.test.mjs'] });
  assert.deepEqual(started, { exit: 0, line: { result: 'done', data: { ticket: 't1', state: 'running' } } });
  assert.equal(spawned[0].ticketFile, ticketFile('t1'));
  const written = JSON.parse(fs.readFileSync(ticketFile('t1'), 'utf8'));
  assert.deepEqual([written.state, written.verb, written.runner], ['running', 'land', null]);
  assert.deepEqual(written.argv, ['land', '--json', '--paths', 'plans/p/a.md', '--message', 'docs(p): a', '--footprint', 'src/a/**,docs/x.md', '--test', 'test/a.test.mjs']);
  assert.equal((await ask('request result', { id: 't1' }, 'r1')).line.data.state, 'running');
  let hostEnv;
  runTicket(ticketFile('t1'), { selfRecord: () => ({ pid: 1, startTime: 1 }), exec: (_bin, _argv, opts) => { if (_argv[0] !== 'mailbox') hostEnv = opts.env; return { status: 0, stdout: 'noise\n{"result":"done","data":{"mainSha":"abc"}}\n' }; } });
  assert.equal(hostEnv.FGOS_HEAD_TICKET, `${path.basename(path.dirname(ticketFile('t1')))}/t1`, 'the host verb is told its ticket and the head that asked');
  assert.equal(hostEnv.FGOS_HEAD_TICKET_PROGRESS, path.join(path.dirname(ticketFile('t1')), 't1.progress'), 'the host verb receives the progress sidecar path beside the ticket');
  const done = (await ask('request result', { id: 't1' }, 'r2')).line.data;
  assert.deepEqual([done.state, done.exit, done.result.data.mainSha], ['done', 0, 'abc']);
  runTicket(ticketFile('t1'), { exec: () => assert.fail('a finished ticket is never run twice') });
});

test('a planner start that claims a discussion or row answers a ticket whose result is the started session, and a planner with no claim starts inline', async (t) => {
  const { ask, spawned, ticketFile } = headCase(t, { persona: 'planner', name: 'proj-ds-aaaaaaaaaa', writes: [] });
  const claims = { taskOfHead: async () => ({ kind: 'discussion', dir: 'ds-aaaaaaaaaa', path: 'plans/discussions/ds-aaaaaaaaaa/DISCUSSION.md' }) };
  const started = await ask('session start', { persona: 'planner', name: 'ds-aaaaaaaaaa', forQuestion: 'q-1' }, 't1', claims);
  assert.deepEqual(started, { exit: 0, line: { result: 'done', data: { ticket: 't1', state: 'running' } } });
  assert.equal(spawned.length, 1, 'one detached runner holds the claim wait');
  const written = JSON.parse(fs.readFileSync(ticketFile('t1'), 'utf8'));
  assert.deepEqual([written.verb, written.argv], ['session start', ['session', 'start', 'planner', '--name', 'ds-aaaaaaaaaa', '--for-question', 'q-1', '--json']]);
  runTicket(ticketFile('t1'), { selfRecord: () => ({ pid: 1, startTime: 1 }), exec: () => ({ status: 0, stdout: '{"result":"done","data":{"role":"head:planner-ds-aaaaaaaaaa","gen":1}}\n' }) });
  const done = (await ask('request result', { id: 't1' }, 'r1')).line.data;
  assert.deepEqual([done.state, done.verb, done.result.data.role], ['done', 'session start', 'head:planner-ds-aaaaaaaaaa']);

  // A draft plan claims nothing, so the inline start answers (here its own refusal, no ticket and no runner).
  const draft = await ask('session start', { persona: 'planner', name: 'ds-aaaaaaaaaa' }, 't2', { taskOfHead: async () => ({ kind: 'plan', dir: 'p', path: 'plans/p/plan.md' }), claimPlanner: () => assert.fail('no claim for a draft plan') });
  assert.equal(spawned.length, 1);
  assert.equal(draft.line.data?.ticket, undefined);
  assert.equal(fs.existsSync(ticketFile('t2')), false);
});

test('the request release supplies nested host calls, questions and tickets without rewriting the attempt envelope', async (t) => {
  // This owns propagation inside the payload; Rust owns activation selection and handover verification.
  const { runDir, project, ports, ticketFile } = headCase(t);
  const file = path.join(runDir, 'envelope.json');
  const before = fs.readFileSync(file, 'utf8');
  const seen = [];
  const requestHostBin = '/new-release/bin/fgos';
  const ask = (verb, args, id) => runHeadRequest({ runDir, requestHostBin, request: { id, verb, args } }, {
    ...ports,
    hostCall: (call) => { seen.push(call.hostBin); return { status: 0, stdout: '{"data":{}}' }; },
    questions: (call) => { seen.push(call.hostBin); assert.equal(call.runDir, runDir); return {}; },
  });
  assert.equal((await ask('worktree create', { path: '/new/wt', branch: 'b' }, 'q')).exit, 0);
  assert.equal((await ask('questions ask', { input: {} }, 'a')).exit, 0);
  assert.equal((await ask('run', { prompt: 'do it' }, 't1')).exit, 0);
  const ticket = JSON.parse(fs.readFileSync(ticketFile('t1'), 'utf8'));
  assert.equal(ticket.hostBin, requestHostBin);
  runTicket(ticketFile('t1'), { selfRecord: SELF, exec: (bin, argv) => { if (argv[0] !== 'mailbox') seen.push(bin); return { status: 0, stdout: '{}' }; } });
  assert.deepEqual(seen, [requestHostBin, requestHostBin, requestHostBin]);
  assert.equal(fs.readFileSync(file, 'utf8'), before);
  assert.equal(JSON.parse(before).hostBin, '/the/fgos');
  assert.equal(JSON.parse(fs.readFileSync(ticketFile('t1'), 'utf8')).cwd, project);
});

test('request result without an id lists the role tickets newest first and never another role', async (t) => {
  const { ask, ticketFile, project } = headCase(t);
  await ask('land', { paths: ['plans/p/a.md'], message: 'm' }, 'old');
  await new Promise((resolve) => setTimeout(resolve, 5));
  await ask('run', { prompt: 'do it' }, 'new');
  const other = path.join(fgosDirFromRoot(project), 'runtime', 'head-tickets', 'lead-other');
  fs.mkdirSync(other, { recursive: true });
  fs.writeFileSync(path.join(other, 'foreign.json'), JSON.stringify({ id: 'foreign', verb: 'land', state: 'running', startedAt: new Date().toISOString() }));
  const list = (await ask('request result', {}, 'r1')).line.data.tickets;
  assert.deepEqual(list.map((x) => x.id), ['new', 'old']);
  assert.equal((await ask('request result', { id: 'foreign' }, 'r2')).line.code, 'ticket-unknown');
  assert.equal((await ask('request result', { id: '../x' }, 'r3')).line.code, 'ticket-unknown');
  assert.ok(fs.existsSync(ticketFile('old')));
});

test('a ticket id that was used already refuses ticket-used and leaves the first ticket as it was', async (t) => {
  const { ask, ticketFile } = headCase(t);
  await ask('land', { paths: ['plans/p/a.md'], message: 'm' });
  const before = fs.readFileSync(ticketFile('t1'), 'utf8');
  assert.equal((await ask('land', { paths: ['plans/p/b.md'], message: 'm' })).line.code, 'ticket-used');
  assert.equal(fs.readFileSync(ticketFile('t1'), 'utf8'), before);
});

test('a land with several tests emits one --test flag per path', async (t) => {
  const { ask, ticketFile } = headCase(t);
  await ask('land', { paths: ['plans/p/a.md'], message: 'm', tests: ['test/a.test.mjs', 'test/b.test.mjs'] });
  assert.deepEqual(JSON.parse(fs.readFileSync(ticketFile('t1'), 'utf8')).argv, ['land', '--json', '--paths', 'plans/p/a.md', '--message', 'm', '--footprint', 'src/a/**,docs/x.md', '--test', 'test/a.test.mjs', '--test', 'test/b.test.mjs']);
});

test('the process identity of the started runner is on the ticket before the reply', async (t) => {
  const { ask, ticketFile } = headCase(t);
  const started = await ask('run', { prompt: 'x' }, 't1', { observe: (pid) => ({ pid, startTime: 7 }) });
  assert.equal(started.line.data.state, 'running');
  assert.deepEqual(JSON.parse(fs.readFileSync(ticketFile('t1'), 'utf8')).runner, { pid: 4242, startTime: 7 });
});

test('request result shows a ticket the door stored failed/runner-gone as stored, and a running one stays running', async (t) => {
  const { ask, ticketFile } = headCase(t);
  await ask('run', { prompt: 'x' }, 't1');
  await ask('run', { prompt: 'y' }, 't2');
  runTicketStart(ticketFile('t1'));
  runTicketStart(ticketFile('t2'));
  const stored = JSON.parse(fs.readFileSync(ticketFile('t1'), 'utf8'));
  fs.writeFileSync(ticketFile('t1'), JSON.stringify({ ...stored, state: 'failed', code: 'runner-gone', endedAt: new Date().toISOString() }));
  const gone = (await ask('request result', { id: 't1' }, 'r1')).line.data;
  assert.deepEqual([gone.state, gone.code], ['failed', 'runner-gone']);
  assert.equal((await ask('request result', { id: 't2' }, 'r2')).line.data.state, 'running');
});

const SELF = () => ({ pid: 1, startTime: 1 });

test('a failed host run leaves its argv and the host refusal code and message in the ticket, and request result returns them', async (t) => {
  const { ask, ticketFile } = headCase(t);
  await ask('run', { prompt: 'do it', writes: ['src/a/b.mjs'], worktree: '../wt' });
  runTicket(ticketFile('t1'), { selfRecord: SELF, exec: () => ({ status: 4, stdout: '{"result":"error","code":"writes-need-worktree","message":"--writes needs a linked worktree"}\n', stderr: '' }) });
  const failed = (await ask('request result', { id: 't1' }, 'r1')).line.data;
  assert.deepEqual([failed.state, failed.exit, failed.code, failed.message], ['failed', 4, 'writes-need-worktree', '--writes needs a linked worktree']);
  assert.deepEqual(failed.argv, ['run', 'do it', '--writes', 'src/a/b.mjs', '--worktree', '../wt', '--plan', 'plans/p', '--json']);
  assert.equal(JSON.parse(fs.readFileSync(ticketFile('t1'), 'utf8')).code, 'writes-need-worktree');

  await ask('run', { prompt: 'commit fails' }, 't2');
  runTicket(ticketFile('t2'), {
    selfRecord: SELF,
    exec: () => ({
      status: 11,
      stdout: `${JSON.stringify({
        contract: 'fgos.v1',
        data: {
          unitRunId: 'unit-run-11-hook',
          outcome: 'execution-failure',
          results: [{ outcome: 'execution-failure', commit: { status: 'failed', reason: 'hook-refused', error: 'pre-commit refused: plan check failed' } }],
        },
      })}\n`,
      stderr: '',
    }),
  });
  const hookFailed = (await ask('request result', { id: 't2' }, 'r2')).line.data;
  assert.deepEqual([hookFailed.state, hookFailed.exit, hookFailed.code, hookFailed.unitRunId], ['failed', 11, 'execution-failure:commit-failed:hook-refused', 'unit-run-11-hook']);
  assert.equal(hookFailed.message, 'pre-commit refused: plan check failed');

  await ask('run', { prompt: 'blocked run' }, 't3');
  runTicket(ticketFile('t3'), { selfRecord: SELF, exec: () => ({ status: 13, stdout: '{"outcome":"blocked","reason":"missing-credential","error":"no token"}\n', stderr: '' }) });
  const blocked = (await ask('request result', { id: 't3' }, 'r3')).line.data;
  assert.deepEqual([blocked.exit, blocked.code, blocked.message], [13, 'blocked:missing-credential', 'no token']);

  await ask('run', { prompt: 'findings run' }, 't4');
  runTicket(ticketFile('t4'), { selfRecord: SELF, exec: () => ({ status: 14, stdout: '{"outcome":"findings","findings":[{"summary":"missing test"}]}\n', stderr: '' }) });
  const findings = (await ask('request result', { id: 't4' }, 'r4')).line.data;
  assert.deepEqual([findings.exit, findings.code, findings.message], [14, 'findings', 'missing test']);
});

test('a host refusal printed only on stderr as `fgos: <message> [<code>]` is parsed into the ticket code and message', async (t) => {
  const { ask, ticketFile } = headCase(t);
  await ask('run', { prompt: 'x' });
  runTicket(ticketFile('t1'), { selfRecord: SELF, exec: () => ({ status: 4, stdout: '', stderr: 'warming up\nfgos: unknown provider "zz" [provider-unknown]\n' }) });
  const failed = (await ask('request result', { id: 't1' }, 'r1')).line.data;
  assert.deepEqual([failed.code, failed.message, failed.exit], ['provider-unknown', 'unknown provider "zz"', 4]);
  assert.match(failed.stderrTail, /provider-unknown/);
});

test('a run argv leads with the prompt and ends with --json, so the CLI parser reads the prompt as its positional', async (t) => {
  const { ask, ticketFile } = headCase(t);
  await ask('run', { prompt: 'do it', provider: 'p1', capability: 'judge' });
  const { argv } = JSON.parse(fs.readFileSync(ticketFile('t1'), 'utf8'));
  assert.equal(argv[1], 'do it');
  assert.equal(argv.at(-1), '--json');
  const parsed = parseArgs(argv.slice(1));
  assert.equal(parsed.positional[0], 'do it');
  assert.equal(parsed.flags.json, true);
  assert.equal(parsed.flags.provider, 'p1');
});

test('the refusal the Node run verb prints on stderr (`fgos: <message>` then the fault-recorded note) is kept as the ticket message', async (t) => {
  const { ask, ticketFile } = headCase(t);
  await ask('run', { prompt: 'x' });
  const stderr = 'fgos: fgos run "<prompt>" needs a non-empty prompt\nfgos: invocation fault recorded to /p/.fgos/faults/f1.json\n';
  runTicket(ticketFile('t1'), { selfRecord: SELF, exec: () => ({ status: 4, stdout: '', stderr }) });
  const failed = (await ask('request result', { id: 't1' }, 'r1')).line.data;
  assert.deepEqual([failed.code, failed.message, failed.exit], ['exit-4', 'fgos run "<prompt>" needs a non-empty prompt', 4]);
});

test('a failed ticket bounds the stored message and stderr tail, and an unreadable failure keeps exit-N', async (t) => {
  const { ask, ticketFile } = headCase(t);
  await ask('run', { prompt: 'x' });
  const lines = Array.from({ length: 200 }, (_, i) => `line ${i} ${'y'.repeat(50)}`).join('\n');
  runTicket(ticketFile('t1'), { selfRecord: SELF, exec: () => ({ status: 7, stdout: JSON.stringify({ message: 'm'.repeat(5000) }), stderr: lines }) });
  const failed = (await ask('request result', { id: 't1' }, 'r1')).line.data;
  assert.equal(failed.code, 'exit-7');
  assert.equal(failed.message.length, 1024);
  assert.ok(failed.stderrTail.length <= 1024);
  assert.ok(failed.stderrTail.split('\n').length <= 12);
  assert.ok(failed.stderrTail.endsWith('y'.repeat(50)));
});

/** Gives a ticket the runner record its detached runner writes first. */
function runTicketStart(file) {
  const ticket = JSON.parse(fs.readFileSync(file, 'utf8'));
  fs.writeFileSync(file, JSON.stringify({ ...ticket, runner: { pid: 999999, startTime: 1 } }));
}

test('request result waits for a running ticket to end, at most the seconds asked', async (t) => {
  const { ask, ticketFile } = headCase(t);
  await ask('run', { prompt: 'x' });
  let polls = 0;
  const sleep = async () => {
    polls += 1;
    if (polls === 2) runTicket(ticketFile('t1'), { selfRecord: () => ({ pid: 1, startTime: 1 }), exec: () => ({ status: 0, stdout: '{"data":{"results":[{"unitRunId":"unit-run-77-abc"}]}}\n' }) });
  };
  const waited = (await ask('request result', { id: 't1', wait: 30 }, 'r1', { sleep })).line.data;
  assert.deepEqual([waited.state, waited.unitRunId, waited.assignment.dir], ['done', 'unit-run-77-abc', '.fgos/assignments/unit-run-77-abc']);
  assert.equal(waited.assignment.present, false);
  assert.equal((await ask('request result', { id: 't1', wait: 'soon' }, 'r2')).line.code, 'bad-args');
});

test('request result of a run ticket reads the settled outcome from its assignment record', async (t) => {
  const { ask, ticketFile, project } = headCase(t);
  await ask('run', { prompt: 'x' });
  runTicket(ticketFile('t1'), { selfRecord: () => ({ pid: 1, startTime: 1 }), exec: () => ({ status: 0, stdout: '{"data":{"results":[{"unitRunId":"unit-run-5-abc"}]}}\n' }) });
  const unitDir = path.join(fgosDirFromRoot(project), 'assignments', 'unit-run-5-abc');
  fs.mkdirSync(unitDir, { recursive: true });
  fs.writeFileSync(path.join(unitDir, 'unit.json'), JSON.stringify({ execution: { status: 'settled' } }));
  fs.writeFileSync(path.join(unitDir, 'unit-summary.json'), JSON.stringify({ outcome: 'pass', settledAt: '2026-11-19T01:00:00Z' }));
  const view = (await ask('request result', { id: 't1' }, 'r1')).line.data;
  assert.deepEqual(view.assignment, { dir: '.fgos/assignments/unit-run-5-abc', present: true, settled: true, outcome: 'pass', settledAt: '2026-11-19T01:00:00Z' });
});

test('request result waits up to 110 seconds unconfined, 50 through the route, and reports a status line each 10 seconds', async (t) => {
  const { ask, ticketFile, project } = headCase(t);
  await ask('land', { branch: 'task/p-1' }, 't1');
  const ticket = JSON.parse(fs.readFileSync(ticketFile('t1'), 'utf8'));
  const startMs = Date.parse(ticket.startedAt);

  let unconfinedClock = startMs;
  const statuses = [];
  const unconfined = await requestResult(
    { projectRoot: project, role: 'head:lead-proj-p', id: 't1', wait: 200 },
    {
      now: () => unconfinedClock,
      sleep: async (ms) => { unconfinedClock += ms; },
      onStatus: (line) => { statuses.push({ atS: (unconfinedClock - startMs) / 1000, line }); },
    },
  );
  assert.equal(unconfined.state, 'running');
  assert.equal(unconfinedClock - startMs, 110_000, 'unconfined wait caps at 110 s');
  assert.deepEqual(statuses.map((s) => s.atS), [10, 20, 30, 40, 50, 60, 70, 80, 90, 100]);
  assert.equal(statuses[0].line, 'ticket t1 running 10s');
  assert.equal(statuses[9].line, 'ticket t1 running 1m40s');

  let routeClock = startMs;
  const routed = (await ask('request result', { id: 't1', wait: 200 }, 'r1', {
    now: () => routeClock,
    sleep: async (ms) => { routeClock += ms; },
  })).line.data;
  assert.equal(routed.state, 'running');
  assert.equal(routeClock - startMs, 50_000, 'route wait caps at 50 s under the 60 s route bound');
});

test('a running ticket shows its progress, the slot queue ahead of it and the unit run id from its progress file', async (t) => {
  const { ask, ticketFile, project } = headCase(t);
  await ask('land', { branch: 'task/p-1' }, 'l1');
  const l1File = ticketFile('l1');
  const l1Dir = path.dirname(l1File);
  const l1 = JSON.parse(fs.readFileSync(l1File, 'utf8'));
  const startedMs = Date.parse(l1.startedAt);
  const progressFile = path.join(l1Dir, 'l1.progress');

  fs.writeFileSync(progressFile, JSON.stringify({
    at: '2026-12-13T00:03:12.000Z',
    since: '2026-12-13T00:02:00.000Z',
    phase: 'gate',
    gate: 'cargo test',
    attempt: 2,
  }));
  const gateView = (await ask('request result', { id: 'l1' }, 'g1', { now: () => startedMs + 192_000 })).line.data;
  assert.equal(gateView.progress.phase, 'gate');
  assert.equal(gateView.progress.gate, 'cargo test');
  assert.equal(gateView.progress.attempt, 2);
  assert.equal(gateView.progress.ahead, undefined);
  assert.equal(gateView.status, 'ticket l1 running 3m12s: land gate "cargo test" (attempt 2)');

  const otherHeadDir = path.join(path.dirname(l1Dir), 'lead-other');
  fs.mkdirSync(otherHeadDir, { recursive: true });
  const writeSidecar = (dir, id, ticket, progress) => {
    if (ticket !== null) fs.writeFileSync(path.join(dir, `${id}.json`), JSON.stringify({ id, verb: 'land', ...ticket }));
    fs.writeFileSync(path.join(dir, `${id}.progress`), typeof progress === 'string' ? progress : JSON.stringify(progress));
  };
  writeSidecar(otherHeadDir, 'o1', { state: 'running', startedAt: '2026-12-13T00:01:00.000Z' }, { phase: 'slot-wait', since: '2026-12-13T00:01:00.000Z' });
  writeSidecar(l1Dir, 'l0', { state: 'running', startedAt: new Date(startedMs - 30_000).toISOString() }, { phase: 'slot-wait', since: '2026-12-13T00:01:30.000Z' });
  writeSidecar(otherHeadDir, 'later', { state: 'running', startedAt: '2026-12-13T00:03:00.000Z' }, { phase: 'slot-wait', since: '2026-12-13T00:03:00.000Z' });
  writeSidecar(otherHeadDir, 'gating', { state: 'running', startedAt: '2026-12-13T00:00:30.000Z' }, { phase: 'gate', since: '2026-12-13T00:00:30.000Z' });
  writeSidecar(otherHeadDir, 'settled-done', { state: 'done', startedAt: '2026-12-13T00:00:10.000Z' }, { phase: 'slot-wait', since: '2026-12-13T00:00:10.000Z' });
  writeSidecar(otherHeadDir, 'settled-failed', { state: 'failed', code: 'runner-gone', startedAt: '2026-12-13T00:00:20.000Z' }, { phase: 'slot-wait', since: '2026-12-13T00:00:20.000Z' });
  writeSidecar(otherHeadDir, 'orphan', null, { phase: 'slot-wait', since: '2026-12-13T00:00:25.000Z' });
  writeSidecar(otherHeadDir, 'corrupt', { state: 'running', startedAt: '2026-12-13T00:00:05.000Z' }, '{not-json');
  fs.writeFileSync(progressFile, JSON.stringify({
    at: '2026-12-13T00:02:10.000Z',
    since: '2026-12-13T00:02:00.000Z',
    phase: 'slot-wait',
    attempt: 1,
  }));
  const slotView = (await ask('request result', { id: 'l1' }, 'g2', { now: () => startedMs + 45_000 })).line.data;
  assert.equal(slotView.progress.phase, 'slot-wait');
  assert.equal(slotView.progress.ahead, 2);
  assert.equal(slotView.status, 'ticket l1 running 45s: land slot-wait (attempt 1), 2 ahead');

  // List form ignores *.progress as ticket files.
  const listed = (await ask('request result', {}, 'list1')).line.data.tickets;
  assert.deepEqual(listed.map((x) => x.id), ['l1', 'l0']);

  // An unreadable progress file is ignored cleanly.
  fs.writeFileSync(progressFile, '{broken');
  const unreadableView = (await ask('request result', { id: 'l1' }, 'g3', { now: () => startedMs + 12_000 })).line.data;
  assert.equal(unreadableView.progress, undefined);
  assert.equal(unreadableView.status, 'ticket l1 running 12s');

  // A running run ticket reads unitRunId and assignment from its progress file.
  await ask('run', { prompt: 'work' }, 'r1');
  const r1ProgressFile = path.join(l1Dir, 'r1.progress');
  fs.writeFileSync(r1ProgressFile, JSON.stringify({
    at: '2026-12-13T00:00:05.000Z',
    since: '2026-12-13T00:00:05.000Z',
    unitRunId: 'unit-run-live-9',
  }));
  const runView = (await ask('request result', { id: 'r1' }, 'g4')).line.data;
  assert.equal(runView.unitRunId, 'unit-run-live-9');
  assert.deepEqual(runView.assignment, { dir: '.fgos/assignments/unit-run-live-9', present: false, settled: false });
  assert.ok(fs.existsSync(path.join(fgosDirFromRoot(project), 'runtime', 'head-tickets', 'lead-proj-p', 'r1.progress')));

  // Settling a ticket removes its <id>.progress file on both done and failed outcomes.
  runTicket(ticketFile('r1'), { selfRecord: SELF, exec: () => ({ status: 0, stdout: '{"data":{"results":[{"unitRunId":"unit-run-live-9"}]}}\n' }) });
  assert.equal(fs.existsSync(r1ProgressFile), false);
  fs.writeFileSync(progressFile, JSON.stringify({ phase: 'slot-wait', since: '2026-12-13T00:02:00.000Z' }));
  runTicket(l1File, { selfRecord: SELF, exec: () => ({ status: 4, stdout: '{"result":"error","code":"land-remote-diverged","message":"moved"}\n' }) });
  assert.equal(fs.existsSync(progressFile), false);
});

test('a settled ticket wakes its head once through mailbox send and a refused wake never changes the ticket state', async (t) => {
  const { ask, ticketFile } = headCase(t);
  const head = path.basename(path.dirname(ticketFile('r1')));
  const wakeArgv = (id, tail) => ['mailbox', 'send', '--wake', '--to', `head:${head}`, '--', `ticket ${id} (run) ${tail}; read it with fgos request result ${id}`];
  await ask('run', { prompt: 'x' }, 'r1');
  let calls = [];
  const identityNames = ['FGOS_SESSION_ID', 'CLAUDE_CODE_SESSION_ID', 'CODEX_THREAD_ID', 'PI_SESSION_ID', 'PI_SESSION_FILE', 'FGOS_PARENT_WRITER_ID'];
  for (const name of identityNames) process.env[name] = 'head-own';
  t.after(() => { for (const name of identityNames) delete process.env[name]; });
  const exec = (result) => (bin, argv, opts) => { calls.push({ argv, timeout: opts.timeout, env: opts.env }); return calls.length === 1 ? result : { status: 0 }; };
  runTicket(ticketFile('r1'), { selfRecord: SELF, identityNames, exec: exec({ status: 0, stdout: '{}' }) });
  assert.equal(calls.length, 2);
  assert.deepEqual(calls[1].argv, wakeArgv('r1', 'done'));
  assert.equal(calls[1].timeout, 10_000);
  for (const name of identityNames) assert.equal(Object.hasOwn(calls[1].env, name), false, name);
  await ask('run', { prompt: 'y' }, 'r2');
  calls = [];
  const failedRun = runTicket(ticketFile('r2'), { selfRecord: SELF, exec: exec({ status: 4, stdout: '{"result":"error","code":"writes-need-worktree","message":"bad"}\n' }) });
  assert.equal(calls.length, 2);
  assert.deepEqual(calls[1].argv, wakeArgv('r2', 'failed: writes-need-worktree'));
  assert.equal(failedRun.wake, undefined);
  await ask('run', { prompt: 'z' }, 'r3');
  const refused = runTicket(ticketFile('r3'), { selfRecord: SELF, exec: (bin, argv) => (argv[0] === 'mailbox' ? { status: 3 } : { status: 0, stdout: '{}' }) });
  const stored = JSON.parse(fs.readFileSync(ticketFile('r3'), 'utf8'));
  assert.equal(stored.state, 'done');
  assert.equal(stored.wake, 'refused:3');
  assert.equal(refused.wake, 'refused:3');
});

test('a failed run ticket keeps the unit run id its progress file held when the host printed no JSON, and an exit-11 run with no outcome names its cause', async (t) => {
  const { ask, ticketFile } = headCase(t);
  await ask('run', { prompt: 'x' }, 'r1');
  const progress = path.join(path.dirname(ticketFile('r1')), 'r1.progress');
  const failed = runTicket(ticketFile('r1'), { selfRecord: SELF, exec: (bin, argv) => {
    if (argv[0] === 'mailbox') return { status: 0 };
    fs.writeFileSync(progress, JSON.stringify({ unitRunId: 'unit-run-live-9' }));
    return { status: 11, stdout: '' };
  } });
  assert.equal(failed.unitRunId, 'unit-run-live-9');
  assert.equal(failed.code, 'run-ended-without-outcome');
});

test('a run ticket starts fgos run without the dispatch depth marker, with the prompt as its own argument', async (t) => {
  const { ask, ticketFile } = headCase(t);
  process.env.FGOS_DISPATCH_DEPTH = '2';
  t.after(() => { delete process.env.FGOS_DISPATCH_DEPTH; });
  await ask('run', { prompt: 'do the work', writes: ['src/a/b.mjs'], provider: 'codex', worktree: '../wt' });
  const ticket = JSON.parse(fs.readFileSync(ticketFile('t1'), 'utf8'));
  assert.deepEqual(ticket.argv, ['run', 'do the work', '--writes', 'src/a/b.mjs', '--provider', 'codex', '--worktree', '../wt', '--plan', 'plans/p', '--json']);
  let seen;
  runTicket(ticketFile('t1'), { selfRecord: () => ({ pid: 1, startTime: 1 }), exec: (bin, argv, options) => { if (argv[0] !== 'mailbox') seen = { bin, argv, env: options.env }; return { status: 0, stdout: '{}' }; } });
  assert.equal(seen.bin, '/the/fgos');
  assert.equal(seen.argv[0], 'run');
  assert.equal(Object.hasOwn(seen.env, 'FGOS_DISPATCH_DEPTH'), false);
});

test('a lead run that writes is tagged with the lead\'s own plan, and an explicit plan is kept as given', async (t) => {
  const { ask, ticketFile } = headCase(t);
  await ask('run', { prompt: 'a', writes: ['src/a/b.mjs'], worktree: '../wt' });
  assert.deepEqual(JSON.parse(fs.readFileSync(ticketFile('t1'), 'utf8')).argv.slice(-3), ['--plan', 'plans/p', '--json']);
  await ask('run', { prompt: 'b', writes: ['src/a/b.mjs'], worktree: '../wt', plan: 'plans/other', phase: '2' }, 'r2');
  const argv = JSON.parse(fs.readFileSync(ticketFile('r2'), 'utf8')).argv;
  assert.deepEqual(argv.filter((a) => a === '--plan').length, 1);
  assert.deepEqual(argv.slice(argv.indexOf('--plan'), argv.indexOf('--plan') + 4), ['--plan', 'plans/other', '--phase', '2']);
});

// One refusal per behaviour: each case names the verb, its args, the code and what makes the request refuse.
const REFUSALS = [
  ['a land path outside the grant', 'land', { paths: ['src/x.mjs'], message: 'm' }, 'path-outside-grant'],
  ['a land path that climbs out of the grant', 'land', { paths: ['plans/p/../../x'], message: 'm' }, 'path-outside-grant'],
  ['a run write outside the footprint', 'run', { prompt: 'x', writes: ['src/other/b.mjs'] }, 'write-outside-footprint'],
  ['a run write glob wider than the footprint glob', 'run', { prompt: 'x', writes: ['src/a/**/*.mjs', 'src/**'] }, 'write-outside-footprint'],
  ['a run with a unit file', 'run', { unit: 'plans/p/u.json' }, 'bad-args'],
  ['a land of both a branch and paths', 'land', { branch: 'b', paths: ['plans/p/a'], message: 'm' }, 'bad-args'],
  ['a land with an unknown key', 'land', { paths: ['plans/p/a'], message: 'm', extra: 1 }, 'bad-args'],
  ['a run prompt that starts with a dash', 'run', { prompt: '--not-a-flag' }, 'bad-args'],
  ['a run provider that starts with a dash', 'run', { prompt: 'x', provider: '--writes' }, 'bad-args'],
  ['a run capability that starts with a dash', 'run', { prompt: 'x', capability: '-x' }, 'bad-args'],
  ['a run worktree that starts with a dash', 'run', { prompt: 'x', worktree: '--writes' }, 'bad-args'],
  ['a run write that starts with a dash', 'run', { prompt: 'x', writes: ['-x'] }, 'bad-args'],
  ['a land message that starts with a dash', 'land', { paths: ['plans/p/a.md'], message: '--branch' }, 'bad-args'],
  ['a land test path that starts with a dash', 'land', { paths: ['plans/p/a.md'], message: 'm', tests: ['--x'] }, 'bad-args'],
  ['a land branch that starts with a dash', 'land', { branch: '--footprint' }, 'bad-args'],
];
for (const [what, verb, args, code, extra] of REFUSALS) {
  test(`the route refuses ${what} with ${code}`, async (t) => {
    const { ask, spawned } = headCase(t);
    assert.equal((await ask(verb, args, 't1', extra)).line.code, code);
    assert.equal(spawned.length, 0);
  });
}

test('a run write inside a footprint directory or its glob is accepted', async (t) => {
  const { ask } = headCase(t);
  assert.equal((await ask('run', { prompt: 'x', writes: ['src/a/deep/f.mjs', 'src/a/*.mjs', 'docs/x.md'] })).exit, 0);
});

test('a literal run write a footprint glob covers as a path is accepted, and one outside it is refused', async (t) => {
  const { ask } = headCase(t);
  const glob = { planOf: async () => ({ dir: 'p', footprint: ['docs/*.md'] }) };
  assert.equal((await ask('run', { prompt: 'x', writes: ['docs/x.md'] }, 't1', glob)).exit, 0);
  assert.equal((await ask('run', { prompt: 'x', writes: ['docs/x.txt'] }, 't2', glob)).line.code, 'write-outside-footprint');
});

test('a literal run write of a tracked .fgos file the footprint lists is forwarded, and one only a wildcard covers is refused', async (t) => {
  const { ask, ticketFile } = headCase(t);
  const listed = { planOf: async () => ({ dir: 'p', footprint: ['src/a/**', '.fgos/config.yaml'] }) };
  assert.equal((await ask('run', { prompt: 'x', writes: ['.fgos/config.yaml'] }, 't1', listed)).exit, 0);
  const argv = JSON.parse(fs.readFileSync(ticketFile('t1'), 'utf8')).argv;
  assert.equal(argv[argv.indexOf('--writes') + 1], '.fgos/config.yaml');
  assert.equal((await ask('run', { prompt: 'x', writes: ['.fgos/other.yaml'] }, 't2', listed)).line.code, 'write-outside-footprint');
  const wild = { planOf: async () => ({ dir: 'p', footprint: ['.fgos/**'] }) };
  assert.equal((await ask('run', { prompt: 'x', writes: ['.fgos/other.yaml'] }, 't3', wild)).line.code, 'write-outside-footprint');
});

/** The real plan read (plan.md at the trunk tip) with the footprint the Rust host answers, which joins the plan with its pending widens. */
function hostFootprint(effective) {
  const calls = [];
  const extra = {
    planOf: undefined,
    plan: { handle: 'proj', listPlanDirs: async () => ['p'], readPlan: async () => '---\nstatus: running\nfootprint:\n  - src/a/**\n---\n' },
    hostCall: (call) => { calls.push(call.argv); return { status: 0, stdout: JSON.stringify({ data: { plan: 'p', footprint: effective, pending: [] } }) }; },
  };
  return { calls, extra };
}

test('a run write a pending widen covers is accepted from the footprint the host answers, and one it does not cover is refused', async (t) => {
  const { ask, ticketFile } = headCase(t);
  const widened = hostFootprint(['src/a/**', 'lib/one.rs']);
  assert.equal((await ask('run', { prompt: 'x', writes: ['lib/one.rs'] }, 't1', widened.extra)).exit, 0);
  assert.deepEqual(widened.calls[0], ['supervisor', 'footprint', 'p', '--json']);
  const argv = JSON.parse(fs.readFileSync(ticketFile('t1'), 'utf8')).argv;
  assert.equal(argv[argv.indexOf('--writes') + 1], 'lib/one.rs');
  const plain = hostFootprint(['src/a/**']);
  assert.equal((await ask('run', { prompt: 'x', writes: ['lib/one.rs'] }, 't2', plain.extra)).line.code, 'write-outside-footprint');
});

test('a lead branch land is held to the footprint the host answers, pending widens included', async (t) => {
  const { ask, ticketFile } = headCase(t);
  const widened = hostFootprint(['src/a/**', 'lib/one.rs']);
  assert.equal((await ask('land', { branch: 'task/p-1' }, 't1', widened.extra)).exit, 0);
  const argv = JSON.parse(fs.readFileSync(ticketFile('t1'), 'utf8')).argv;
  assert.equal(argv[argv.indexOf('--footprint') + 1], 'src/a/**,lib/one.rs');
});

test('a literal run write the footprint glob covers only as a path is forwarded as the covering footprint entry, never as its own subtree', async (t) => {
  const { ask, ticketFile } = headCase(t);
  const glob = { planOf: async () => ({ dir: 'p', footprint: ['src/a/*'] }) };
  assert.equal((await ask('run', { prompt: 'x', writes: ['src/a/b'] }, 't1', glob)).exit, 0);
  const argv = JSON.parse(fs.readFileSync(ticketFile('t1'), 'utf8')).argv;
  assert.equal(argv[argv.indexOf('--writes') + 1], 'src/a/*');
});

test('a lead paths land whose plan has no footprint is refused write-outside-footprint and never omits the bound', async (t) => {
  const lead = headCase(t);
  const refused = await lead.ask('land', { paths: ['plans/p/a.md'], message: 'm' }, 't4', { planOf: async () => ({ dir: 'p', footprint: [] }) });
  assert.equal(refused.line.code, 'write-outside-footprint');
  assert.equal(lead.spawned.length, 0);
});

test('request result refuses a role that is not a head role before it becomes a path', async (t) => {
  const bad = headCase(t);
  const envelopeFile = path.join(bad.runDir, 'envelope.json');
  const envelope = JSON.parse(fs.readFileSync(envelopeFile, 'utf8'));
  envelope.session.role = 'head:../../x';
  fs.writeFileSync(envelopeFile, JSON.stringify(envelope));
  assert.equal((await bad.ask('request result', {}, 'r9')).line.code, 'bad-role');
});

test('a lead paths land passes its plan footprint as --footprint', async (t) => {
  const lead = headCase(t);
  assert.equal((await lead.ask('land', { paths: ['plans/p/plan.md'], message: 'm' }, 't7')).exit, 0);
  assert.deepEqual(JSON.parse(fs.readFileSync(lead.ticketFile('t7'), 'utf8')).argv, ['land', '--json', '--paths', 'plans/p/plan.md', '--message', 'm', '--footprint', 'src/a/**,docs/x.md']);
});

test('a lead branch land passes its plan footprint as --footprint', async (t) => {
  const lead = headCase(t);
  assert.equal((await lead.ask('land', { branch: 'task/p-1' }, 't6')).exit, 0);
  assert.deepEqual(JSON.parse(fs.readFileSync(lead.ticketFile('t6'), 'utf8')).argv, ['land', '--json', '--branch', 'task/p-1', '--footprint', 'src/a/**,docs/x.md']);
});

test('a lead branch land whose plan has no footprint is refused write-outside-footprint and never omits the bound', async (t) => {
  const lead = headCase(t);
  const refused = await lead.ask('land', { branch: 'task/p-1' }, 't1', { planOf: async () => ({ dir: 'p', footprint: [] }) });
  assert.equal(refused.line.code, 'write-outside-footprint');
  assert.match(refused.line.message, /no footprint/);
  assert.equal(lead.spawned.length, 0);
});

test('a branch land from a planner is refused land-branch-lead-only', async (t) => {
  const planner = headCase(t, { persona: 'planner', name: 'proj-p', writes: ['plans'] });
  assert.equal((await planner.ask('land', { branch: 'task/p-1' })).line.code, 'land-branch-lead-only');
});

test('discussionBranchOf and discussionWorktreeOf build the discussion checkout names', () => {
  assert.equal(discussionBranchOf('topic-1'), 'discussion/topic-1');
  assert.equal(discussionWorktreeOf('/home/u/project', 'topic-1'), '/home/u/project-worktrees/topic-1');
  assert.equal(discussionWorktreeOf('/home/u/project/', 'topic-1'), '/home/u/project-worktrees/topic-1');
});

test('a shaper lands its own branch with its discussion footprint', async (t) => {
  const shaper = headCase(t, { persona: 'shaper', name: 'proj-topic-x', writes: ['plans/discussions/topic-x'] });
  const ports = { discussionOf: async () => ({ kind: 'discussion', dir: 'topic-x', path: 'plans/discussions/topic-x/DISCUSSION.md' }) };
  const done = await shaper.ask('land', { branch: 'discussion/topic-x' }, 't1', ports);
  assert.equal(done.exit, 0);
  assert.deepEqual(JSON.parse(fs.readFileSync(shaper.ticketFile('t1'), 'utf8')).argv, ['land', '--json', '--branch', 'discussion/topic-x', '--footprint', 'plans/discussions/topic-x']);
});

test('a shaper branch land of another branch is refused land-branch-not-own', async (t) => {
  const shaper = headCase(t, { persona: 'shaper', name: 'proj-topic-x', writes: ['plans/discussions/topic-x'] });
  const ports = { discussionOf: async () => ({ kind: 'discussion', dir: 'topic-x', path: 'plans/discussions/topic-x/DISCUSSION.md' }) };
  const refused = await shaper.ask('land', { branch: 'discussion/other-topic' }, 't2', ports);
  assert.equal(refused.line.code, 'land-branch-not-own');
  assert.match(refused.line.message, /not this shaper's own discussion branch/);
  assert.equal(shaper.spawned.length, 0);
});

test('a shaper lands a discussion that exists only on its branch, and another shaper is refused land-branch-not-own', async (t) => {
  const dir = 'ds-abcdefghij-branch-only';
  const discussion = { handle: 'proj', listDiscussionDirs: () => [dir], readDiscussion: () => '---\nid: ds-abcdefghij\n---\n# d\n' };
  const owner = headCase(t, { persona: 'shaper', name: 'proj-branch-only', writes: [`plans/discussions/${dir}`] });
  const done = await owner.ask('land', { branch: `discussion/${dir}` }, 't1', { discussion });
  assert.equal(done.exit, 0);
  assert.deepEqual(JSON.parse(fs.readFileSync(owner.ticketFile('t1'), 'utf8')).argv, ['land', '--json', '--branch', `discussion/${dir}`, '--footprint', `plans/discussions/${dir}`]);
  const other = headCase(t, { persona: 'shaper', name: 'proj-someone-else', writes: ['plans/discussions/someone-else'] });
  const refused = await other.ask('land', { branch: `discussion/${dir}` }, 't2', { discussion });
  assert.equal(refused.line.code, 'land-branch-not-own');
  assert.equal(other.spawned.length, 0);
});

test('a paths land from a planner inside its grant is accepted', async (t) => {
  const planner = headCase(t, { persona: 'planner', name: 'proj-p', writes: ['plans'] });
  assert.equal((await planner.ask('land', { paths: ['plans/a.md'], message: 'm' })).exit, 0);
});

test('a run from a planner is refused role-mismatch', async (t) => {
  const planner = headCase(t, { persona: 'planner', name: 'proj-p', writes: ['plans'] });
  assert.equal((await planner.ask('run', { prompt: 'x' })).line.code, 'role-mismatch');
});

test('worktree create without a branch is refused, with one it runs the host verb', async (t) => {
  const { ask } = headCase(t);
  const calls = [];
  const hostCall = (call) => { calls.push(call); return { status: 0, stdout: '{"data":{"path":"/wt","branch":"task/x"}}\n' }; };
  assert.equal((await ask('worktree create', { path: '/w/p-wt' }, 'w1', { hostCall })).line.code, 'bad-args');
  assert.equal(calls.length, 0);
  const done = await ask('worktree create', { path: '/w/p-wt', branch: 'task/x', base: 'main' }, 'w2', { hostCall });
  assert.deepEqual(done.line.data, { path: '/wt', branch: 'task/x' });
  assert.deepEqual(calls[0].argv, ['worktree', 'create', '/w/p-wt', '--branch', 'task/x', '--base', 'main', '--json']);
  const failing = await ask('worktree create', { path: '/w/p-wt', branch: 'task/x' }, 'w3', { hostCall: () => ({ status: 1, stdout: '' }) });
  assert.equal(failing.line.code, 'worktree-create-failed');
});

test('worktree create refuses a relative path and a path inside the project root, naming why', async (t) => {
  const { ask, project } = headCase(t);
  const hostCall = () => { throw new Error('the host must not be called'); };
  const relative = await ask('worktree create', { path: '../wt', branch: 'task/x' }, 'w1', { hostCall });
  assert.equal(relative.line.code, 'bad-args');
  assert.match(relative.line.message, /absolute/);
  const inside = await ask('worktree create', { path: path.join(project, 'wt'), branch: 'task/x' }, 'w2', { hostCall });
  assert.equal(inside.line.code, 'bad-args');
  assert.match(inside.line.message, /outside the project root/);
});

test('worktree create keeps the host refusal code in the answer', async (t) => {
  const { ask } = headCase(t);
  const hostCall = () => ({ status: 1, stdout: '', stderr: 'fgos: the git admin name wt is in use [worktree-admin-name-in-use]\n' });
  const refused = await ask('worktree create', { path: '/w/wt', branch: 'task/x' }, 'w1', { hostCall });
  assert.equal(refused.line.code, 'worktree-admin-name-in-use');
  assert.match(refused.line.message, /admin name/);
});

test('supervisor done on an empty queue answers stopping and starts the stop of the caller own role', async (t) => {
  const { ask } = headCase(t, { persona: 'supervisor', name: 'proj', writes: [] });
  const stops = [];
  const base = { spawnStop: (call) => { stops.push(call); return { pid: 99 }; } };
  const busy = await ask('supervisor done', {}, 'd1', { ...base, hostCall: () => ({ status: 1, stdout: '{"code":"events-unhandled","message":"2 left"}\n' }) });
  assert.equal(busy.line.code, 'events-unhandled');
  assert.equal(stops.length, 0);
  const done = await ask('supervisor done', {}, 'd2', { ...base, hostCall: (call) => ({ status: 0, stdout: `{"data":{"done":true,"argv":${JSON.stringify(call.argv)}}}\n` }) });
  assert.deepEqual(done.line.data, { done: true, argv: ['supervisor', 'done', '--json'], stopping: true });
  assert.equal(stops.length, 1);
  assert.deepEqual([stops[0].persona, stops[0].name], ['supervisor', 'proj']);
});

const echoArgv = { hostCall: (call) => ({ status: 0, stdout: `{"data":{"argv":${JSON.stringify(call.argv)}}}\n` }) };

test('a host refusal keeps its code, from the JSON line or from stderr', async (t) => {
  const { ask } = headCase(t, { persona: 'supervisor', name: 'proj', writes: [] });
  const json = await ask('supervisor done', {}, 'q5', { hostCall: () => ({ status: 1, stdout: '{"code":"event-store-no-repository","message":"none"}\n' }) });
  assert.equal(json.line.code, 'event-store-no-repository');
  const stderr = await ask('supervisor done', {}, 'q7', { hostCall: () => ({ status: 4, stdout: '', stderr: 'fgos: no event raised with id nope [event-unknown]\n' }) });
  assert.equal(stderr.line.code, 'event-unknown');
});

test('the host answer is read as one indented document, and an answer that is no JSON or too large is refused by name', async (t) => {
  const { ask } = headCase(t, { persona: 'supervisor', name: 'proj', writes: [] });
  const pretty = await ask('supervisor done', {}, 'q6', { hostCall: () => ({ status: 0, stdout: JSON.stringify({ contract: 'fgos.v1', data: { done: false } }, null, 2) }) });
  assert.deepEqual(pretty.line.data, { done: false });
  const text = await ask('supervisor done', {}, 'q8', { hostCall: () => ({ status: 0, stdout: 'queue: 2 events\n' }) });
  assert.equal(text.line.code, 'host-output-unreadable');
  const empty = await ask('supervisor done', {}, 'q9', { hostCall: () => ({ status: 0, stdout: '' }) });
  assert.equal(empty.line.code, 'host-output-unreadable');
  const big = await ask('supervisor done', {}, 'q10', { hostCall: () => ({ status: 0, stdout: JSON.stringify({ data: { plans: 'x'.repeat(61_000) } }) }) });
  assert.equal(big.line.code, 'reply-too-large');
  assert.match(big.line.message, /\d{5} bytes/);
});

test('supervisor done reports stopping only when the detached stop process started', async (t) => {
  const { ask } = headCase(t, { persona: 'supervisor', name: 'proj', writes: [] });
  const hostCall = () => ({ status: 0, stdout: '{"data":{"done":true}}\n' });
  const failed = await ask('supervisor done', {}, 'd1', { hostCall, spawnStop: () => ({ pid: null, error: 'EAGAIN' }) });
  assert.deepEqual(failed.line.data, { done: true });
});

test('the detached stop of the own session waits for the route to exit, then stops the role', async () => {
  const order = [];
  let alive = 2;
  await runStopSelf({ persona: 'supervisor', name: 'proj', projectRoot: '/p', waitPid: 77 }, {
    observe: () => ({ pid: 77, startTime: 1 }),
    alive: () => { order.push('alive?'); alive -= 1; return alive > 0; },
    sleep: async () => { order.push('sleep'); },
    stop: { identity: () => { order.push('stop'); return { live: false }; }, host: {} },
  });
  assert.deepEqual(order.slice(0, 3), ['alive?', 'sleep', 'alive?']);
  assert.equal(order.at(-1), 'stop');
  assert.equal(order.filter((x) => x === 'alive?').length, 2);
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

// ---- coordination verbs: evidence, the stop rule and the secretary run -------

const hostEcho = (calls) => (call) => { calls.push(call); return { status: 0, stdout: `{"data":{"argv":${JSON.stringify(call.argv)}}}\n` }; };

test('metrics record writes coordination kinds only: the records go to the host verb on stdin and any other kind refuses the whole call', async (t) => {
  const { ask } = headCase(t, { persona: 'secretary', name: 'miu', writes: [] });
  const calls = [];
  const records = [{ kind: 'fgos.coordination.act', subject: { kind: 'event', id: 'e1' }, attrs: { 'fgos.coordination.act': 'wake' } }];
  const done = await ask('metrics record', { records }, 'm1', { hostCall: hostEcho(calls) });
  assert.equal(done.exit, 0);
  assert.deepEqual(calls[0].argv, ['metrics', 'record', '--json', '-']);
  assert.deepEqual(JSON.parse(calls[0].input), records);
  const refused = await ask('metrics record', { records: [...records, { kind: 'fgos.run.settled' }] }, 'm2', { hostCall: hostEcho(calls) });
  assert.equal(refused.line.code, 'kind-not-allowed');
  assert.equal((await ask('metrics record', { records: [] }, 'm3', { hostCall: hostEcho(calls) })).line.code, 'bad-args');
  assert.equal(calls.length, 1, 'a refused call writes nothing');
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

/** A secretary head, a linked worktree (its checkout marker is a file) and the configured ceilings. */
function secretaryRun(t) {
  const worktree = scratch(t);
  fs.writeFileSync(path.join(worktree, '.git'), 'gitdir: /somewhere\n');
  const c = headCase(t, { persona: 'secretary', name: 'miu', writes: [] });
  return { ...c, worktree, ports: { secretaryRun: () => ({ maxMinutes: 15, tier: 'standard' }) } };
}

const ticketArgv = (file) => JSON.parse(fs.readFileSync(file, 'utf8')).argv;

test('a secretary run is one read-only unit under the secretary.run ceilings', async (t) => {
  const { ask, ticketFile, ports } = secretaryRun(t);
  assert.equal((await ask('run', { prompt: 'check the queue' }, 'u1', ports)).line.data.state, 'running');
  assert.deepEqual(ticketArgv(ticketFile('u1')), ['run', 'check the queue', '--timeout', '15m', '--override', '{"tier":"standard"}', '--json']);
  assert.equal((await ask('run', { prompt: 'x', maxMinutes: 5, tier: 'mini' }, 'u2', ports)).exit, 0);
  assert.deepEqual(ticketArgv(ticketFile('u2')).slice(2, 6), ['--timeout', '5m', '--override', '{"tier":"mini"}']);
  assert.equal((await ask('run', { prompt: 'x', maxMinutes: 16 }, 'u3', ports)).line.code, 'run-ceiling-exceeded');
  assert.equal((await ask('run', { prompt: 'x', tier: 'advanced' }, 'u4', ports)).line.code, 'run-ceiling-exceeded');
  assert.equal((await ask('run', { prompt: 'x', units: [{}, {}] }, 'u5', ports)).line.code, 'run-one-unit');
  assert.equal((await ask('run', { prompt: 'x', unit: 'u.yaml' }, 'u6', ports)).line.code, 'run-one-unit');
  assert.equal((await ask('run', { prompt: 'x', provider: 'p' }, 'u7', ports)).line.code, 'bad-args');
});

test('a supervisor run is the same one bounded unit as the secretary run, and a planner is still refused', async (t) => {
  const worktree = scratch(t);
  fs.writeFileSync(path.join(worktree, '.git'), 'gitdir: /somewhere\n');
  const { ask, ticketFile } = headCase(t, { persona: 'supervisor', name: 'proj', writes: [] });
  const ports = { secretaryRun: () => ({ maxMinutes: 15, tier: 'standard' }) };
  assert.equal((await ask('run', { prompt: 'unstick it' }, 'w1', ports)).line.data.state, 'running');
  assert.deepEqual(ticketArgv(ticketFile('w1')), ['run', 'unstick it', '--timeout', '15m', '--override', '{"tier":"standard"}', '--json']);
  assert.equal((await ask('run', { prompt: 'x', maxMinutes: 16 }, 'w2', ports)).line.code, 'run-ceiling-exceeded');
  assert.equal((await ask('run', { prompt: 'x', units: [{}] }, 'w3', ports)).line.code, 'run-one-unit');
  assert.equal((await ask('run', { prompt: 'x', writes: ['docs/a.md'] }, 'w4', ports)).line.code, 'writes-need-linked-worktree');
  const planner = headCase(t, { persona: 'planner', name: 'x', writes: [] });
  assert.equal((await planner.ask('run', { prompt: 'x' }, 'w5', ports)).line.code, 'role-mismatch');
});

test('a secretary run that writes needs a linked worktree', async (t) => {
  const { ask, ticketFile, worktree, ports } = secretaryRun(t);
  assert.equal((await ask('run', { prompt: 'x', writes: ['docs/a.md'] }, 'v1', ports)).line.code, 'writes-need-linked-worktree');
  assert.equal((await ask('run', { prompt: 'x', writes: ['docs/a.md'], worktree: '/not/a/worktree' }, 'v2', ports)).line.code, 'writes-need-linked-worktree');
  assert.equal((await ask('run', { prompt: 'x', writes: ['../a.md'], worktree }, 'v3', ports)).line.code, 'bad-args');
  assert.equal((await ask('run', { prompt: 'x', writes: ['docs/a.md'], worktree }, 'v4', ports)).exit, 0);
  assert.deepEqual(ticketArgv(ticketFile('v4')).slice(-5), ['--writes', 'docs/a.md', '--worktree', worktree, '--json']);
});

// ---- supervisor widen -----------------------------------------------------------------------------

test('a lead supervisor widen answers a ticket at once and records correct argv', async (t) => {
  const { ask, spawned, ticketFile } = headCase(t);
  const started = await ask('supervisor widen', {
    plan: 'p',
    phase: '1',
    paths: ['src/b/**', 'docs/b.md'],
    criterion: 1,
  }, 'w1');
  assert.deepEqual(started, { exit: 0, line: { result: 'done', data: { ticket: 'w1', state: 'running' } } });
  assert.equal(spawned[0].ticketFile, ticketFile('w1'));
  const written = JSON.parse(fs.readFileSync(ticketFile('w1'), 'utf8'));
  assert.deepEqual([written.state, written.verb, written.runner], ['running', 'supervisor widen', null]);
  assert.deepEqual(written.argv, [
    'supervisor',
    'widen',
    'p',
    '--phase',
    '1',
    '--path',
    'src/b/**',
    '--path',
    'docs/b.md',
    '--criterion',
    '1',
    '--json',
  ]);
  assert.equal((await ask('request result', { id: 'w1' }, 'r1')).line.data.state, 'running');
  runTicket(ticketFile('w1'), {
    selfRecord: () => ({ pid: 1, startTime: 1 }),
    exec: () => ({ status: 0, stdout: '{"result":"done","data":{"plan":"p","commit":"abc1234"}}\n' }),
  });
  const done = (await ask('request result', { id: 'w1' }, 'r2')).line.data;
  assert.deepEqual([done.state, done.exit, done.result.data.commit], ['done', 0, 'abc1234']);

  // Single path and phase 2
  const single = await ask('supervisor widen', {
    plan: 'p',
    phase: '2',
    path: 'src/c.mjs',
    criterion: 2,
  }, 'w2');
  assert.equal(single.exit, 0);
  assert.deepEqual(JSON.parse(fs.readFileSync(ticketFile('w2'), 'utf8')).argv, [
    'supervisor',
    'widen',
    'p',
    '--phase',
    '2',
    '--path',
    'src/c.mjs',
    '--criterion',
    '2',
    '--json',
  ]);
});

test('a lead naming another plan in supervisor widen is refused plan-not-own', async (t) => {
  const { ask } = headCase(t);
  const res = await ask('supervisor widen', {
    plan: 'other-plan',
    phase: '1',
    path: 'src/b/new.mjs',
    criterion: 1,
  });
  assert.equal(res.line.code, 'plan-not-own');
});

test('the supervisor widens another plan and both of its paths reach the host argv', async (t) => {
  const supervisor = headCase(t, { persona: 'supervisor', name: 'proj-s', writes: [] });
  const started = await supervisor.ask('supervisor widen', {
    plan: 'plans/other-plan/',
    phase: '3',
    paths: ['src/x.mjs', 'docs/y.md'],
    criterion: 2,
  }, 'w9');
  assert.equal(started.exit, 0);
  assert.deepEqual(JSON.parse(fs.readFileSync(supervisor.ticketFile('w9'), 'utf8')).argv, [
    'supervisor', 'widen', 'other-plan', '--phase', '3', '--path', 'src/x.mjs', '--path', 'docs/y.md', '--criterion', '2', '--json',
  ]);
});

test('supervisor widen validates arguments and flags starting with dash', async (t) => {
  const { ask } = headCase(t);
  assert.equal((await ask('supervisor widen', { plan: '--p', phase: '1', path: 'src/b/**', criterion: 1 })).line.code, 'bad-args');
  assert.equal((await ask('supervisor widen', { plan: 'p', phase: '--1', path: 'src/b/**', criterion: 1 })).line.code, 'bad-args');
  assert.equal((await ask('supervisor widen', { plan: 'p', phase: '1', path: '--src', criterion: 1 })).line.code, 'bad-args');
  assert.equal((await ask('supervisor widen', { plan: 'p', phase: '1', path: 'src/a,src/b', criterion: 1 })).line.code, 'bad-args');
  assert.equal((await ask('supervisor widen', { plan: 'p', phase: '1', path: 'src/b/**', criterion: -1 })).line.code, 'bad-args');
  assert.equal((await ask('supervisor widen', { plan: 'p', phase: '1', path: 'src/b/**', criterion: 0 })).line.code, 'bad-args');
  assert.equal((await ask('supervisor widen', { plan: 'p', phase: '1', path: 'src/b/**', criterion: 'not-a-number' })).line.code, 'bad-args');
  assert.equal((await ask('supervisor widen', { plan: 'p', path: 'src/b/**', criterion: 1 })).line.code, 'bad-args');
  assert.equal((await ask('supervisor widen', { plan: 'p', phase: '1', criterion: 1 })).line.code, 'bad-args');
  assert.equal((await ask('supervisor widen', { plan: 'p', phase: '1', path: 'src/b/**' })).line.code, 'bad-args');
  assert.equal((await ask('supervisor widen', { plan: 'p', phase: '1', path: 'src/b/**', criterion: 1, extraKey: 'bad' })).line.code, 'bad-args');
  assert.equal((await ask('supervisor widen', { dir: 'p', phase: '1', path: 'src/b/**', criterion: 1 })).line.code, 'bad-args');
  assert.equal((await ask('supervisor widen', { plan: 'p', phase: '1', path: 'src/b/**', criterion: 1, argv: ['p'] })).line.code, 'bad-args');
});

test('supervisor widen called by non-lead is refused role-mismatch', async (t) => {
  const planner = headCase(t, { persona: 'planner', name: 'proj-p', writes: ['plans'] });
  const res = await planner.ask('supervisor widen', {
    plan: 'p',
    phase: '1',
    path: 'src/b/**',
    criterion: 1,
  });
  assert.equal(res.line.code, 'role-mismatch');
});

test('e2e: a lead widens its own running plan footprint and subsequent run --writes passes', async (t) => {
  const hostBin = process.env.FGOS_HOST_BIN;
  if (!hostBin || !fs.existsSync(hostBin)) {
    t.skip('FGOS_HOST_BIN must name a host binary built from this checkout');
    return;
  }
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-widen-e2e-'));
  t.after(() => fs.rmSync(temp, { recursive: true, force: true }));

  const homeDir = path.join(temp, 'home');
  const stateDir = path.join(temp, 'state');
  fs.mkdirSync(homeDir, { recursive: true });
  fs.mkdirSync(stateDir, { recursive: true, mode: 0o700 });

  const remote = path.join(temp, 'remote.git');
  execFileSync('git', ['init', '-q', '--bare', '--initial-branch=main', remote]);

  const root = path.join(temp, 'project');
  execFileSync('git', ['clone', '-q', remote, root]);
  const git = (...args) => execFileSync('git', ['-C', root, ...args], { encoding: 'utf8' });

  git('checkout', '-q', '-b', 'main');
  git('config', 'fgos.machineid', 'm-test');
  git('config', 'user.name', 't');
  git('config', 'user.email', 't@example.invalid');

  const planDir = '261127-0143-test-widen';
  const planPath = path.join(root, 'plans', planDir, 'plan.md');
  fs.mkdirSync(path.dirname(planPath), { recursive: true });
  fs.mkdirSync(path.join(root, '.fgos'), { recursive: true });
  fs.writeFileSync(path.join(root, '.fgos', 'project.json'), JSON.stringify({
    v: 1,
    projectId: '0123456789abcdef0123456789abcdef',
    handle: 'proj',
    createdAt: '2026-11-27T00:00:00.000Z',
  }) + '\n');

  const initialPlan = `---
contract: plan-v1
title: Test plan
status: running
priority: P0
footprint:
  - src/a/**
created: 2026-11-27
lead: head:lead-proj-${planDir}
---

# Test plan

## Acceptance criteria

1. Add new feature in src/b/new.mjs

## Phases

| id | title | dependson | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | First phase | - | src/a/** | 1 | running |
`;
  fs.writeFileSync(planPath, initialPlan);
  fs.writeFileSync(path.join(root, 'src.txt'), 'base\n');
  git('add', '-f', '.');
  git('commit', '-q', '-m', 'init');
  git('push', '-q', '-u', 'origin', 'main');
  git('remote', 'set-head', 'origin', 'main');

  const fence = path.join(root, '.fgos', 'locks', 'activation.lock');
  fs.mkdirSync(fence, { recursive: true });
  fs.writeFileSync(path.join(fence, 'TOMBSTONE'), '{"at":"fixture","v":1,"lock":"activation","by":"fgos git"}\n');

  const locks = path.join(root, '.git', 'fgos', 'events', 'locks');
  fs.mkdirSync(locks, { recursive: true, mode: 0o700 });
  fs.chmodSync(path.join(root, '.git', 'fgos'), 0o700);

  writeRawProjectConfig(root, '# @fgos:v1\nland:\n  gates:\n    - run: "true"\n');
  fs.writeFileSync(
    path.join(root, '.git', 'info', 'exclude'),
    '.fgos/*.yaml\n.fgos/locks/\n.fgos/runtime/\n.fgos/observe/\n',
  );

  fs.mkdirSync(path.join(stateDir, 'fgos'), { recursive: true, mode: 0o700 });
  fs.writeFileSync(path.join(stateDir, 'machine-id'), 'm-test\n', { mode: 0o600 });
  fs.writeFileSync(path.join(stateDir, 'fgos', 'machine-id'), 'm-test\n', { mode: 0o600 });

  const hostEnv = {
    ...process.env,
    HOME: homeDir,
    XDG_STATE_HOME: stateDir,
    FGOS_STATE_ROOT: path.join(stateDir, 'fgos'),
    FGOS_SESSION_ID: 'head-widen-1',
  };

  const runDir = scratch(t);
  const headRole = `head:lead-proj-${planDir}`;
  fs.writeFileSync(path.join(runDir, 'envelope.json'), JSON.stringify({
    v: 3,
    cwd: root,
    hostBin,
    unitRunId: 'head-widen-1',
    session: {
      role: headRole,
      persona: 'lead',
      name: `proj-${planDir}`,
      writes: [`plans/${planDir}`],
      requestSocketPath: '/run/s.sock',
    },
  }));

  const ask = (verb, args, id = 't1', ports = {}) => runHeadRequest({ runDir, requestHostBin: hostBin, request: { id, verb, args } }, ports);
  const ticketFile = (id) => path.join(fgosDirFromRoot(root), 'runtime', 'head-tickets', `lead-proj-${planDir}`, `${id}.json`);

  // 1. run --writes <p> is refused write-outside-footprint
  const targetPath = 'src/b/new.mjs';
  const refused = await ask('run', { prompt: 'implement feature', writes: [targetPath] }, 'r1');
  assert.equal(refused.line.code, 'write-outside-footprint');

  // 2. supervisor widen <own plan> --phase 1 --path <p> --criterion 1
  const widenRes = await ask('supervisor widen', {
    plan: planDir,
    phase: '1',
    path: targetPath,
    criterion: 1,
  }, 'w1', {
    spawnRunner: () => ({ pid: 1 }),
    observe: () => null,
  });
  assert.equal(widenRes.exit, 0);
  assert.equal(widenRes.line.data.state, 'running');

  // Run the ticket to completion with the real host binary and host env
  const ticketPath = ticketFile('w1');
  assert.ok(fs.existsSync(ticketPath));
  const doneTicket = runTicket(ticketPath, { env: hostEnv });
  assert.equal(doneTicket.state, 'done');
  assert.equal(doneTicket.exit, 0);

  // Read result back via request result
  const resultRes = await ask('request result', { id: 'w1' }, 'res1');
  assert.equal(resultRes.line.data.state, 'done');

  // 3. The widen made no commit: plan.md at the trunk tip is untouched and the path waits in the pending store
  const tipPlanText = execFileSync('git', ['-C', root, 'show', 'main:plans/' + planDir + '/plan.md'], { encoding: 'utf8' });
  assert.equal(tipPlanText, initialPlan, 'a widen no longer edits plan.md on main');
  assert.equal(git('rev-list', '--count', 'main').trim(), '1', 'a widen makes no main commit');
  const pendingDir = path.join(root, '.fgos', 'runtime', 'pending-widens', planDir);
  assert.equal(fs.readdirSync(pendingDir).length, 1, 'the widened path waits as one pending record');

  // 4. Same run --writes <p> passes the footprint check, from the footprint the host answers
  const allowed = await ask('run', { prompt: 'implement feature', writes: [targetPath] }, 'r2', {
    spawnRunner: () => ({ pid: 9999 }),
  });
  assert.equal(allowed.exit, 0);
  assert.equal(allowed.line.data.state, 'running');
});

test('a lead run carries sync, plan, phase, timeout and effort to the host argv and refuses override as an unknown key', async (t) => {
  const { ask, ticketFile } = headCase(t);
  await ask('run', { prompt: 'do it', writes: ['src/a/b.mjs'], worktree: '../wt', sync: 'main', plan: 'plans/p', phase: '2', timeout: '30m', effort: 'high' });
  assert.deepEqual(ticketArgv(ticketFile('t1')), ['run', 'do it', '--writes', 'src/a/b.mjs', '--worktree', '../wt', '--sync', 'main', '--plan', 'plans/p', '--phase', '2', '--timeout', '30m', '--effort', 'high', '--json']);
  const refused = await ask('run', { prompt: 'x', override: 'claude' }, 't2');
  assert.equal(refused.line.code, 'bad-args');
  assert.match(JSON.stringify(refused.line), /override/);
  assert.equal(fs.existsSync(ticketFile('t2')), false);
  assert.match(JSON.stringify((await ask('run', { prompt: 'x', sync: '--writes' }, 't3')).line), /bad-args|dash|start with/);
});

test('a secretary run keeps its ceilings for a timeout in minutes and carries plan, phase and effort', async (t) => {
  const { ask, ticketFile, ports } = secretaryRun(t);
  assert.equal((await ask('run', { prompt: 'x', timeout: '5m', plan: 'plans/p', phase: '1', effort: 'low' }, 'v1', ports)).exit, 0);
  assert.deepEqual(ticketArgv(ticketFile('v1')), ['run', 'x', '--timeout', '5m', '--override', '{"tier":"standard"}', '--plan', 'plans/p', '--phase', '1', '--effort', 'low', '--json']);
  assert.equal((await ask('run', { prompt: 'x', timeout: '16m' }, 'v2', ports)).line.code, 'run-ceiling-exceeded');
  assert.equal((await ask('run', { prompt: 'x', timeout: '90s' }, 'v3', ports)).line.code, 'bad-args');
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

