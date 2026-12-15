import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import { initFixtureRepo } from '../helpers/git-fixture.mjs';
import { resolveFgosFile, FGOS_FILE } from '../../src/convention/fgos-file-registry.mjs';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync, spawnSync } from 'node:child_process';
import { confinedRunnerConfig } from '../runner/loop-worker-fixture.helper.mjs';
import { seedFileLocalBwrapRegistry } from '../runner/confinement-registry-fixture.helper.mjs';
import { makeFixtureDir } from '../helpers/fixture-dir.mjs';

// Workers run confined (bwrap) as Unit runs; the runner child inherits this
// file-local backend registry through its environment.
seedFileLocalBwrapRegistry();
import { resolveHostBin } from '../../src/native/host-bin.mjs';
import { readProjectConfig, writeProjectConfig } from '../helpers/config-fixture.mjs';
import { spawnFgos } from '../helpers/cli-entry.mjs';
import { runAsOwner, runUnderAgent } from '../helpers/owner-and-agent-callers.mjs';

// e2e — the whole self-improve loop (self-improve-loop P13 D1-D17), exercised
// as real fgos.mjs + fgos-runner.mjs subprocesses against a disposable
// mkdtemp git repo. Mirrors pr-gate.test.mjs's discipline (nothing here
// imports src/runner or src/state directly — on-disk state is the only
// source of truth for assertions) plus runner-loop.test.mjs's discovery-aware
// dispatch pattern (writeClearDiscoveryExecutor's 3 call sites), since the
// item `submit` creates starts at stage clarify, not executing —
// pr-gate.test.mjs's plain worker-only executor would leave it stuck there.

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const FGOS = path.resolve(__dirname, '../../bin/fgos.mjs');
const RUNNER = path.resolve(__dirname, '../../bin/fgos-runner.mjs');

function mkTempDir(prefix) {
  // Outside /tmp: a confined worker sees a private tmpfs there.
  return fs.realpathSync(makeFixtureDir(prefix));
}

// Pinned to "main" (mirrors pr-gate.test.mjs/runner-loop.test.mjs's own
// initTempRepo): approve's runner-path merge assumes this literal trunk name
// (merge.mjs). The Work history lives in the Event Store, outside the tree, so a
// Work write never dirties main; approve's runner path still refuses a dirty
// main tree, so a scenario folds any other pending file into a real commit first.
function initTempRepo() {
  const repoRoot = mkTempDir('fgos-self-improve-e2e-repo-');
  return initFixtureRepo(repoRoot, { branch: 'main', message: 'root commit', ignore: '.fgos/cache/\n.fgos/locks/\n' });
}

function fgos(cwd, args) {
  if (args[0] === 'friction') {
    const hostBin = resolveHostBin(cwd) || path.resolve(__dirname, '../../target/debug/fgos');
    return spawnSync(hostBin, [...args, '--dir', cwd], { cwd, encoding: 'utf8' });
  }
  return spawnFgos(FGOS, args, { cwd, encoding: 'utf8' });
}

function runner(cwd, args = ['--once']) {
  return spawnSync(process.execPath, [RUNNER, ...args], { cwd, encoding: 'utf8' });
}

function viewPath(cwd) {
  return resolveFgosFile(path.join(cwd, '.fgos'), FGOS_FILE.STATE);
}

function stateView(cwd) {
  return JSON.parse(fs.readFileSync(viewPath(cwd), 'utf8'));
}

// Every verb's success path prints a single fgos.v1 envelope
// {contract, generated_at, data_hash, data} — this unwraps it to the verb's
// own structured data.
function envelopeData(stdout) {
  return JSON.parse(stdout).data;
}

function gitAt(repoRoot, args) {
  return execFileSync('git', args, { cwd: repoRoot, encoding: 'utf8' });
}

function currentHead(repoRoot) {
  return gitAt(repoRoot, ['rev-parse', 'HEAD']).trim();
}

/** Folds whatever is pending in the tree into one real commit on main, required before any call that refuses a
 * dirty tree (`approve` on a runner item). Work events are not files, so a clean tree has nothing to fold. */
function commitPending(repoRoot, message) {
  gitAt(repoRoot, ['add', '-A']);
  if (gitAt(repoRoot, ['status', '--porcelain']).trim() === '') return;
  gitAt(repoRoot, ['commit', '-q', '-m', message]);
}

function branchExists(repoRoot, branch) {
  try {
    execFileSync('git', ['rev-parse', '--verify', '--quiet', `refs/heads/${branch}`], {
      cwd: repoRoot,
      encoding: 'utf8',
    });
    return true;
  } catch {
    return false;
  }
}

