import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { addWork, moveWork, listWork, readRawEvents, readyWork } from '../../src/state/store.mjs';
import { appendWorkEvent } from '../helpers/work-event-fixture.mjs';
import { createWorktree, createBranchRef, branchNameFor } from '../../src/runner/worktree.mjs';
import { resolveDiscovery } from '../../src/intake/discovery.mjs';
import { runOnce, noLog, seedItem, writeCommittingExecutor, writeRendezvousExecutor, configFor, branchExists, countRuns, plantCommit, fileAtRef, setup } from './loop/loop-fixture.helper.mjs';

// --- happy path: --once runs the full circle -----------------------------

test('runOnce full circle: todo -> doing -> worker commit -> goal-check pass -> awaiting-approval, branch kept, worktree gone, runner is the only .fgos writer and stamps role "runner" on every move it writes', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-happy' });
  const config = configFor(writeCommittingExecutor(scriptDir, counterFile));

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.outcome, 'drained');
  assert.equal(result.exitCode, 0);
  assert.equal(result.dispatched.length, 1);
  assert.equal(result.dispatched[0].outcome, 'awaiting-approval');
  assert.equal(result.dispatched[0].id, 'item-happy');
  assert.equal(result.dispatched[0].branch, 'fgw/item-happy');
  assert.equal(listWork(dir).work['item-happy'].status, 'awaiting-approval');
  assert.equal(branchExists(repoRoot, 'fgw/item-happy'), true);
  const log = execFileSync('git', ['log', '--oneline', 'fgw/item-happy'], { cwd: repoRoot, encoding: 'utf8' });
  // the worker only wrote the file; the runner committed it inside the Unit
  // run, as one commit named after the goal (the worker wrote no claim)
  assert.equal(result.dispatched[0].attempts, 1);
  assert.equal(
    execFileSync('git', ['log', '--format=%s', 'HEAD..fgw/item-happy'], { cwd: repoRoot, encoding: 'utf8' }).trim(),
    'chore(work-item-happy-executing): Produce the output file (kind: feature)',
    'the Unit run commits under the Unit id; a worker that wrote no claim is named after its goal',
  );
  // worktree torn down, branch survives (D4 proposal artifact)
  assert.deepEqual(fs.readdirSync(worktreeDir), []);
  // one door: the log carries exactly the runner's writes — the worker
  // never touched .fgos/ (add + claim (no durable write) + predicted +
  // executor-dispatch audit (D8, tsk-62v) + settle + actual, nothing
  // else). tsk-40m (docs/platform/proposals/doing-coordination-redesign.md):
  // settleClaim writes an enriched work.attempt then transitions the item
  // DIRECTLY from its preClaimStatus to finalStatus — no durable
  // intermediate work.move(->doing) leg. `work.handoff:reviewer` is not a
  // second writer — it is `moveWork`'s own D18 side effect, fired
  // synchronously inside the SAME settle call the runner already made
  // (`coding`'s default domain declares a `roleGraph`), never a write the
  // worker or a second door performed.
  const events = readRawEvents(dir);
  assert.deepEqual(
    events.map((e) => (e.type === 'work.outcome' ? `work.outcome:${e.payload.predicted ? 'predicted' : 'actual'}` : `${e.type}:${e.payload.to ?? 'add'}`)),
    ['work.add:add', 'work.outcome:predicted', 'executor.dispatch:add', 'work.attempt:awaiting-approval', 'work.move:awaiting-approval', 'work.handoff:reviewer', 'work.outcome:actual'],
  );
  // settlement role attribution (phase-3-compound-learning-5, S3-closeout):
  // the runner is never a human/session. Claim time writes no durable
  // work.move, so both carriers of the runner's identity are the settle's:
  // its work.move.role and its paired work.attempt.actor.
  for (const move of events.filter((e) => e.type === 'work.move')) assert.equal(move.payload.role, 'runner');
  for (const attempt of events.filter((e) => e.type === 'work.attempt')) assert.equal(attempt.payload.actor, 'runner');
  // predicted is written right at claim time, before dispatch ever runs
  const predictedEvent = events.find((e) => e.type === 'work.outcome' && e.payload.predicted);
  assert.deepEqual(predictedEvent.payload.predicted, { size: 'standard', deps: 0, priorVisits: 0 });
  // actual is written on the pass terminal, sourced from the runner's own
  // goal-check/branchFacts — never the worker's status/signal
  const actualEvent = events.find((e) => e.type === 'work.outcome' && e.payload.actual);
  assert.equal(actualEvent.payload.actual.outcome, 'awaiting-approval');
  assert.equal(actualEvent.payload.actual.passed, true);
  assert.equal(actualEvent.payload.actual.aheadCount, 1);
});

