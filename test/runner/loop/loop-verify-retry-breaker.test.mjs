import '../../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { moveWork, listWork, readRawEvents, readyWork, recordClaimAttempt } from '../../../src/state/store.mjs';
import { removeWorktree, branchNameFor } from '../../../src/runner/worktree.mjs';
import { unitRuns } from '../loop-worker-fixture.helper.mjs';
import { readFrictionRecords, runOnce, noLog, seedItem, writeCommittingExecutor, writeChunkyCommittingExecutor, writeNoChangeExecutor, writeFlakyThenFixingExecutor, DUMMY_CONFIG, configFor, branchExists, countRuns, plantCommit, fileAtRef, setup } from './loop-fixture.helper.mjs';

// --- verify-miss: retry then park ----------------------------------------

test('verify-miss: worker commits the wrong thing -> retry once, then park to blocked (never proposed)', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-miss' });
  // commits junk.txt, but verify demands output.txt -> goal-check miss
  const config = configFor(writeCommittingExecutor(scriptDir, counterFile, 'junk.txt'));
  const logs = [];

  const result = await runOnce({ repoRoot, config, worktreeDir, log: (line) => logs.push(line) });

  assert.equal(result.outcome, 'drained');
  assert.equal(result.exitCode, 0, `a parked item never fails the run: ${JSON.stringify({ dispatched: result.dispatched, logs })}`);
  assert.ok(logs.includes('fgos-runner: parked "item-miss" (verify-miss, 2 attempt(s))'), JSON.stringify(logs));
  assert.equal(branchExists(repoRoot, 'fgw/item-miss'), true, 'the (wrong) attempt still leaves its branch behind');
  assert.equal(result.dispatched[0].outcome, 'parked');
  assert.equal(result.dispatched[0].errorClass, 'verify-miss');
  assert.equal(result.dispatched[0].attempts, 2);
  assert.equal(countRuns(counterFile), 2); // retry really re-dispatched
  assert.equal(listWork(dir).work['item-miss'].status, 'blocked');
  assert.deepEqual(fs.readdirSync(worktreeDir), []);

  // predicted at claim, and actual on the PARK branch (closes the HIGH-risk
  // "failures learn nothing" gap — a park/halt must not be silent).
  const events = readRawEvents(dir);
  // one dispatch audit per attempt, then the settle straight from todo to
  // blocked (no durable work.move to doing), then the actual outcome
  assert.deepEqual(
    events.map((e) => (e.type === 'work.outcome' ? `work.outcome:${e.payload.predicted ? 'predicted' : 'actual'}` : `${e.type}:${e.payload.to ?? e.payload.id ?? ''}`)),
    ['work.add:item-miss', 'work.outcome:predicted', 'executor.dispatch:item-miss', 'executor.dispatch:item-miss', 'work.attempt:blocked', 'work.move:blocked', 'work.outcome:actual'],
  );
  const predictedEvent = events.find((e) => e.type === 'work.outcome' && e.payload.predicted);
  assert.ok(predictedEvent, 'predicted work.outcome written at claim');
  const actualEvent = events.find((e) => e.type === 'work.outcome' && e.payload.actual);
  assert.ok(actualEvent, 'actual work.outcome written on the park branch');
  assert.equal(actualEvent.payload.actual.outcome, 'parked');
  assert.equal(actualEvent.payload.actual.passed, false);
  assert.equal(actualEvent.payload.actual.errorClass, 'verify-miss');
  assert.equal(actualEvent.payload.actual.attempts, 2);

  // friction channel (S2 — kênh 2 của capture): the runner blames itself at
  // the same park choke-point, layer attributed mechanically from the class.
  const friction = readFrictionRecords(dir, 'item-miss').find((r) => r.type === 'friction-recorded');
  assert.ok(friction, 'friction written on the park branch');
  assert.equal(friction.disposition, 'parked');
  assert.equal(friction.errorClass, 'verify-miss');
  assert.equal(friction.layer, 'verification');
  assert.equal(friction.attempts, 2);
  assert.ok(friction.detail, 'friction carries the failure message');
});