/** Count of live `git worktree` entries (the main worktree itself always
 * counts as 1) — mirrors pr-gate.test.mjs/runner-loop.test.mjs's own
 * worktreeCount. */
function worktreeCount(repoRoot) {
  const out = gitAt(repoRoot, ['worktree', 'list', '--porcelain']);
  return out.split('\n').filter((line) => line.startsWith('worktree ')).length;
}

function writeRunnerConfig(repoRoot, executorScript) {
  fs.mkdirSync(path.join(repoRoot, '.fgos'), { recursive: true });
  writeProjectConfig(repoRoot, {
      runner: confinedRunnerConfig({
        executor: { command: process.execPath, args: [executorScript, '{prompt}', '--model', '{model}'] },
        modelPolicies: { claude: { nano: 'haiku', standard: 'sonnet', frontier: 'opus' } },
        defaults: { tier: 'standard' }, patterns: { seatBinding: { schema: 1 } },
        timeoutMs: 15000,
      }),
    });
}

// tsk-1x3 D1/D9/D16 (docs/history/fanout-and-delegation-rubric/CONTEXT.md):
// the runner sweep's own clarify/decompose judge subprocess is retired —
// `evolve --submit`'s item now crosses clarify->decompose via explicit
// `fgos discover`/`fgos decompose --verdict ...` CLI calls (see the test
// below), so the runner's own configured executor only ever needs to serve
// the plain worker-dispatch call.
function writeCommittingExecutor(scriptDir, produce = 'output.txt') {
  const scriptPath = path.join(scriptDir, 'committing-executor.mjs');
  fs.writeFileSync(
    scriptPath,
    `
import fs from 'node:fs';
import { execFileSync } from 'node:child_process';
fs.writeFileSync(${JSON.stringify(produce)}, 'produced by worker\\n');
`,
  );
  return scriptPath;
}