// --- executor-aware dispatch announce/audit (D8, tsk-62v) ---------------

test('runOnce logs the "<executorId> — <provider> — <model>" announce line and appends a matching executor.dispatch audit event', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-announce' });
  const config = configFor(writeCommittingExecutor(scriptDir, counterFile));
  const logs = [];

  await runOnce({ repoRoot, config, worktreeDir, log: (msg) => logs.push(msg) });

  assert.ok(
    logs.includes(`fgos-runner: fgos-coding-implement — ${process.execPath} — sonnet`),
    `expected an announce line in: ${JSON.stringify(logs)}`,
  );
  const events = readRawEvents(dir);
  const auditEvent = events.find((e) => e.type === 'executor.dispatch');
  assert.ok(auditEvent, 'expected a executor.dispatch event in the log');
  // baseCommit/headRef (tsk-4hl): asserted by shape, not exact value -- both
  // are real per-run git reads (a fresh worktree's own HEAD/branch), so a
  // literal SHA/branch string would be non-deterministic across runs. This
  // still pins the property that actually matters: a real 40-hex commit and
  // the item's own dispatch branch, proving attestRoot: cwd reached the
  // production spawnWorker path end-to-end, not just the dispatch.mjs unit
  // tests (found missing by independent review after tsk-4hl merged --
  // this whole test file was outside that item's own verify scope).
  const { baseCommit, headRef, unitRunId, ...rest } = auditEvent.payload;
  assert.match(unitRunId, /^unit-run-/, 'the event names the Unit run that carried this dispatch');
  assert.ok(fs.existsSync(path.join(dir, 'assignments', unitRunId, 'unit.json')), 'and that run exists');
  assert.deepEqual(rest, {
    id: 'item-announce',
    executorId: 'fgos-coding-implement',
    provider: process.execPath,
    // command (tsk-33w D9): equal to provider here because this fixture's
    // config never overrides either -- both fall back to the same resolved
    // executor.command. The differing-value case (provider a declared
    // label, command the real spawned executable) is proven separately
    // below.
    command: process.execPath,
    model: 'sonnet',
    // governance (self-review finding, 2026-08-25): computed by
    // resolveExecutorConfig for the executor bind chose. A Unit binds only
    // registered executors (the fixture registers the global executor under
    // the step's id), so the family is the registered executor's own
    // (`node`, from its command) where the retired global-executor path
    // reported the raw command. Still cross-provider with defaults applied.
    governance: {
      providerFamily: 'node',
      egress: { kind: 'cross-provider', target: process.execPath, content: 'repo-content' },
    },
  });
  assert.match(baseCommit, /^[0-9a-f]{40}$/, 'baseCommit must be a real commit sha, not null/undefined');
  assert.equal(headRef, 'fgw/item-announce', 'headRef must be this item\'s own dispatch branch, not the main checkout\'s');
  // the audit entry is unknown to the FSM view — never breaks replay/state.json
  assert.equal(listWork(dir).work['item-announce'].status, 'awaiting-approval');
});

