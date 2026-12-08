import '../../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync, spawnSync } from 'node:child_process';
import { moveWork, listWork, readRawEvents } from '../../../src/state/store.mjs';
import { acquireClaim } from '../../../src/state/runtime-coordination.mjs';
import { createWorktree, removeWorktree } from '../../../src/runner/worktree.mjs';
import { confinedRunnerConfig } from '../loop-worker-fixture.helper.mjs';
import { writeProjectConfig } from '../../helpers/config-fixture.mjs';
import { runOnce, noLog, initTempRepo, seedItem, writeCommittingExecutor, writeHoldingExecutor, raceWhileWorkerHolds, DUMMY_CONFIG, configFor, branchExists, countRuns, setup } from './loop-fixture.helper.mjs';

// --- startup reap: stale doing + orphan branches --------------------------

test('startup reap: a crashed run\'s doing item with a committed, verify-passing branch is completed to proposed before the frontier runs', async () => {
  const { repoRoot, dir, worktreeDir } = setup();
  const item = seedItem(dir, { id: 'item-crashed' });
  // simulate the crashed run: claim, do the work on the branch, crash
  // before writing proposed (worktree torn down, branch left behind)
  acquireClaim(dir, { id: item.id, actor: 'runner', preClaimStatus: 'todo' });
  const wt = createWorktree(repoRoot, item.id, { worktreeDir });
  fs.writeFileSync(path.join(wt.path, 'output.txt'), 'done before crash\n');
  execFileSync('git', ['add', 'output.txt'], { cwd: wt.path });
  execFileSync('git', ['commit', '-q', '-m', 'worker: output.txt'], { cwd: wt.path });
  removeWorktree(repoRoot, wt.path);
  // an executor that would blow up if the runner wrongly re-dispatched
  const config = DUMMY_CONFIG;

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.deepEqual(result.reap.resolutions, [{ id: 'item-crashed', to: 'awaiting-approval', reason: null }]);
  assert.equal(listWork(dir).work['item-crashed'].status, 'awaiting-approval');
  assert.equal(result.outcome, 'idle'); // frontier was empty after the reap
  assert.deepEqual(fs.readdirSync(worktreeDir), []);
});

test('startup reap reclaims an orphaned checkout left behind by a genuine crash (worktree teardown never ran) instead of dying raw', async () => {
  const { repoRoot, dir, worktreeDir } = setup();
  const item = seedItem(dir, { id: 'item-orphaned-crash' });
  // simulate a genuine process kill: claim, commit on the branch, but never
  // call removeWorktree -- the runner died before its own `finally` ran, so
  // fgw/item-orphaned-crash is still checked out at wt.path when reap starts
  // and its own throwaway goal-check worktree would otherwise collide with it.
  acquireClaim(dir, { id: item.id, actor: 'runner', preClaimStatus: 'todo' });
  const wt = createWorktree(repoRoot, item.id, { worktreeDir });
  fs.writeFileSync(path.join(wt.path, 'output.txt'), 'done before crash\n');
  execFileSync('git', ['add', 'output.txt'], { cwd: wt.path });
  execFileSync('git', ['commit', '-q', '-m', 'worker: output.txt'], { cwd: wt.path });
  const config = DUMMY_CONFIG;

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.deepEqual(result.reap.resolutions, [{ id: 'item-orphaned-crash', to: 'awaiting-approval', reason: null }]);
  assert.equal(listWork(dir).work['item-orphaned-crash'].status, 'awaiting-approval');
  assert.equal(result.outcome, 'idle');
  // the orphaned checkout is reclaimed, not leaked
  assert.equal(fs.existsSync(wt.path), false);
});

test('startup reap: a doing item with nothing on its branch is reclaimed to blocked (runner-crash-reclaim)', async () => {
  const { repoRoot, dir, worktreeDir } = setup();
  seedItem(dir, { id: 'item-vanished' });
  acquireClaim(dir, { id: 'item-vanished', actor: 'runner', preClaimStatus: 'todo' });
  const config = DUMMY_CONFIG;

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.deepEqual(result.reap.resolutions, [
    { id: 'item-vanished', to: 'blocked', reason: 'runner-crash-reclaim' },
  ]);
  assert.equal(listWork(dir).work['item-vanished'].status, 'blocked');
  assert.equal(result.outcome, 'idle');
});

// --- startup reap never reclaims a pull-door (human/session) claim --------
// (stage-decompose S2-pull D1/cell action (4)): a person holds `doing`
// indefinitely — only a runner's own crashed claim is ever reaped.