test('P1 fix: retry resets to this item\'s own dispatch baseline, not HEAD — a differently-committing retry never carries the first (failed) attempt\'s commit forward', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-retry-clean' }); // default verify: 'test -f output.txt'
  const config = configFor(writeFlakyThenFixingExecutor(scriptDir, counterFile));

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.outcome, 'drained');
  assert.equal(result.dispatched[0].outcome, 'awaiting-approval');
  assert.equal(result.dispatched[0].attempts, 2);
  assert.equal(listWork(dir).work['item-retry-clean'].status, 'awaiting-approval');

  const branch = branchNameFor('item-retry-clean');
  assert.equal(fileAtRef(repoRoot, branch, 'output.txt'), true, "the retry's own commit landed");
  assert.equal(
    fileAtRef(repoRoot, branch, 'junk.txt'),
    false,
    "the first (failed) attempt's commit was discarded by the retry reset, not carried forward",
  );

  // Exactly one commit ahead of main — proof the retry reset to the dispatch
  // baseline (main's tip), not HEAD, which would have kept the first
  // attempt's commit and stacked the retry's commit on top of it (two ahead).
  const aheadCount = parseInt(
    execFileSync('git', ['rev-list', '--count', `main..${branch}`], { cwd: repoRoot, encoding: 'utf8' }).trim(),
    10,
  );
  assert.equal(aheadCount, 1, 'exactly one commit ahead of main — the failed first attempt did not stack under the retry');
});

test('P1 fix (defect-class sweep): a retry on a root item whose branch already carries a planted commit preserves that pre-existing content while still discarding only its own failed first-attempt commit', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'the-root3' }); // default verify: 'test -f output.txt'

  // Simulate "an earlier leaf already merged into fgw/the-root3" — plant a
  // commit directly on the root's own branch BEFORE it is ever dispatched
  // (mirrors cell fan-out-parallel-9's own planted-commit tests). A
  // dispatch-baseline reset must preserve this; a merge-base(trunk, branch)
  // reset — the explicitly-rejected alternative — would have discarded it.
  plantCommit(repoRoot, worktreeDir, 'the-root3', 'root-marker.txt', 'from an earlier merged leaf\n');

  const result = await runOnce({ repoRoot, config: configFor(writeFlakyThenFixingExecutor(scriptDir, counterFile)), worktreeDir, log: noLog });

  assert.equal(result.outcome, 'drained');
  assert.equal(result.dispatched[0].outcome, 'awaiting-approval');
  assert.equal(result.dispatched[0].attempts, 2);

  const branch = branchNameFor('the-root3');
  assert.equal(fileAtRef(repoRoot, branch, 'root-marker.txt'), true, 'planted (pre-existing) content survived the retry reset');
  assert.equal(fileAtRef(repoRoot, branch, 'output.txt'), true, "the retry's own commit landed");
  assert.equal(fileAtRef(repoRoot, branch, 'junk.txt'), false, "the failed first attempt's own commit was discarded");
});

test('verify passes but the worker changed nothing -> no commit, classified verify-miss, parked after retries', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  // `seed.txt` is already on trunk, so verify passes with zero worker changes.
  seedItem(dir, { id: 'item-nochange', verify: 'test -f seed.txt' });
  const config = configFor(writeNoChangeExecutor(scriptDir, counterFile));
  const logs = [];

  const result = await runOnce({ repoRoot, config, worktreeDir, log: (line) => logs.push(line) });

  assert.equal(result.outcome, 'drained');
  assert.equal(result.exitCode, 0, `a parked item never fails the run: ${JSON.stringify({ dispatched: result.dispatched, logs })}`);
  assert.ok(logs.includes('fgos-runner: commit for "item-nochange": none'), JSON.stringify(logs));
  assert.equal(result.dispatched[0].outcome, 'parked');
  assert.equal(result.dispatched[0].errorClass, 'verify-miss');
  assert.equal(listWork(dir).work['item-nochange'].status, 'blocked');
  assert.equal(execFileSync('git', ['rev-list', '--count', 'main..fgw/item-nochange'], { cwd: repoRoot, encoding: 'utf8' }).trim(), '0', 'nothing was committed');
  const actual = readRawEvents(dir).find((e) => e.type === 'work.outcome' && e.payload.actual);
  assert.equal(actual.payload.actual.errorClass, 'verify-miss');
  assert.deepEqual(fs.readdirSync(worktreeDir), []);
});