test('runOnce\'s executor.dispatch audit event records the REAL spawned command even when a executor declares a different provider label (tsk-33w D9: the audit must not lie when the two diverge)', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-command-mismatch' });
  const scriptPath = writeCommittingExecutor(scriptDir, counterFile);
  // fgos-coding-implement is the executing-stage executorId a plain coding
  // work item resolves to (dispatch.mjs's executorIdForWork) -- overriding
  // it here is what makes byExecutor win over the global executor below.
  const config = {
    executor: { command: process.execPath, args: [scriptPath, '{prompt}', '--model', '{model}'] },
    executors: {
      'fgos-coding-implement': {
        kind: 'agent',
        command: process.execPath,
        args: [scriptPath, '{prompt}', '--model', '{model}'],
        allowCrossProvider: true,
        // a declared label that is NOT the real command -- exactly the
        // shape the item's own description warns about: a session reading
        // only `provider` back from the audit log would wrongly conclude
        // "claude" ran, when the real spawned command is `process.execPath`.
        provider: 'claude',
      },
    },
    modelPolicies: { claude: { nano: 'haiku', standard: 'sonnet', frontier: 'opus' }, node: { nano: 'haiku', standard: 'sonnet', frontier: 'opus' } },
    timeoutMs: 30000,
  };

  await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  const events = readRawEvents(dir);
  const auditEvent = events.find((e) => e.type === 'executor.dispatch');
  assert.ok(auditEvent, 'expected a executor.dispatch event in the log');
  assert.equal(auditEvent.payload.provider, 'claude', 'provider stays the declared label');
  assert.equal(auditEvent.payload.command, process.execPath, 'command must be the REAL spawned executable, not the label');
  assert.notEqual(auditEvent.payload.command, auditEvent.payload.provider, 'this is precisely the divergence the item exists to close');
});

// (tsk-40m docs/platform/proposals/doing-coordination-redesign.md: settleClaim no
// longer writes a durable work.move(->doing) at claim time — the claim
// itself is a runtime-only claim file, and the "runner did this" signal at
// claim time now rides the settle's own work.attempt.actor field instead.)

// tsk-1x3 D1/D9/D16 (docs/history/fanout-and-delegation-rubric/CONTEXT.md):
// the clarify/decompose sweeps' own judge subprocess is retired — a
// role='runner' call on either stage now safely no-ops instead of
// consulting a scripted judge, so `writeClearDiscoveryExecutor`'s
// discovery/chia-việc prompt-answering branches (above `writeCommittingExecutor`'s
// plain worker-dispatch shape) have nothing left to answer. The three tests
// below that used to configure it now drive clarify/decompose via the
// readLockedContext/tiny-mode TRUST SIGNAL instead (unaffected by D16 — the
// one remaining way a `role: 'runner'` sweep can still legitimately advance
// an item past clarify/decompose without a live caller): a real committed
// CONTEXT.md (discovery's skip) plus a plan.md declaring `mode: tiny`
// (decompose's own skip-and-advance) reproduces the exact same
// "clarify+decompose chain to executing in one runOnce pass" shape these
// tests always proved, just via the mechanism that is still real.

/** Plants a real, committed-shaped CONTEXT.md (+ plan.md when `mode` is
 * given) directly under `repoRoot/docsRef` — no git commit needed here,
 * since `resolveContentRoot`'s own stateRoot fallback branch finds it by
 * construction (`dir` is always `repoRoot/.fgos` in this file's `setup()`,
 * so stateRoot and this content live under the same repoRoot). */
function mkLockedContextFixture(repoRoot, docsRef, { mode } = {}) {
  const featureDir = path.join(repoRoot, docsRef);
  fs.mkdirSync(featureDir, { recursive: true });
  fs.writeFileSync(path.join(featureDir, 'CONTEXT.md'), '# CONTEXT\n\nD1: locked.\n');
  if (mode) {
    fs.writeFileSync(path.join(featureDir, 'plan.md'), `# plan\n\nmode = **${mode}**.\n`);
  }
}