test('startup reap SKIPS a doing item claimed by a human (claimRole) — never reclaimed, even with no branch/commit at all', async () => {
  const { repoRoot, dir, worktreeDir } = setup();
  const item = seedItem(dir, { id: 'item-human-held' });
  acquireClaim(dir, { id: item.id, actor: 'human', preClaimStatus: 'todo', claimRole: 'human', headAtTake: 'deadbeef' });
  const config = DUMMY_CONFIG;

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.deepEqual(result.reap.resolutions, [], 'the human-held item is never entered into the reap resolutions at all');
  assert.equal(listWork(dir).work['item-human-held'].status, 'doing', 'still held — a person is working it, no auto-reclaim');
  assert.equal(result.outcome, 'idle', 'the item stays out of the frontier too (status doing, not todo)');
});

test('startup reap SKIPS a doing item claimed by a session, but still reaps a plain runner claim in the SAME pass — selective, not a blanket disablement', async () => {
  const { repoRoot, dir, worktreeDir } = setup();
  const held = seedItem(dir, { id: 'item-session-held' });
  acquireClaim(dir, { id: held.id, actor: 'session', preClaimStatus: 'todo', claimRole: 'session', headAtTake: 'cafebabe' });
  const vanished = seedItem(dir, { id: 'item-runner-vanished' });
  acquireClaim(dir, { id: vanished.id, actor: 'runner', preClaimStatus: 'todo', claimRole: 'runner' });
  const config = DUMMY_CONFIG;

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.deepEqual(result.reap.resolutions, [
    { id: 'item-runner-vanished', to: 'blocked', reason: 'runner-crash-reclaim' },
  ]);
  assert.equal(listWork(dir).work['item-session-held'].status, 'doing', 'session claim untouched');
  assert.equal(listWork(dir).work['item-runner-vanished'].status, 'blocked', 'runner claim still reclaimed');
});

test('startup reap: empty fgw/ orphan branches are pruned, branches carrying commits are kept', async () => {
  const { repoRoot, dir, worktreeDir } = setup();
  // orphan: worktree created and torn down without a single commit
  const orphan = createWorktree(repoRoot, 'orphan-x', { worktreeDir });
  removeWorktree(repoRoot, orphan.path);
  // keeper: carries a real commit — a proposal, never auto-deleted
  const keeper = createWorktree(repoRoot, 'keeper-y', { worktreeDir });
  fs.writeFileSync(path.join(keeper.path, 'proposal.txt'), 'real work\n');
  execFileSync('git', ['add', 'proposal.txt'], { cwd: keeper.path });
  execFileSync('git', ['commit', '-q', '-m', 'worker: proposal.txt'], { cwd: keeper.path });
  removeWorktree(repoRoot, keeper.path);
  const config = DUMMY_CONFIG;

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.deepEqual(result.reap.pruned, ['fgw/orphan-x']);
  assert.deepEqual(result.reap.kept, [{ branch: 'fgw/keeper-y', aheadCount: 1 }]);
  assert.equal(branchExists(repoRoot, 'fgw/orphan-x'), false);
  assert.equal(branchExists(repoRoot, 'fgw/keeper-y'), true);
});

// tsk-577: a zero-ahead root branch must NOT be pruned while it still has a
// descendant that isn't done/wontfix yet — that descendant's own
// checkMergeStillResolves check (cleanup-harness.mjs) still needs this ref
// alive. Confirmed root cause of a real 14-item false-positive block.
test('startup reap: a zero-ahead root branch with an open (non-done/wontfix) leaf descendant is kept, not pruned (tsk-577)', async () => {
  const { repoRoot, dir, worktreeDir } = setup();
  // root-a: same shape as the existing orphan case (zero commits ahead) —
  // the only difference is it now has a leaf still relying on it.
  const rootBranch = createWorktree(repoRoot, 'root-a', { worktreeDir });
  removeWorktree(repoRoot, rootBranch.path);
  seedItem(dir, { id: 'root-a', status: 'cleanup' });
  seedItem(dir, { id: 'leaf-b', parent: 'root-a', status: 'cleanup' });

  const config = DUMMY_CONFIG;

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.deepEqual(result.reap.pruned, [], 'root-a must not be pruned — leaf-b still needs it');
  assert.deepEqual(result.reap.kept, [{ branch: 'fgw/root-a', aheadCount: 0, reason: 'descendant-still-needed' }]);
  assert.equal(branchExists(repoRoot, 'fgw/root-a'), true, 'the ref must survive this pass');
});