// --- spawn-fail: routed by the recovery matrix ----------------------------

test('worker-spawn-fail: an executor the operating system cannot start -> retry per matrix, then park to blocked', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir } = setup();
  seedItem(dir, { id: 'item-nospawn' });
  // An executable file whose interpreter is gone: bind finds the command, the operating system cannot start it.
  const unstartable = path.join(scriptDir, 'unstartable');
  fs.writeFileSync(unstartable, '#!/no/such/interpreter-xyz\n', { mode: 0o755 });
  const config = { ...DUMMY_CONFIG, executor: { ...DUMMY_CONFIG.executor, command: unstartable } };

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.outcome, 'drained');
  assert.equal(result.dispatched[0].outcome, 'parked');
  assert.equal(result.dispatched[0].errorClass, 'worker-spawn-fail');
  assert.equal(result.dispatched[0].attempts, 2);
  assert.equal(listWork(dir).work['item-nospawn'].status, 'blocked');
  assert.deepEqual(fs.readdirSync(worktreeDir), []);
  // worker-dispatch-log (D1/D3/D4): the failing outcome is persisted to
  // .fgos/logs/<id>.log — recoverable after the fact, not console-only.
  const logFile = path.join(dir, 'logs', 'item-nospawn.log');
  assert.ok(fs.existsSync(logFile), 'worker dispatch log persisted for the failed spawn');
  assert.match(fs.readFileSync(logFile, 'utf8'), /worker-spawn-fail/);
});

// --- live log: the item's log points at the running Unit run --------------
// A worker runs as a Unit run, which streams nothing back. The moment the run
// exists the item's log names it and where its stdout lives; the terminal
// block, once the worker settles, still carries the full stdout recap.

test('live log: the item log names the Unit run and its stdout log before the worker settles, and the terminal block carries the full stdout', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-live' });
  const config = configFor(writeChunkyCommittingExecutor(scriptDir, counterFile));

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.outcome, 'drained');
  assert.equal(result.dispatched[0].outcome, 'awaiting-approval');
  const logFile = path.join(dir, 'logs', 'item-live.log');
  const content = fs.readFileSync(logFile, 'utf8');

  const [{ unitRunId }] = unitRuns(repoRoot);
  const pointer = content.indexOf(`worker running as unit run ${unitRunId}`);
  assert.ok(pointer >= 0, 'the log names the Unit run as soon as it exists');
  assert.match(content, new RegExp(`\\.fgos/assignments/${unitRunId}/producer/\\*/runs/\\*/protected/capture/`), 'and where its output is captured while it runs');
  assert.match(content, /stdout\.log once it settles/);
  // the terminal block (D1/D3/D4 recap) appends after the pointer
  const terminalBlock = content.indexOf('=== ');
  assert.ok(terminalBlock > pointer, 'terminal block appended after the run pointer');
  assert.match(content, /exit 0/);
  const recap = content.slice(terminalBlock);
  assert.ok(recap.indexOf('chunk-1-for-output.txt') >= 0 && recap.indexOf('chunk-2-for-output.txt') > recap.indexOf('chunk-1-for-output.txt'), 'terminal block carries the full stdout, in order');
});