// tsk-5mj D1/D6/D7 finding (docs/history/fanout-and-delegation-rubric/
// CONTEXT.md): this item's own verify (`! rg -q "resolveDiscovery"
// src/runner/loop.mjs`) required removing the runner's OWN clarify-stage
// sweep entirely (it replaced with the new DISCOVERY DISPATCH, a different
// stage) — not just the tsk-1x3 D16 no-op path, the readLockedContext
// trust-signal skip too, since that skip only ever fired THROUGH a
// `resolveDiscovery` call, and loop.mjs no longer makes one at all for
// stage `clarify`. A real, structural consequence, stated plainly: a
// clarify-stage item with a real committed CONTEXT.md is no longer
// auto-advanced by any runner sweep — only an explicit `fgos discover
// --verdict ...` call (role `'session'`) can move it now, same as an item
// with no trust signal at all. The clarify-pass settlement's `role` field
// can therefore only ever read `'session'` today; no live path produces
// `role: 'runner'` on it anymore. This test now advances the item past
// clarify itself (mirroring the one live way left) before proving what IS
// still real: the decompose sweep + dispatch chain the same runOnce pass.
test('runOnce: an item already advanced to planning (via an explicit prior discover call, the only live path left post-tsk-5mj) still gets swept to executing and dispatched in the SAME runOnce pass; the clarify-pass settlement recorded at that prior call reads role "session"', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  const docsRef = 'docs/history/item-clarify';
  mkLockedContextFixture(repoRoot, docsRef, { mode: 'tiny' });
  seedItem(dir, { id: 'item-clarify', workflowStep: 'discovery', verify: 'test -f output.txt', docsRef });
  // tsk-qod D1/D2: `clarify` is retired entirely -- a fresh item now starts
  // at `discovery` (`stages[0]`) directly. tsk-30v D2/D6: a clear verdict at
  // discovery now skips exploring and lands on planning directly in ONE
  // explicit discover call (previously two hops walked
  // discovery->exploring->planning).
  resolveDiscovery(dir, 'item-clarify', {}, 'session', { clear: true, verify: 'test -f output.txt' });
  const config = configFor(writeCommittingExecutor(scriptDir, counterFile));

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.outcome, 'drained', 'the decompose sweep clears the item before the frontier dispatches it in the same pass');
  assert.equal(result.dispatched[0].outcome, 'awaiting-approval');
  assert.equal(result.dispatched[0].id, 'item-clarify');
  const view = listWork(dir);
  assert.equal(view.work['item-clarify'].workflowStep, 'executing');
  assert.equal(view.settlements['item-clarify'].length, 1);
  assert.equal(view.settlements['item-clarify'][0].kind, 'clarify-pass');
  assert.equal(view.settlements['item-clarify'][0].role, 'session');
});

// --- domain-aware sweeps (per base-workflow-model D2/D3): an unrecognized
// item.domain must never throw inside the hot loop — it folds to 'coding'
// (same clarify/decompose stage names as today) with a diagnostic log line.
// validateWork (intake) rejects an unrecognized domain by design, so the
// only realistic way this reaches the runner is data that never went
// through addWork — e.g. a future domain later dropped from the registry
// (approach.md's rollback plan). Exercised here via a raw appended event,
// bypassing addWork's validation on purpose. ---

// tsk-5mj D1/D6/D7 finding (see the test above): the clarify-stage sweep is
// gone from loop.mjs entirely, so this item is advanced past clarify with a
// direct `resolveDiscovery` call (the one live path left) before ever
// reaching `runOnce` — the domain-fold behavior this test proves still gets
// a real, live exercise from the DECOMPOSE sweep right after (unchanged
// code, `domain: 'bogus-domain'` rides along on the item unaffected by the
// stage move).
test('runOnce decompose sweep folds an unrecognized item.domain to "coding" (fail-safe), logging a warning instead of throwing', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  const docsRef = 'docs/history/item-clarify';
  mkLockedContextFixture(repoRoot, docsRef, { mode: 'tiny' });
  appendWorkEvent(dir, {
    type: 'work.add',
    payload: {
      id: 'item-clarify',
      title: 'Produce the output file',
      kind: 'feature',
      status: 'todo',
      deps: [],
      risk: 'light',
      refs: [],
      verify: 'test -f output.txt',
      workflowStep: 'discovery',
      domain: 'bogus-domain',
      docsRef,
    },
  });
  // tsk-30v D2/D6: see the earlier test's own comment -- a clear verdict at
  // discovery now lands on planning directly in one hop.
  resolveDiscovery(dir, 'item-clarify', {}, 'session', { clear: true, verify: 'test -f output.txt' });
  const config = configFor(writeCommittingExecutor(scriptDir, counterFile));
  const lines = [];
  const capture = (msg) => lines.push(msg);

  const result = await runOnce({ repoRoot, config, worktreeDir, log: capture });

  assert.equal(result.outcome, 'drained', 'the decompose sweep still clears the item despite the unrecognized domain');
  assert.equal(result.dispatched[0].id, 'item-clarify');
  assert.ok(
    lines.some((line) => /unrecognized domain "bogus-domain"/.test(line)),
    'the fold must be logged, not silent',
  );
});