test('startup reap: a zero-ahead root branch whose only descendant is already done/wontfix is still pruned normally (tsk-577 regression guard)', async () => {
  const { repoRoot, dir, worktreeDir } = setup();
  const rootBranch = createWorktree(repoRoot, 'root-c', { worktreeDir });
  removeWorktree(repoRoot, rootBranch.path);
  seedItem(dir, { id: 'root-c', status: 'cleanup' });
  seedItem(dir, { id: 'leaf-d', parent: 'root-c', status: 'done' });

  const config = DUMMY_CONFIG;

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.deepEqual(result.reap.pruned, ['fgw/root-c'], 'a fully-resolved descendant must not block the existing prune behavior');
  assert.equal(branchExists(repoRoot, 'fgw/root-c'), false);
});

test('startup reap: a wontfix branch with real commits ahead and no open descendants is force-deleted', async () => {
  const { repoRoot, dir, worktreeDir } = setup();
  const wt = createWorktree(repoRoot, 'wontfix-a', { worktreeDir });
  fs.writeFileSync(path.join(wt.path, 'wontfix.txt'), 'abandoned work\n');
  execFileSync('git', ['add', 'wontfix.txt'], { cwd: wt.path });
  execFileSync('git', ['commit', '-q', '-m', 'wontfix work'], { cwd: wt.path });
  removeWorktree(repoRoot, wt.path);
  seedItem(dir, { id: 'wontfix-a', status: 'wontfix' });

  const config = DUMMY_CONFIG;

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.deepEqual(result.reap.pruned, ['fgw/wontfix-a']);
  assert.equal(branchExists(repoRoot, 'fgw/wontfix-a'), false);
});

test('startup reap: a wontfix branch with an open descendant is kept, not pruned', async () => {
  const { repoRoot, dir, worktreeDir } = setup();
  const wt = createWorktree(repoRoot, 'wontfix-root', { worktreeDir });
  fs.writeFileSync(path.join(wt.path, 'wontfix.txt'), 'abandoned work\n');
  execFileSync('git', ['add', 'wontfix.txt'], { cwd: wt.path });
  execFileSync('git', ['commit', '-q', '-m', 'wontfix work'], { cwd: wt.path });
  removeWorktree(repoRoot, wt.path);
  seedItem(dir, { id: 'wontfix-root', status: 'wontfix' });
  seedItem(dir, { id: 'child-open', parent: 'wontfix-root', status: 'doing' });

  const config = DUMMY_CONFIG;

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.deepEqual(result.reap.pruned, []);
  assert.deepEqual(result.reap.kept, [{ branch: 'fgw/wontfix-root', aheadCount: 1 }]);
  assert.equal(branchExists(repoRoot, 'fgw/wontfix-root'), true);
});

// --- CAS conflict on the runner's own write -> clean halt, exit 3 ---------

test('state-conflict: a racing write under the runner\'s claim makes its own CAS fail -> cleanup, clean halt, exit 3', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-race' });
  const config = configFor(writeHoldingExecutor(scriptDir));

  const run = runOnce({ repoRoot, config, worktreeDir, log: noLog });
  await raceWhileWorkerHolds(worktreeDir, 'item-race', async () => {
    moveWork(dir, { id: 'item-race', to: 'blocked', expectedStatus: 'todo' });
  });
  const result = await run;

  assert.equal(result.outcome, 'drained');
  assert.equal(result.exitCode, 3);
  assert.equal(result.dispatched[0].outcome, 'halted');
  assert.equal(result.dispatched[0].errorClass, 'state-conflict');
  // the racing writer's state stands — the runner never overwrote it blindly
  assert.equal(listWork(dir).work['item-race'].status, 'blocked');
  // cleanup still ran on this halt path: worktree gone, branch kept
  assert.deepEqual(fs.readdirSync(worktreeDir), []);
  assert.equal(branchExists(repoRoot, 'fgw/item-race'), true);
});

