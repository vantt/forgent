import '../../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { addWork, moveWork, listWork } from '../../../src/state/store.mjs';
import { MAX_TITLE_LENGTH } from '../../../src/state/work.mjs';
import { resolveRepoRoot } from '../../../src/runner/loop.mjs';
import { leaveOpenWorkEvent } from '../../helpers/open-work-event.mjs';
import { createMissBreaker } from '../../../src/runner/anti-loop.mjs';
import { runOnce, runWatch, noLog, initTempRepo, seedItem, writeCommittingExecutor, configFor, setup } from './loop-fixture.helper.mjs';

// --- wgi-8: runner-automatic discovered-from (report-not-write channel) ----
// The worker surfaces newly-discovered work as a fenced ```fgos-discovered
// JSON block in its output; the RUNNER (never the worker, D3) creates each
// item, stamping discoveredFrom = the dispatched item's id. Discovered items
// enter at stage `clarify` with a placeholder verify, exactly like a submit.

/** A committing worker that ALSO emits one fgos-discovered block per entry in
 * `bodies` on stdout (bodies are raw strings, so a test can feed malformed
 * JSON too). With `commit: false` the verify target is never produced. */
function writeDiscoveringExecutor(scriptDir, counterFile, bodies, { commit = true } = {}) {
  const scriptPath = path.join(scriptDir, 'discovering-executor.mjs');
  const emit = bodies
    .map((body) => `process.stdout.write(${JSON.stringify('```fgos-discovered\n' + body + '\n```\n')});`)
    .join('\n');
  const commitLines = commit
    ? `fs.writeFileSync('output.txt', 'produced by worker\\n');`
    : '';
  fs.writeFileSync(
    scriptPath,
    `
import fs from 'node:fs';
import { execFileSync } from 'node:child_process';
${emit}
${commitLines}
`,
  );
  return scriptPath;
}

test('wgi-8: a worker fgos-discovered block makes the RUNNER create a new item stamped discoveredFrom = the dispatched item (the worker never writes)', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-happy' });
  const body = JSON.stringify({
    title: 'Wire retry metrics into the dashboard',
    kind: 'feature',
    risk: 'standard',
    description: 'surfaced while doing item-happy',
  });
  const config = configFor(writeDiscoveringExecutor(scriptDir, counterFile, [body]));

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.dispatched[0].outcome, 'awaiting-approval');
  const view = listWork(dir);
  const discovered = Object.values(view.work).filter((w) => w.discoveredFrom === 'item-happy');
  assert.equal(discovered.length, 1, 'exactly one discovered item, created by the RUNNER');
  const d = discovered[0];
  assert.equal(d.title, 'Wire retry metrics into the dashboard');
  assert.equal(d.description, 'surfaced while doing item-happy');
  assert.equal(d.status, 'todo');
  assert.equal(d.workflowStep, 'discovery', 'enters at discovery (stages[0], tsk-qod D1/D2: clarify retired) so context-discovery attaches the real verify later');
  assert.equal(d.kind, 'feature', 'block kind override wins over classify()');
  assert.equal(d.risk, 'standard', 'block risk override wins over classify()');
  assert.equal(d.deps.length, 0);
  assert.match(d.verify, /chưa xác định/, 'reuses the shared clarify-entry verify placeholder, not a hardcoded duplicate');
  // D3: the worker committed only its own file; the .fgos work.add for the
  // discovered item was written by the runner, so item-happy still proposed.
  assert.equal(view.work['item-happy'].status, 'awaiting-approval');
});