// --- clarify/decompose sweeps never match on a domain with no Clarify/Divide
// stage (base-workflow-model-4): stageForStep returns undefined for the
// 'synthetic' domain's Clarify/Divide steps, and an item with no explicit
// `stage` also reads as `item.workflowStep === undefined` (D8 lazy default) — the
// pre-fix comparison (`item.workflowStep === clarifyStage`) wrongly matched
// undefined === undefined and swept the item into resolveDiscovery, which
// then threw a stage conflict (synthetic's lazily-resolved "from" stage is
// its own Execute stage, 'assembling', never 'clarify') and halted the whole
// drain-run. The fixed guard requires clarifyStage/decomposeStage to be a
// real stage name before comparing, so a synthetic-domain item is left alone
// by both sweeps and reaches the frontier (already ready, since its own
// lazy-default stage IS its Execute stage) and dispatches normally.

test('runOnce clarify+decompose sweeps never touch a synthetic-domain item with no Clarify/Divide-mapped stage — it dispatches straight through instead of being wrongly swept', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-synthetic', domain: 'synthetic', verify: 'test -f output.txt' });
  // The synthetic domain's step asks for its own capability; a Unit binds only
  // from a pool the config names, never a guessed global executor.
  const config = {
    ...configFor(writeCommittingExecutor(scriptDir, counterFile)),
    capabilities: { 'synthetic:assembling': { prefer: [{ executor: 'fgos-coding-implement' }] } },
  };

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.outcome, 'drained', 'the synthetic item must dispatch, never halt on a bogus stage conflict');
  assert.equal(result.dispatched.length, 1);
  assert.equal(result.dispatched[0].outcome, 'awaiting-approval', JSON.stringify(result));
  assert.equal(result.dispatched[0].id, 'item-synthetic');
  assert.equal(listWork(dir).work['item-synthetic'].status, 'awaiting-approval');
  // no work.discovery / work.step event was ever written — the sweeps
  // genuinely skipped it rather than happening to succeed
  const events = readRawEvents(dir);
  assert.ok(!events.some((e) => e.type === 'work.discovery' || e.type === 'work.step'));
});

test('runOnce decompose sweep still fires normally for a coding-domain item advanced to planning (no behavior change for coding)', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  const docsRef = 'docs/history/item-coding-clarify';
  mkLockedContextFixture(repoRoot, docsRef, { mode: 'tiny' });
  seedItem(dir, { id: 'item-coding-clarify', workflowStep: 'discovery', verify: 'test -f output.txt', docsRef });
  // tsk-30v D2/D6: a clear verdict at discovery now skips exploring and
  // lands on planning directly in ONE hop (previously two hops walked
  // discovery->exploring->planning).
  resolveDiscovery(dir, 'item-coding-clarify', {}, 'session', { clear: true, verify: 'test -f output.txt' });
  const config = configFor(writeCommittingExecutor(scriptDir, counterFile));

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.outcome, 'drained');
  assert.equal(result.dispatched[0].outcome, 'awaiting-approval');
  assert.equal(result.dispatched[0].id, 'item-coding-clarify');
  assert.equal(listWork(dir).work['item-coding-clarify'].workflowStep, 'executing');
});

// --- real parallelism: two independent items overlap in one runOnce -------
// (fan-out-parallel D10/D16 — the whole point of the drain-run rewrite). The
// overlap is proven CONCRETELY (interval intersection), not by a wall-clock-
// under-2x-delay proxy: two sequential delayed dispatches would pass a delay-
// only check, so only genuinely intersecting [start,end] intervals prove it.