test('live log: two items dispatched in the same parallel wave never interleave into each other\'s log file', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-live-a', verify: 'test -f a.txt', refs: ['a.txt'] });
  seedItem(dir, { id: 'item-live-b', verify: 'test -f b.txt', refs: ['b.txt'] });
  const config = {
    ...configFor(writeChunkyCommittingExecutor(scriptDir, counterFile)),
    parallel: { maxRoots: 2, maxLeavesPerRoot: 1 },
  };

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.outcome, 'drained');
  assert.equal(result.dispatched.length, 2);
  assert.ok(result.dispatched.every((r) => r.outcome === 'awaiting-approval'));

  const contentA = fs.readFileSync(path.join(dir, 'logs', 'item-live-a.log'), 'utf8');
  const contentB = fs.readFileSync(path.join(dir, 'logs', 'item-live-b.log'), 'utf8');
  assert.match(contentA, /chunk-1-for-a\.txt/);
  assert.match(contentA, /chunk-2-for-a\.txt/);
  assert.doesNotMatch(contentA, /for-b\.txt/, 'item-a\'s log carries no trace of item-b\'s chunks');
  assert.match(contentB, /chunk-1-for-b\.txt/);
  assert.match(contentB, /chunk-2-for-b\.txt/);
  assert.doesNotMatch(contentB, /for-a\.txt/, 'item-b\'s log carries no trace of item-a\'s chunks');
});

test('live log: .fgos/logs is never committed (the item log did not change the committed surface)', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-live-clean' });
  const config = configFor(writeChunkyCommittingExecutor(scriptDir, counterFile));

  await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.ok(fs.existsSync(path.join(dir, 'logs', 'item-live-clean.log')));
  // main only ever gains the runner's commit of the worker's file —
  // .fgos/logs never enters a git object at all, tracked or not.
  // .fgos/events.jsonl itself IS expected to be committed here (tsk-1ji:
  // claimWork's own opportunistic periodic checkpoint runs on every claim),
  // so this only asserts the live-tee surface, not .fgos as a whole.
  const tracked = execFileSync('git', ['ls-files'], { cwd: repoRoot, encoding: 'utf8' });
  assert.doesNotMatch(tracked, /\.fgos\/logs/, 'no .fgos/logs path is ever committed');
});

// --- anti-loop: max-visits parks the item OFF the frontier ----------------

test('anti-loop: an item at MAX_VISITS is parked todo -> blocked and truly leaves the frontier — the next item runs in the same pass', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-loopy' });
  seedItem(dir, { id: 'item-fresh' });
  // one prior visit for item-loopy: a real settle-style work.attempt
  // (tsk-40m D3: visitCount counts ONLY work.attempt(phase:'execute')
  // events now, never a raw doing-move — hard migration, no dual-count
  // legacy), then parked back to todo via blocked (todo -> doing is
  // retired; blocked stands in for the same "parked mid-flight" shape).
  recordClaimAttempt(dir, { id: 'item-loopy', phase: 'execute', result: 'failed' });
  moveWork(dir, { id: 'item-loopy', to: 'blocked', expectedStatus: 'todo' });
  moveWork(dir, { id: 'item-loopy', to: 'todo', expectedStatus: 'blocked' });
  const config = configFor(writeCommittingExecutor(scriptDir, counterFile));

  const result = await runOnce({ repoRoot, config, worktreeDir, maxVisits: 1, log: noLog });

  // the FIFO head was parked, and the drain moved on instead of hovering
  assert.deepEqual(result.parked, [{ id: 'item-loopy', reason: 'anti-loop-max-visits', visits: 1 }]);
  assert.equal(listWork(dir).work['item-loopy'].status, 'blocked');
  assert.equal(result.outcome, 'drained');
  assert.equal(result.dispatched.length, 1);
  assert.equal(result.dispatched[0].id, 'item-fresh');
  assert.equal(result.dispatched[0].outcome, 'awaiting-approval');
  assert.deepEqual(readyWork(dir), []);
});

test('anti-loop: a human reject (with reason) resets the runner gate — visits BEFORE it no longer count toward the cap', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-reprieved' });
  // one machine visit that would already be AT the cap (maxVisits: 1) on its
  // own — then a human rejects with a reason, which per D1 resets the item's
  // own budget. Reaching `proposed` first (not just blocked -> todo)
  // exercises the real reject edge (awaiting-approval -> todo, reason required).
  recordClaimAttempt(dir, { id: 'item-reprieved', phase: 'execute', result: 'success' });
  moveWork(dir, { id: 'item-reprieved', to: 'awaiting-approval', expectedStatus: 'todo' });
  moveWork(dir, { id: 'item-reprieved', to: 'todo', expectedStatus: 'awaiting-approval', reason: 'not quite right', role: 'human' });
  // lifetime visitCount is already 1 here — the OLD (pre-D1) gate would have
  // parked this item immediately at maxVisits: 1, never dispatching it again.
  const config = configFor(writeCommittingExecutor(scriptDir, counterFile));

  const result = await runOnce({ repoRoot, config, worktreeDir, maxVisits: 1, log: noLog });

  // the human reject reset the budget to 0 doing-entries-since — the item
  // dispatches and proposes instead of being parked as over-limit.
  assert.deepEqual(result.parked, []);
  assert.equal(result.dispatched.length, 1);
  assert.equal(result.dispatched[0].id, 'item-reprieved');
  assert.equal(result.dispatched[0].outcome, 'awaiting-approval');
});