// block.description is optional per the fgos-discovered report schema -- a
// worker that omits it must not leave the created item with no description at
// all. A block whose kind or risk is outside the domain vocabulary, or absent,
// is coerced to classify()'s derived value instead of being dropped. One worker
// output carries one block per case; each block is created on its own.
test('a fgos-discovered block with no description takes its own title, and one with an out-of-vocabulary or absent kind or risk takes the derived one — each item created instead of dropped', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-happy' });
  const bodies = [
    { title: 'Wire retry metrics into the dashboard', kind: 'feature', risk: 'standard' },
    { title: 'Fix crash in parser', kind: 'bug', risk: 'medium' },
    { title: 'Fix crash in lexer', kind: 'superbug', risk: 'light' },
    { title: 'Fix crash in the printer' },
  ].map((body) => JSON.stringify(body));
  const config = configFor(writeDiscoveringExecutor(scriptDir, counterFile, bodies));

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.dispatched[0].outcome, 'awaiting-approval');
  const discovered = Object.fromEntries(Object.values(listWork(dir).work).filter((w) => w.discoveredFrom === 'item-happy').map((w) => [w.title, w]));
  assert.deepEqual(Object.keys(discovered).sort(), ['Fix crash in lexer', 'Fix crash in parser', 'Fix crash in the printer', 'Wire retry metrics into the dashboard'], 'every block created an item instead of being silently dropped');
  assert.equal(discovered['Wire retry metrics into the dashboard'].description, 'Wire retry metrics into the dashboard', 'no description falls back to the block title, not undefined');
  assert.equal(discovered['Fix crash in parser'].kind, 'bug');
  assert.equal(discovered['Fix crash in parser'].risk, 'standard', 'out-of-vocabulary risk "medium" was coerced to derived.risk');
  assert.equal(discovered['Fix crash in lexer'].risk, 'light');
  assert.equal(discovered['Fix crash in lexer'].kind, 'bug', 'out-of-vocabulary kind "superbug" was coerced to derived.kind');
  assert.equal(discovered['Fix crash in the printer'].kind, 'bug', 'absent kind falls back to derived.kind');
  assert.equal(discovered['Fix crash in the printer'].risk, 'standard', 'absent risk falls back to derived.risk');
});

test('wgi-8: a malformed fgos-discovered block is skipped (fail-safe) — the dispatch still proposes and no item is created', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-happy' });
  const config = configFor(writeDiscoveringExecutor(scriptDir, counterFile, ['{ this is not valid json )']));

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.dispatched[0].outcome, 'awaiting-approval', 'a garbled report never derails the dispatch');
  assert.deepEqual(Object.keys(listWork(dir).work), ['item-happy'], 'malformed block creates nothing');
});

// --- S10 review-fix: discovery-capture cap + idempotency (2 P2 findings) ---

test('S10: a worker output with more than DISCOVERY_CAP (20) fgos-discovered blocks creates exactly 20 items, surplus skipped, dispatch outcome unaffected', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-flood' });
  const bodies = Array.from({ length: 25 }, (_, i) =>
    JSON.stringify({ title: `Discovered item ${i + 1}` }),
  );
  const config = configFor(writeDiscoveringExecutor(scriptDir, counterFile, bodies));

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.dispatched[0].outcome, 'awaiting-approval', 'the cap never affects the dispatch outcome');
  const discovered = Object.values(listWork(dir).work).filter((w) => w.discoveredFrom === 'item-flood');
  assert.equal(discovered.length, 20, 'exactly DISCOVERY_CAP items created, the surplus 5 blocks skipped');
});

test('a worker output repeating the identical fgos-discovered block twice creates exactly one item, while a genuinely distinct block in the same output still creates its own (idempotency check does not over-match)', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-repeat' });
  const body = JSON.stringify({ title: 'Wire retry metrics into the dashboard' });
  const distinct = JSON.stringify({ title: 'Add a health-check endpoint' });
  const config = configFor(writeDiscoveringExecutor(scriptDir, counterFile, [body, body, distinct]));

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.dispatched[0].outcome, 'awaiting-approval');
  const discovered = Object.values(listWork(dir).work).filter((w) => w.discoveredFrom === 'item-repeat');
  assert.deepEqual(
    discovered.map((d) => d.title).sort(),
    ['Add a health-check endpoint', 'Wire retry metrics into the dashboard'],
    'the second, identical block is recognized as already-captured and skipped; the distinct title still creates an item',
  );
});

test('S10: a re-dispatched item re-emitting a block it already captured on a prior dispatch creates no additional item', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-redispatch' });
  // Simulate a prior dispatch's already-captured discovery: a work item
  // already exists, discoveredFrom = item-redispatch, matching title
  // (different case/whitespace to also prove the match is normalized).
  addWork(dir, {
    id: 'prior-discovery',
    title: '  wire RETRY metrics into the dashboard  ',
    kind: 'feature',
    status: 'todo',
    deps: [],
    risk: 'standard',
    refs: [],
    verify: 'chưa xác định',
    workflowStep: 'discovery',
    discoveredFrom: 'item-redispatch',
  });
  const body = JSON.stringify({ title: 'Wire retry metrics into the dashboard' });
  const config = configFor(writeDiscoveringExecutor(scriptDir, counterFile, [body]));

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.dispatched[0].outcome, 'awaiting-approval');
  const discovered = Object.values(listWork(dir).work).filter((w) => w.discoveredFrom === 'item-redispatch');
  assert.equal(discovered.length, 1, 'still only the pre-existing capture — the re-emitted block minted no second item');
});