test('real concurrency: two independent ready items dispatched in ONE runOnce run at the same moment (each worker sees the other one running) and both reach proposed with a consistent event log', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir } = setup();

  seedItem(dir, { id: 'item-a', verify: 'test -f a.txt' });
  seedItem(dir, { id: 'item-b', verify: 'test -f b.txt' });
  const config = configFor(writeRendezvousExecutor(scriptDir, worktreeDir));

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  // both items dispatched in the same drain-run, both proposed
  assert.equal(result.outcome, 'drained');
  const outcomes = new Map(result.dispatched.map((d) => [d.id, d.outcome]));
  assert.equal(outcomes.get('item-a'), 'awaiting-approval');
  assert.equal(outcomes.get('item-b'), 'awaiting-approval');

  // event-log internal consistency: the log replays cleanly and both items
  // land at proposed in the rebuilt view (the write-queue kept the concurrent
  // workers' state writes from interleaving into corruption).
  const view = listWork(dir);
  assert.equal(view.work['item-a'].status, 'awaiting-approval');
  assert.equal(view.work['item-b'].status, 'awaiting-approval');

  // CONCRETE overlap proof: each worker saw the OTHER one's running mark while
  // it was itself still running — impossible under sequential dispatch, where
  // b would not start until a's worker had fully finished.
  const peerSeen = (id) => /peer-running=(\S+)/.exec(fs.readFileSync(path.join(dir, 'logs', `${id}.log`), 'utf8'))?.[1];
  assert.equal(peerSeen('item-a'), 'b.txt', 'item-a ran while item-b was running');
  assert.equal(peerSeen('item-b'), 'a.txt', 'item-b ran while item-a was running');
});

// --- bounded drain-run: cap + refill + terminate (D10/D15) ----------------

test('bounded drain-run: three independent ready items under maxRoots=2 dispatch across two waves (refill) — all reach proposed, then the run terminates', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'root-1' });
  seedItem(dir, { id: 'root-2' });
  seedItem(dir, { id: 'root-3' });
  const config = { ...configFor(writeCommittingExecutor(scriptDir, counterFile)), parallel: { maxRoots: 2, maxLeavesPerRoot: 1 } };

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.outcome, 'drained');
  assert.equal(result.dispatched.length, 3, 'the cap dispatched 2 then refilled the 3rd — all three, none dropped');
  for (const id of ['root-1', 'root-2', 'root-3']) {
    assert.equal(listWork(dir).work[id].status, 'awaiting-approval');
  }
  assert.equal(countRuns(counterFile), 3); // three real worker dispatches
  assert.deepEqual(readyWork(dir), [], 'the drain terminated with the frontier empty (D15), it did not spin');
});

// --- two-tier cap + root-affinity: leaves of one root share an owner ------

test('two-tier cap: a root with three ready leaves dispatches maxLeavesPerRoot per wave, refills the rest, all leaves reach proposed under one shared root owner', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'the-root', verify: 'test -f root.txt' });
  seedItem(dir, { id: 'leaf-1', parent: 'the-root' });
  seedItem(dir, { id: 'leaf-2', parent: 'the-root' });
  seedItem(dir, { id: 'leaf-3', parent: 'the-root' });
  const config = { ...configFor(writeCommittingExecutor(scriptDir, counterFile)), parallel: { maxRoots: 4, maxLeavesPerRoot: 2 } };

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.outcome, 'drained');
  assert.equal(result.dispatched.length, 3, 'all three leaves of the one root dispatched (2 in wave 1, 1 refilled)');
  for (const id of ['leaf-1', 'leaf-2', 'leaf-3']) {
    assert.equal(listWork(dir).work[id].status, 'awaiting-approval');
  }
  // the root itself never dispatched — its descendants are only proposed (not
  // done), so the lineage filter keeps it off the frontier this whole run.
  assert.equal(listWork(dir).work['the-root'].status, 'todo');
  assert.equal(countRuns(counterFile), 3);
});

// An idle run says why: with nothing on the frontier the reason is `frontier-empty`.
test('an idle run with nothing on the frontier reports frontier-empty', async () => {
  const quiet = setup();
  const quietResult = await runOnce({
    repoRoot: quiet.repoRoot,
    config: configFor(writeCommittingExecutor(quiet.scriptDir, quiet.counterFile)),
    worktreeDir: quiet.worktreeDir,
    log: noLog,
  });

  assert.equal(quietResult.outcome, 'idle');
  assert.equal(quietResult.reason, 'frontier-empty', 'genuinely nothing to do');
});

// --- D3 branch targeting: leaf fork-from-root-tip, root branch-reuse ------