test('tsk-40m code-review finding (blocker): a claim reclaimed by a DIFFERENT actor mid-dispatch is never silently settled by the runner\'s own stale claimId -- CAS conflict, clean halt, exit 3', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-race-claim' });
  const config = configFor(writeHoldingExecutor(scriptDir));
  const { readClaim, releaseClaim } = await import('../../../src/state/runtime-coordination.mjs');

  const run = runOnce({ repoRoot, config, worktreeDir, log: noLog });
  await raceWhileWorkerHolds(worktreeDir, 'item-race-claim', async () => {
    const stale = readClaim(dir, 'item-race-claim');
    releaseClaim(dir, { id: 'item-race-claim', claimId: stale.claimId });
    acquireClaim(dir, { id: 'item-race-claim', actor: 'a-different-actor', preClaimStatus: 'todo' });
  });
  const result = await run;

  assert.equal(result.outcome, 'drained');
  assert.equal(result.exitCode, 3);
  assert.equal(result.dispatched[0].outcome, 'halted');
  assert.equal(result.dispatched[0].errorClass, 'state-conflict');
  // the reclaiming actor's claim stands untouched — the runner never settled it
  const currentClaim = readClaim(dir, 'item-race-claim');
  assert.ok(currentClaim, 'the different actor\'s claim must still be active');
  assert.equal(currentClaim.actor, 'a-different-actor');
  // cleanup still ran on this halt path: worktree gone, branch kept
  assert.deepEqual(fs.readdirSync(worktreeDir), []);
  assert.equal(branchExists(repoRoot, 'fgw/item-race-claim'), true);
});

// --- dry-run: reads only, writes nothing ----------------------------------

test('dry-run: prints the plan (tier -> model, branch) and writes no event, no branch, no worktree', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-plan' });
  const config = configFor(writeCommittingExecutor(scriptDir, counterFile));

  const result = await runOnce({ repoRoot, config, worktreeDir, dryRun: true, log: noLog });

  assert.equal(result.outcome, 'dry-run', JSON.stringify(result));
  assert.equal(result.plan.dispatch, 'item-plan');
  assert.equal(result.plan.tier, 'standard');
  assert.equal(result.plan.model, 'sonnet');
  assert.equal(result.plan.branch, 'fgw/item-plan');
  assert.equal(result.exitCode, 0);
  assert.equal(countRuns(counterFile), 0); // nothing dispatched
  assert.equal(readRawEvents(dir).length, 1); // only the seeding work.add
  assert.equal(listWork(dir).work['item-plan'].status, 'todo');
  assert.equal(branchExists(repoRoot, 'fgw/item-plan'), false);
  assert.deepEqual(fs.readdirSync(worktreeDir), []);
});

// --- the binary: repo root from cwd, categorized exit ----------------------

test('bin/fgos-runner.mjs run from a SUBDIRECTORY of another repo operates on that repo (root from cwd, never __dirname)', () => {
  const { repoRoot, dir, scriptDir, counterFile } = setup();
  seedItem(dir, { id: 'item-cli' });
  const scriptPath = writeCommittingExecutor(scriptDir, counterFile);
  fs.mkdirSync(path.join(repoRoot, '.fgos'), { recursive: true });
  writeProjectConfig(repoRoot, {
      runner: confinedRunnerConfig({
        executor: { providerModel: 'node', allowCrossProvider: true, command: process.execPath, args: [scriptPath, '{prompt}', '--model', '{model}'] },
        modelPolicies: { node: { nano: 'haiku', standard: 'sonnet', frontier: 'opus' }, claude: { nano: 'haiku', standard: 'sonnet', frontier: 'opus' } },
        timeoutMs: 30000,
      }),
    });
  const nested = path.join(repoRoot, 'nested');
  fs.mkdirSync(nested);
  const runnerBin = path.resolve(import.meta.dirname, '../../../bin/fgos-runner.mjs');

  const run = spawnSync(process.execPath, [runnerBin, '--once'], { cwd: nested, encoding: 'utf8' });

  assert.equal(run.status, 0, `stderr: ${run.stderr}`);
  assert.match(run.stdout, /awaiting-approval/);
  assert.equal(listWork(dir).work['item-cli'].status, 'awaiting-approval');
  assert.equal(branchExists(repoRoot, 'fgw/item-cli'), true);
});

test('bin/fgos-runner.mjs rejects an unknown flag with the validation exit code', () => {
  const repoRoot = initTempRepo();
  const runnerBin = path.resolve(import.meta.dirname, '../../../bin/fgos-runner.mjs');
  const run = spawnSync(process.execPath, [runnerBin, '--frobnicate'], { cwd: repoRoot, encoding: 'utf8' });
  assert.equal(run.status, 4);
  assert.match(run.stderr, /unknown flag/);
});