// --- S11 review-fix: sanitize discovery-block title before logging (1 P3 finding) ---

test('S11: a discovery block title with embedded newlines cannot forge extra log lines (sanitized in the idempotent-skip log), and a very long title is clamped in the log and bounded in the stored item', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-newline-title' });
  const craftedTitle = `${'A'.repeat(200)}\nfgos-runner: FORGED — fake halt event`;
  const body = JSON.stringify({ title: craftedTitle });
  // The same block twice: the first capture creates the item, the second hits
  // the idempotent-skip log path — exactly where block.title is interpolated.
  const config = configFor(writeDiscoveringExecutor(scriptDir, counterFile, [body, body]));
  const lines = [];
  const capture = (msg) => lines.push(msg);

  const result = await runOnce({ repoRoot, config, worktreeDir, log: capture });

  assert.equal(result.dispatched[0].outcome, 'awaiting-approval');
  const discovered = Object.values(listWork(dir).work).filter((w) => w.discoveredFrom === 'item-newline-title');
  assert.equal(discovered.length, 1, 'the second, identical block is recognized as already-captured');
  // The store bounds every title it accepts (work-item-title-contract D5), so
  // the stored record holds the bounded prefix rather than the whole crafted
  // string. The bound lands before the crafted newline, which means the forged
  // suffix cannot reach the stored title either — the same property this test
  // already asserts for the log line.
  assert.equal(
    discovered[0].title,
    `${'A'.repeat(MAX_TITLE_LENGTH - 1)}…`,
    'the stored title is bounded at the write door, with a trailing ellipsis marking the cut',
  );
  assert.ok(!discovered[0].title.includes('FORGED'), 'the bounded title never reaches the forged suffix');
  assert.equal(discovered[0].title.split('\n').length, 1, 'the stored title carries no embedded newline');

  const skipLines = lines.filter((line) => line.includes('already captured'));
  assert.equal(skipLines.length, 1, 'exactly one skip log line, not forged into extra lines');
  assert.equal(skipLines[0].split('\n').length, 1, 'the log line itself contains no embedded newline');
  assert.ok(
    skipLines[0].includes(`("${'A'.repeat(120)}…")`),
    'the logged title is clamped to the fixed length, with an ellipsis marker',
  );
  assert.ok(!skipLines[0].includes('FORGED'), 'the clamped log line never reaches the forged suffix');
});

/** A worker that emits a discovery block, then hangs past the timeout — so its
 * output reaches the runner on the DispatchError(err.stdout) path, never
 * worker.stdout. Proves the terminal-outcome capture covers BOTH sources. */
function writeHangingDiscoveringExecutor(scriptDir, body) {
  const scriptPath = path.join(scriptDir, 'hanging-discovering-executor.mjs');
  fs.writeFileSync(
    scriptPath,
    `
process.stdout.write(${JSON.stringify('```fgos-discovered\n' + body + '\n```\n')});
await new Promise(() => {}); // hang until SIGTERM (timeout)
`,
  );
  return scriptPath;
}

test('wgi-8: even a TIMED-OUT worker (output on the err.stdout path) has its fgos-discovered report captured exactly once at the terminal outcome, no duplicate across the retry', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir } = setup();
  seedItem(dir, { id: 'item-slow' });
  const body = JSON.stringify({ title: 'Investigate the slow path' });
  const scriptPath = writeHangingDiscoveringExecutor(scriptDir, body);
  const config = {
    executor: { providerModel: 'node', allowCrossProvider: true, command: process.execPath, args: [scriptPath, '{prompt}'] },
    modelPolicies: { node: { nano: 'haiku', standard: 'sonnet', frontier: 'opus' }, claude: { nano: 'haiku', standard: 'sonnet', frontier: 'opus' } },
    timeoutMs: 400,
  };

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.notEqual(result.dispatched[0].outcome, 'awaiting-approval', 'the item itself times out — it never proposes');
  const discovered = Object.values(listWork(dir).work).filter((w) => w.discoveredFrom === 'item-slow');
  assert.equal(discovered.length, 1, 'the err.stdout (timeout) report is captured once, never duplicated across retries');
  assert.equal(discovered[0].title, 'Investigate the slow path');
});