test('cell fan-out-parallel-9: a leaf whose root branch already carries a planted commit forks its own worktree from that root tip, not from main', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'the-root', verify: 'test -f root.txt' });
  seedItem(dir, { id: 'leaf-1', parent: 'the-root', verify: 'test -f leaf.txt' });

  // Synthesize a root branch tip that differs from main: ensure fgw/the-root
  // exists (ref-only, from main), then plant a real commit on it — mirrors
  // "an earlier sibling leaf already merged into fgw/the-root", without the
  // (still deferred) approve-side merge mechanism.
  createBranchRef(repoRoot, 'the-root', { baseRef: 'main' });
  plantCommit(repoRoot, worktreeDir, 'the-root', 'root-marker.txt', 'planted on the root branch\n');
  assert.equal(fileAtRef(repoRoot, 'main', 'root-marker.txt'), false, 'main itself never got the planted commit');

  const result = await runOnce({ repoRoot, config: configFor(writeCommittingExecutor(scriptDir, counterFile, 'leaf.txt')), worktreeDir, log: noLog });

  assert.equal(result.outcome, 'drained');
  const leafDispatch = result.dispatched.find((entry) => entry.id === 'leaf-1');
  assert.equal(leafDispatch?.outcome, 'awaiting-approval');
  assert.equal(listWork(dir).work['leaf-1'].status, 'awaiting-approval');

  // The leaf's OWN branch carries the root's planted content — proof it
  // forked from fgw/the-root's tip (D3 "leaf fork-from-tip-of-parent"), not
  // from main, which never had root-marker.txt.
  assert.equal(fileAtRef(repoRoot, branchNameFor('leaf-1'), 'root-marker.txt'), true, 'leaf branch forked from the root branch tip, carries its planted file');
  assert.equal(fileAtRef(repoRoot, branchNameFor('leaf-1'), 'leaf.txt'), true, 'leaf branch also carries its own worker commit');
});

test('cell fan-out-parallel-9: a root-less item is unaffected (byte-for-byte regression) — its worktree still forks fresh from main, exactly as before this cell', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'standalone', verify: 'test -f output.txt' });

  const result = await runOnce({ repoRoot, config: configFor(writeCommittingExecutor(scriptDir, counterFile)), worktreeDir, log: noLog });

  assert.equal(result.outcome, 'drained');
  assert.equal(listWork(dir).work.standalone.status, 'awaiting-approval');
  assert.equal(branchExists(repoRoot, 'fgw/standalone'), true);
  const mergeBase = execFileSync('git', ['merge-base', 'main', 'fgw/standalone'], { cwd: repoRoot, encoding: 'utf8' }).trim();
  const mainTip = execFileSync('git', ['rev-parse', 'main'], { cwd: repoRoot, encoding: 'utf8' }).trim();
  assert.equal(mergeBase, mainTip, 'a parent-less item still forks fresh from main, same as pre-fan-out-parallel-9 behavior');
});

test('cell fan-out-parallel-9: a root whose own branch already carries a planted commit (simulating an earlier merged leaf) reuses it via the existing branch-reuse path — proves the mechanism, not a real leaf-to-root merge', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'the-root2', verify: 'test -f root2.txt' });

  // Simulate "an earlier leaf already merged into fgw/the-root2" — plant a
  // commit directly on the root's own branch before it is ever dispatched.
  plantCommit(repoRoot, worktreeDir, 'the-root2', 'child-merged.txt', 'from an earlier merged leaf\n');

  const result = await runOnce({ repoRoot, config: configFor(writeCommittingExecutor(scriptDir, counterFile, 'root2.txt')), worktreeDir, log: noLog });

  assert.equal(result.outcome, 'drained');
  assert.equal(result.dispatched[0].outcome, 'awaiting-approval');
  assert.equal(listWork(dir).work['the-root2'].status, 'awaiting-approval');

  // Both the planted (pre-existing) content and the fresh worker commit are
  // on the SAME branch — createWorktree's branch-reuse path (opts.baseRef
  // ignored) forked the dispatch worktree from the branch's own tip, never
  // discarding what was already there.
  assert.equal(fileAtRef(repoRoot, 'fgw/the-root2', 'child-merged.txt'), true, 'the pre-existing planted commit survived (branch reused, not recreated)');
  assert.equal(fileAtRef(repoRoot, 'fgw/the-root2', 'root2.txt'), true, 'the worker\'s own commit landed on the same, reused branch');
});