test(
  'e2e self-improve loop full contract (D1-D17): friction w/ heavy keyword -> friction rank/show (read-only) '
    + '-> fgos submit -> runner dispatch of a change under an Iron Law path -> review -> approve refuses without --acknowledge-iron-law '
    + '-> approve --acknowledge-iron-law from an agent asks the owner for merge consent -> the owner\'s approve succeeds -> done',
  () => {
    const repoRoot = initTempRepo();
    const scriptDir = mkTempDir('fgos-self-improve-e2e-exec-');

    assert.equal(fgos(repoRoot, ['init']).status, 0);

    // (1) seed a real unsettled friction record whose detail carries a heavy
    // size keyword ("schema migration"). Words only size the item at submit
    // (classify); the Iron Law reads the paths the worker changes, below.
    // (2) `fgos friction rank` — the candidate's signature group appears.
    // Record friction via Observe CLI
    const rec = fgos(repoRoot, [
      'friction', 'record',
      '--subject', 'work:self-fix-source',
      '--layer', 'verification',
      '--error-class', 'verify-miss',
      '--disposition', 'blocked',
      '--producer', 'test',
      '--attempts', '2',
      '--detail', 'Needs a schema migration in the candidate store before this keeps tripping goal-check.',
    ]);
    assert.equal(rec.status, 0, `friction record failed: ${rec.stderr}`);

    const list = fgos(repoRoot, ['friction', 'rank']);
    assert.equal(list.status, 0, `friction rank failed: ${list.stderr}`);
    const group = envelopeData(list.stdout).find((g) => g.class === 'verify-miss');
    assert.ok(group, 'the verify-miss signature appears in the ranked list');
    assert.equal(group.count, 1);
    assert.equal(group.distinctRefs, 1);
    assert.ok(group.firstSeen && group.firstSeen === group.lastSeen, 'one record is first and last seen at once');

    // (3) `fgos friction show <subject>` is read-only and carries the detail
    // a human needs to judge the candidate.
    const show = fgos(repoRoot, ['friction', 'show', 'work:self-fix-source']);
    assert.equal(show.status, 0, `friction show failed: ${show.stderr}`);
    const showData = envelopeData(show.stdout);
    assert.equal(showData.unsettled, 1);
    const candidate = showData.records[0];
    assert.equal(candidate.subject.id, 'self-fix-source');
    assert.equal(candidate.disposition, 'blocked');
    assert.equal(candidate.errorClass, 'verify-miss');
    assert.equal(candidate.layer, 'verification');
    assert.equal(candidate.attempts, 2);
    assert.match(candidate.detail, /schema migration/);

    // (4) `fgos submit` — creates exactly one new work item
    const desc = `Self-improve candidate ${candidate.subject.id}: ${candidate.disposition} (${candidate.errorClass}, layer ${candidate.layer}). ${candidate.detail}`;
    const submit = fgos(repoRoot, ['submit', desc]);
    assert.equal(submit.status, 0, `submit failed: ${submit.stderr}`);
    const submitted = envelopeData(submit.stdout);
    assert.equal(submitted.status, 'todo');
    assert.equal(submitted.workflowStep, 'discovery');
    assert.match(submitted.description, /Self-improve candidate self-fix-source/);
    assert.match(submitted.description, /schema migration/);
    commitPending(repoRoot, `state: submit ${submitted.id}`);
    // The composed description's heavy keyword sets classify()'s
    // risk:'heavy' at submit time —
    // decompose.mjs's risk-heavy gate parks ANY heavy-risk root at
    // awaiting-human unconditionally, on every verdict including
    // pass-through (test/intake/decompose.test.mjs asserts both), and
    // work.risk never resets on its own — so a heavy-risk item would park
    // forever, never reaching dispatch. Lowering risk via the ordinary `edit`
    // verb is a real operator action. The Iron Law at approve-time reads
    // neither item.risk nor item.description, only the changed paths.
    const edited = fgos(repoRoot, ['edit', submitted.id, '--risk', 'standard']);
    assert.equal(edited.status, 0, `edit --risk failed: ${edited.stderr}`);
    commitPending(repoRoot, `state: edit ${submitted.id} risk`);

    // (5) tsk-1x3 D1/D9/D16 (docs/history/fanout-and-delegation-rubric/
    // CONTEXT.md): the runner sweep's own clarify/decompose judge subprocess
    // is retired — chain clarify->decompose->executing explicitly via the
    // two CLI verbs first (mirrors test/cli/fgos.test.mjs's own
    // discover/decompose --verdict pattern), then real runner dispatch only
    // needs to prove the worker branch (executing-stage dispatch, unaffected
    // by this item).
    //
    // A real runner config must exist BEFORE either CLI call: even
    // with an explicit --verdict, `discover`/`decompose`'s own bin/fgos.mjs
    // case still unconditionally calls `loadRunnerConfigForDir` to resolve
    // `cfg` (unused inside resolveDiscovery/resolvePlan now, but the
    // parameter itself is still threaded through, per this item's own D9
    // finding) — with no config on disk yet, that reads the standard with
    // whatever real agent CLI it detects on PATH as the executor, which would then get invoked for real at
    // dispatch time instead of this test's own fake worker script.
    writeRunnerConfig(repoRoot, writeCommittingExecutor(scriptDir, 'fixed.txt'));
    // The project declares the worker's output path self-modifying: a class of
    // its riskPaths with ironLaw true, as this repository's own config does
    // for its runner and state modules.
    writeProjectConfig(repoRoot, {
      ...readProjectConfig(repoRoot),
      riskPaths: { classes: { 'iron-law': { risk: 'high', ironLaw: true, patterns: ['fixed.txt'] } } },
    });

    // tsk-30v D2/D6: `clarify` is retired entirely -- a fresh item now
    // starts at `discovery` (`stages[0]`) directly, and a clear verdict
    // there skips exploring, landing on planning in ONE explicit discover
    // call.
    const discovered = fgos(repoRoot, ['discover', submitted.id, '--verdict', 'clear', '--verify', 'test -f fixed.txt && echo FIX_OK']);
    assert.equal(discovered.status, 0, `discover (discovery->planning) failed: ${discovered.stderr}`);
    const decomposed = fgos(repoRoot, ['plan', submitted.id, '--verdict', 'pass-through', '--reason', 'single self-improve fix, no split needed']);
    assert.equal(decomposed.status, 0, `decompose failed: ${decomposed.stderr}`);
    commitPending(repoRoot, `state: discover+decompose ${submitted.id}`);

    const dispatch = runner(repoRoot, ['--once']);
    assert.equal(dispatch.status, 0, `--once failed: ${dispatch.stderr}`);

    const afterDispatch = stateView(repoRoot);
    const item = afterDispatch.work[submitted.id];
    assert.equal(item.status, 'awaiting-approval', 'the discovery-aware executor chains the item all the way to proposed in one --once');
    assert.equal(item.workflowStep, 'executing');
    assert.equal(branchExists(repoRoot, `fgw/${submitted.id}`), true);

    // (6) `fgos review <id>` — real diff shown.
    const review = fgos(repoRoot, ['review', submitted.id]);
    assert.equal(review.status, 0, `review failed: ${review.stderr}`);
    const reviewData = envelopeData(review.stdout);
    assert.equal(reviewData.source, 'runner');
    assert.match(reviewData.diff, /fixed\.txt/);

    // approve's runner path refuses a dirty main tree — fold the evolve/
    // dispatch log deltas into a real commit first (same convention every
    // pr-gate.test.mjs runner scenario follows).
    commitPending(repoRoot, `state: propose ${submitted.id}`);

    // (7) `approve <id>` WITHOUT --acknowledge-iron-law: a REAL refusal
    // against a REAL proposed item whose real diff changes an Iron Law
    // path — exercised in this file, never established only by
    // cross-referencing self-improve-loop-5's cli tests (must_haves).
    const headBeforeRefusal = currentHead(repoRoot);
    const refused = fgos(repoRoot, ['approve', submitted.id]);
    assert.equal(refused.status, 4, `expected a validation refusal: ${refused.stdout}${refused.stderr}`);
    assert.match(refused.stderr, /Iron Law/);
    assert.match(refused.stderr, /fixed\.txt/, 'the refusal names the matched path');
    assert.match(refused.stderr, /--acknowledge-iron-law/);

    const afterRefusal = stateView(repoRoot);
    assert.equal(afterRefusal.work[submitted.id].status, 'awaiting-approval', 'a refused approve leaves the item proposed');
    assert.equal(currentHead(repoRoot), headBeforeRefusal, 'a refused approve attempts no merge — HEAD unchanged');
    assert.equal(branchExists(repoRoot, `fgw/${submitted.id}`), true, 'the branch survives an Iron Law refusal');

    // (8) `approve <id> --acknowledge-iron-law` — the deliberate override.
    // The diff writes a `high` path, so the human gate door asks for merge
    // consent: from an agent session the approve is refused and the owner is
    // asked; the owner's own approve is the consent and succeeds: merges,
    // verifies, awaiting-approval -> delivered, branch cleaned up. done is now
    // reached only via the sequential delivered->retrospective->cleanup->done
    // chain (work-item-status-delivered-retrospective-cleanup D1/D2/D10).
    const approveArgv = [process.execPath, FGOS, 'approve', submitted.id, '--acknowledge-iron-law'];
    const asked = runUnderAgent(approveArgv, { cwd: repoRoot });
    assert.notEqual(asked.status, 0, 'an agent session never consents to a high-risk merge');
    assert.match(asked.stderr, /\[merge-consent-missing\]/);
    assert.equal(stateView(repoRoot).work[submitted.id].status, 'awaiting-approval');
    const approved = runAsOwner(approveArgv, { cwd: repoRoot });
    assert.equal(approved.status, 0, `approve with acknowledgment must succeed: ${approved.stderr}`);
    const approvedData = envelopeData(approved.stdout);
    assert.equal(approvedData.to, 'delivered');
    assert.match(approvedData.output, /FIX_OK|verify skipped: the merged tree is identical/);
    assert.equal(stateView(repoRoot).work[submitted.id].status, 'delivered');

    // tsk-1p9: real `cleanup` verb, not a bare `move --to done` — teardown
    // now lives only there (D2), gated by TTL=0 here. tsk-558: a decision
    // record satisfies D8's content check (the D3 alternate pass).
    assert.equal(fgos(repoRoot, ['move', submitted.id, '--to', 'retrospective']).status, 0);
    assert.equal(fgos(repoRoot, ['move', submitted.id, '--to', 'cleanup']).status, 0);
    assert.equal(fgos(repoRoot, ['decision', '--id', submitted.id, '--text', 'retrospective done', '--rationale', 'test fixture', '--relation', 'none']).status, 0);
    fs.mkdirSync(path.join(repoRoot, '.fgos'), { recursive: true });
    writeProjectConfig(repoRoot, { cleanup: { ttlDays: 0 } });
    const cleanupResult = fgos(repoRoot, ['cleanup', submitted.id]);
    assert.equal(cleanupResult.status, 0, `cleanup failed: ${cleanupResult.stderr}`);
    assert.equal(envelopeData(cleanupResult.stdout).to, 'done', `cleanup did not close to done: ${cleanupResult.stdout}`);

    const finalView = stateView(repoRoot);
    assert.equal(finalView.work[submitted.id].status, 'done');
    // The item already carries an earlier settlement (clarify-pass, role
    // runner) from the clarify/decompose sweep during dispatch — the close
    // edge's settlement (role human, D3: the approver is the settlement,
    // merge is only the mechanical consequence) is the LAST one, not the
    // first.
    const closeSettlement = finalView.settlements[submitted.id].at(-1);
    assert.equal(closeSettlement.kind, 'close');
    assert.equal(closeSettlement.role, 'human');
    assert.equal(branchExists(repoRoot, `fgw/${submitted.id}`), false, 'the fully-merged branch is cleaned up by the cleanup verb (tsk-1p9)');
    assert.equal(worktreeCount(repoRoot), 1, 'no leaked worktree after cleanup');
    assert.ok(fs.existsSync(path.join(repoRoot, 'fixed.txt')), 'the merged file is present on main');
  },
);