test('resolveRepoRoot: a git repo with zero commits throws category "validation" naming the cause and the fix', () => {
  const repoRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-loop-test-headless-'));
  execFileSync('git', ['init', '-q', '-b', 'main'], { cwd: repoRoot });

  assert.throws(
    () => resolveRepoRoot(repoRoot),
    (err) => {
      assert.equal(err.category, 'validation');
      assert.match(err.message, /HEAD does not resolve/);
      assert.match(err.message, /git commit/);
      return true;
    },
  );
});

test('resolveRepoRoot: a git repo with at least one commit still returns the repo root string unchanged', () => {
  const repoRoot = initTempRepo();

  assert.equal(resolveRepoRoot(repoRoot), fs.realpathSync(repoRoot));
});


// --- runWatch (D7/D8/D9): the persistent --watch loop mode -----------------
// Level-triggered ("did the last cycle commit anything?") instead of an
// EventEmitter listener -- see decision d3445024 (loop.mjs's own runWatch
// doc comment) for why the listener shape was rejected in validation.

test('runWatch: a cycle that committed is followed by an immediate next cycle; a cycle that committed nothing is followed by a next cycle only after roughly pollFallbackMs', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-watch-timing' });
  const config = configFor(writeCommittingExecutor(scriptDir, counterFile));
  // Large enough that a cycle which does real git work under load still finishes inside it.
  const pollFallbackMs = 3000;
  const timestamps = [];
  const controller = new AbortController();

  await runWatch({
    repoRoot,
    dir,
    config,
    worktreeDir,
    pollFallbackMs,
    signal: controller.signal,
    log: noLog,
    onCycle: () => {
      timestamps.push(Date.now());
      if (timestamps.length >= 3) controller.abort();
    },
  });

  assert.equal(timestamps.length, 3, 'collected exactly 3 cycles before aborting');
  // cycle 1 dispatches+proposes the seeded item (commits) -> cycle 2 starts
  // immediately, with no artificial wait; cycle 2 itself is a cheap idle poll
  // (the item is already proposed, nothing left to dispatch), so this gap is
  // dominated by cycle 2's own tiny duration, not by pollFallbackMs.
  const immediateGap = timestamps[1] - timestamps[0];
  // cycle 2 committed nothing (idle) -> runWatch waits ~pollFallbackMs before
  // cycle 3 starts.
  const waitedGap = timestamps[2] - timestamps[1];
  assert.ok(immediateGap < pollFallbackMs, `expected the post-commit gap (${immediateGap}ms) to stay under pollFallbackMs (${pollFallbackMs}ms)`);
  assert.ok(waitedGap >= pollFallbackMs - 20, `expected the post-idle gap (${waitedGap}ms) to be roughly pollFallbackMs (${pollFallbackMs}ms)`);
  assert.ok(waitedGap > immediateGap, 'the waited (idle) gap is clearly larger than the immediate (committed) gap');
});

test('runWatch seals what is due on every poll without waiting for the stop, and seals everything when it stops', async () => {
  const { repoRoot, dir, worktreeDir } = setup();
  const openAgeSec = leaveOpenWorkEvent(repoRoot);
  assert.ok(openAgeSec() >= 3599, 'the event is open before the loop starts');
  const controller = new AbortController();
  let ageAfterFirstCycle;
  await runWatch({
    repoRoot, dir, worktreeDir, signal: controller.signal, log: noLog,
    onCycle: () => { ageAfterFirstCycle = openAgeSec(); controller.abort(); },
  });
  assert.ok(ageAfterFirstCycle < 60, 'an event older than the interval is sealed by the poll, before the stop');
  const fresh = leaveOpenWorkEvent(repoRoot, { ageSec: 30 });
  await runWatch({ repoRoot, dir, worktreeDir, signal: AbortSignal.abort(), log: noLog });
  assert.equal(fresh(), 0, 'stopping the loop seals what a poll leaves because it is young');
});