test('anti-loop: a BARE resume (no reason, no human role) does NOT reset the gate — the machine-only loop still dies at the cap', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-loopy-bare' });
  // a real prior visit (work.attempt), then blocked -> todo with no reason,
  // no role: a bare resume, never a human trigger per D1c. The prior visit
  // must still count.
  recordClaimAttempt(dir, { id: 'item-loopy-bare', phase: 'execute', result: 'failed' });
  moveWork(dir, { id: 'item-loopy-bare', to: 'blocked', expectedStatus: 'todo' });
  moveWork(dir, { id: 'item-loopy-bare', to: 'todo', expectedStatus: 'blocked' });
  const config = configFor(writeCommittingExecutor(scriptDir, counterFile));

  const result = await runOnce({ repoRoot, config, worktreeDir, maxVisits: 1, log: noLog });

  assert.deepEqual(result.parked, [{ id: 'item-loopy-bare', reason: 'anti-loop-max-visits', visits: 1 }]);
  assert.equal(listWork(dir).work['item-loopy-bare'].status, 'blocked');
  assert.equal(result.dispatched.length, 0);
});

// --- circuit breaker: consecutive misses halt the whole run ---------------

test('breaker trip: a goal-check miss at threshold parks the item and halts the run — worktree gone, branch kept (halt path teardown)', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-breaker' });
  const config = configFor(writeCommittingExecutor(scriptDir, counterFile, 'junk.txt'));

  const result = await runOnce({ repoRoot, config, worktreeDir, breakerThreshold: 1, log: noLog });

  assert.equal(result.outcome, 'drained');
  assert.equal(result.exitCode, 1);
  assert.equal(result.dispatched[0].outcome, 'halted');
  assert.equal(result.dispatched[0].reason, 'breaker-tripped');
  assert.equal(result.dispatched[0].attempts, 1); // the breaker vetoed the matrix's retry
  assert.equal(countRuns(counterFile), 1);
  assert.equal(listWork(dir).work['item-breaker'].status, 'blocked'); // never dangles in doing
  // removeWorktree ran in the finally even on the halt path
  assert.deepEqual(fs.readdirSync(worktreeDir), []);
  assert.equal(branchExists(repoRoot, 'fgw/item-breaker'), true);

  // friction channel (S2): the HALT path writes friction too — a halt must
  // not be silent any more than a park (ghi CẢ đường thất bại).
  const friction = readFrictionRecords(dir, 'item-breaker').find((r) => r.type === 'friction-recorded');
  assert.ok(friction, 'friction written on the halt branch');
  assert.equal(friction.disposition, 'halted');
  assert.equal(friction.errorClass, 'verify-miss');
  assert.equal(friction.layer, 'verification');
});

test('breaker inert under default config: same goal-check miss with no breakerThreshold override parks the item instead of tripping the breaker (phase2-p1-breaker-inert-fix)', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-breaker-default' });
  const config = configFor(writeCommittingExecutor(scriptDir, counterFile, 'junk.txt'));

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.outcome, 'drained');
  assert.equal(result.exitCode, 0);
  assert.equal(result.dispatched[0].outcome, 'parked');
  assert.equal(result.dispatched[0].errorClass, 'verify-miss');
  assert.equal(result.dispatched[0].attempts, 2);
  assert.equal(countRuns(counterFile), 2); // DEFAULT_MAX_RETRIES retried once, unvetoed by the breaker
});