test('runWatch stops promptly when its AbortSignal aborts mid-wait, and resolves cleanly without throwing', async () => {
  const { repoRoot, dir, worktreeDir } = setup(); // empty frontier -- idle every cycle
  // Aborting at 30ms must end the wait, not let it run to the fallback; the fallback is long
  // enough that the first cycle's own work under load cannot be mistaken for it.
  const pollFallbackMs = 60_000;
  const controller = new AbortController();
  setTimeout(() => controller.abort(), 30);

  const started = Date.now();
  await runWatch({ repoRoot, dir, worktreeDir, pollFallbackMs, signal: controller.signal, log: noLog });
  const elapsed = Date.now() - started;

  assert.ok(elapsed < pollFallbackMs / 2, `expected runWatch to resolve promptly on abort (took ${elapsed}ms, pollFallbackMs was ${pollFallbackMs}ms)`);
});

test('runWatch threads the SAME breaker instance into every cycle: misses accumulate ACROSS cycles past what one dispatch alone could reach (cross-cycle sharing)', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-watch-breaker' });
  // commits junk.txt, but verify demands output.txt -> every attempt misses.
  const config = configFor(writeCommittingExecutor(scriptDir, counterFile, 'junk.txt'));
  const breaker = createMissBreaker(); // default threshold, BREAKER_MISSES = 3
  const results = [];
  const controller = new AbortController();

  await runWatch({
    repoRoot,
    dir,
    config,
    worktreeDir,
    breaker,
    pollFallbackMs: 5,
    signal: controller.signal,
    log: noLog,
    onCycle: (result) => {
      results.push(result);
      if (results.length === 1) {
        // cycle 1's own retry cap (2 attempts) cannot reach the default
        // threshold (3) on its own -- resume the item so a SECOND cycle
        // dispatches it again, against the SAME breaker instance.
        assert.equal(breaker.consecutiveMissesFor('item-watch-breaker'), 2, "one dispatch alone never reaches the default threshold");
        moveWork(dir, { id: 'item-watch-breaker', to: 'todo', expectedStatus: 'blocked', role: 'human', reason: 'test-resume' });
      } else {
        controller.abort();
      }
    },
  });

  assert.equal(results.length, 2);
  assert.equal(results[0].dispatched[0].outcome, 'parked');
  assert.equal(results[0].dispatched[0].attempts, 2);
  // cycle 2's FIRST attempt alone pushes the SAME breaker's streak from 2 to
  // 3, tripping it immediately (attempts: 1, retry vetoed) -- reachable only
  // because the breaker persisted across cycles.
  assert.equal(results[1].dispatched[0].outcome, 'halted');
  assert.equal(results[1].dispatched[0].reason, 'breaker-tripped');
  assert.equal(results[1].dispatched[0].attempts, 1);
  assert.equal(breaker.consecutiveMissesFor('item-watch-breaker'), 3);
});

test('runWatch catches a runOnce throw, reports it via onCycle with outcome "error", and keeps looping instead of terminating', async () => {
  const { repoRoot, dir, worktreeDir } = setup(); // empty frontier -- reaches the idle log call every cycle
  // Throw on the first idle line only. Earlier log calls in a cycle are machine-dependent (a
  // startup reap logs when other processes left orphaned resources behind, and a throw there is
  // swallowed by the reap's own catch), so "the first log call" is not always the idle one.
  let thrown = false;
  const flakyLog = (message) => {
    if (!thrown && /frontier empty/.test(message)) {
      thrown = true;
      throw new Error('injected-log-throw');
    }
  };
  const results = [];
  const controller = new AbortController();

  await runWatch({
    repoRoot,
    dir,
    worktreeDir,
    pollFallbackMs: 5,
    signal: controller.signal,
    log: flakyLog,
    onCycle: (result) => {
      results.push(result);
      if (results.length >= 3) controller.abort();
    },
  });

  assert.equal(results.length, 3, 'the injected throw did not end the watch loop early');
  assert.equal(results[0].outcome, 'error');
  assert.match(results[0].error.message, /injected-log-throw/);
  // the loop kept going and ran at least 2 more cycles successfully
  assert.equal(results[1].outcome, 'idle');
  assert.equal(results[2].outcome, 'idle');
});

