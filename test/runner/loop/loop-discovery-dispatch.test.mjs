import '../../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import { activateGitFixture } from '../worktree-native-fixture.helper.mjs';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { pathToFileURL } from 'node:url';
import { addWork, listWork } from '../../../src/state/store.mjs';
import { appendWorkEvent } from '../../helpers/work-event-fixture.mjs';
import { acquireClaim } from '../../../src/state/runtime-coordination.mjs';
import { branchNameFor } from '../../../src/runner/worktree.mjs';
import { resolveDiscovery } from '../../../src/intake/discovery.mjs';
import { runOnce, noLog, seedItem, configFor, setup } from './loop-fixture.helper.mjs';

// --- tsk-4v6: DISCOVERY DISPATCH sweep respects the real clear/unclear
// verdict (CONTEXT.md D5, docs/history/tsk-4b2-discovery-exploring-stage-
// wiring/) instead of the old "any real commit advances" bug. ---

/** A worker dispatched at stage 'discovery' that commits a research file
 * and, when `verdictBody` is given, emits a single `fgos-verdict` fence
 * carrying it — mirrors `writeDiscoveringExecutor`'s shape
 * (loop-discovery-capture-watch.test.mjs) for the sibling `fgos-discovered`
 * channel, one fence format down. Omitting `verdictBody`
 * simulates a worker that committed real research but never reported a
 * verdict (the malformed/absent-fence case). */
function writeDiscoveryVerdictExecutor(scriptDir, counterFile, verdictBody) {
  const scriptPath = path.join(scriptDir, 'discovery-verdict-executor.mjs');
  const emit = verdictBody
    ? `process.stdout.write(${JSON.stringify('```fgos-verdict\n' + verdictBody + '\n```\n')});`
    : '';
  fs.writeFileSync(
    scriptPath,
    `
import fs from 'node:fs';
import { execFileSync } from 'node:child_process';
${emit}
fs.writeFileSync('RESEARCH.md', 'findings\\n');
`,
  );
  return scriptPath;
}

test('tsk-30v: DISCOVERY DISPATCH sweep advances discovery -> planning on a clear verdict, skipping exploring, carrying the worker\'s proposed verify onto the item', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  // FALLBACK_VERIFY, not seedItem's default -- a fresh discovery-stage item
  // has no real verify yet, same starting shape as an item that just landed
  // on discovery via the clarify->discovery edge (D3).
  seedItem(dir, { id: 'item-research-clear', workflowStep: 'discovery', verify: 'chưa xác định — bổ sung thủ công' });
  const body = JSON.stringify({ clear: true, verify: 'npm test -- research' });
  const config = configFor(writeDiscoveryVerdictExecutor(scriptDir, counterFile, body));

  await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  const item = listWork(dir).work['item-research-clear'];
  assert.equal(item.workflowStep, 'planning', 'tsk-30v D2/D6: a clear verdict skips exploring, discovery -> planning directly');
  assert.equal(item.status, 'todo', 'planning is a fresh todo stop, not doing/awaiting-approval');
  assert.equal(item.verify, 'npm test -- research', "the worker's own proposed verify rides onto the item");
  // the worker only wrote RESEARCH.md on its own dispatch branch; the runner committed it there
  const branch = branchNameFor('item-research-clear');
  assert.equal(execFileSync('git', ['log', '--format=%s', `main..${branch}`], { cwd: repoRoot, encoding: 'utf8' }).trim().split('\n').length, 1);
  assert.match(execFileSync('git', ['log', '--format=%s', '-1', branch], { cwd: repoRoot, encoding: 'utf8' }), /^chore\(work-item-research-clear-discovery\): /);
  assert.equal(execFileSync('git', ['show', '--format=', '--name-only', branch], { cwd: repoRoot, encoding: 'utf8' }).trim(), 'RESEARCH.md');
});

test('tsk-4v6/tsk-30v: DISCOVERY DISPATCH sweep advances the item to exploring AND parks it on an unclear verdict, matching the interactive driver path', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-research-unclear', workflowStep: 'discovery' });
  const question = '## Chuyện gì đang xảy ra\n\nThe research worker needs a retry backoff strategy for this item.\n\n## Nguyên nhân\n\nThis directly affects the outcome: which retry backoff strategy should this follow?\n\n## Các lựa chọn\n\n(a) giữ cách hiện tại; (b) đổi sang cách đã đề xuất ở trên.\n\n## Khuyến nghị\n\n(b), vì nó giải quyết đúng vấn đề đã nêu.\n\n## Phạm vi của câu trả lời\n\nĐồng ý chỉ cho phép làm đúng thay đổi này, không gì thêm.';
  const body = JSON.stringify({ clear: false, question });
  const config = configFor(writeDiscoveryVerdictExecutor(scriptDir, counterFile, body));

  await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  const view = listWork(dir);
  const item = view.work['item-research-unclear'];
  assert.equal(item.workflowStep, 'exploring', 'tsk-30v D2/D3: unclear no longer parks in place -- stage advances to exploring');
  assert.equal(item.status, 'awaiting-human', 'unclear verdict parks the item, matching resolveDiscovery\'s session-role behavior');
  assert.equal(view.gates?.['item-research-unclear']?.ask, question);
});

test('tsk-4v6: DISCOVERY DISPATCH sweep never advances the item when a real commit lands but no verdict fence is reported — the exact bug this item fixes — nor when the research worker crashes', async () => {
  const { repoRoot, dir, scriptDir, worktreeDir, counterFile } = setup();
  seedItem(dir, { id: 'item-research-silent', workflowStep: 'discovery' });
  // A second research worker crashes outright: a failed research dispatch is
  // fail-safe too, and never halts the rest of the tick.
  seedItem(dir, { id: 'item-research-crash', title: 'Research that crashes', workflowStep: 'discovery' });
  // no verdictBody -- the worker commits real research but reports nothing,
  // the same shape the pre-fix worker-prompt-discovery.txt template produced
  const silentScript = writeDiscoveryVerdictExecutor(scriptDir, counterFile, undefined);
  const script = path.join(scriptDir, 'silent-or-crashing-executor.mjs');
  fs.writeFileSync(script, `if ((process.argv[2] ?? '').includes('Research that crashes')) process.exit(1);
await import(${JSON.stringify(pathToFileURL(silentScript).href)});
`);
  const config = configFor(script);

  const result = await runOnce({ repoRoot, config, worktreeDir, log: noLog });

  assert.equal(result.exitCode, 0, 'one item\'s failed research dispatch never halts the whole tick');
  const view = listWork(dir);
  const item = view.work['item-research-silent'];
  assert.equal(item.workflowStep, 'discovery', 'a commit with no verdict never advances the item (the old bug: any real commit used to advance it)');
  assert.equal(item.status, 'todo', 'left exactly as today\'s no-commit branch already does, for the next sweep to retry');
  const crashed = view.work['item-research-crash'];
  assert.equal(crashed.workflowStep, 'discovery', 'a crashed research worker leaves the item where it was for the next sweep to retry');
  assert.equal(crashed.status, 'todo', 'never stuck, never silently advanced');
});

test('tsk-4v6: parseVerdictBlock is fail-safe on absent/malformed fences and picks the last well-formed block when more than one is emitted', async () => {
  const { parseVerdictBlock } = await import('../../../src/runner/loop.mjs');
  assert.equal(parseVerdictBlock(''), null);
  assert.equal(parseVerdictBlock('no fence here'), null);
  assert.equal(parseVerdictBlock('```fgos-verdict\nnot json\n```'), null);
  assert.equal(parseVerdictBlock('```fgos-verdict\n{"clear": "yes"}\n```'), null, 'clear must be boolean');
  assert.deepEqual(parseVerdictBlock('```fgos-verdict\n{"clear": true, "verify": "npm test"}\n```'), {
    clear: true,
    verify: 'npm test',
  });
  assert.deepEqual(parseVerdictBlock('```fgos-verdict\n{"clear": false, "question": "which one?"}\n```'), {
    clear: false,
    question: 'which one?',
  });
  const twoBlocks =
    '```fgos-verdict\n{"clear": false, "question": "first"}\n```\n' +
    '```fgos-verdict\n{"clear": true, "verify": "npm test"}\n```';
  assert.deepEqual(parseVerdictBlock(twoBlocks), { clear: true, verify: 'npm test' }, 'last well-formed block wins');
});

test('tsk-2yo: parseVerdictBlock parses optional tier/kind/risk additively, without changing the shape of a fence that omits them', async () => {
  const { parseVerdictBlock } = await import('../../../src/runner/loop.mjs');
  // A fence that predates D12/D17 (no classification fields) parses to the
  // exact same two-key object as before this item -- not a three-key object
  // with tier/kind/risk present-but-undefined, which would break every
  // caller (and this file's own prior assertions above) doing a deepEqual
  // against the old two-key shape.
  assert.deepEqual(parseVerdictBlock('```fgos-verdict\n{"clear": true, "verify": "npm test"}\n```'), {
    clear: true,
    verify: 'npm test',
  });
  assert.deepEqual(
    parseVerdictBlock('```fgos-verdict\n{"clear": true, "verify": "npm test", "size": "heavy", "rigor": "high", "kind": "bug", "risk": "heavy"}\n```'),
    { clear: true, verify: 'npm test', size: 'heavy', rigor: 'high', kind: 'bug', risk: 'heavy' },
  );
  // Partial classification (only one of the three fields) — each key is
  // independent, never all-or-nothing.
  assert.deepEqual(parseVerdictBlock('```fgos-verdict\n{"clear": true, "verify": "npm test", "kind": "feature"}\n```'), {
    clear: true,
    verify: 'npm test',
    kind: 'feature',
  });
  // A non-string classification value is dropped the same way a non-string
  // `verify` already is -- fail-safe, never a thrown error.
  assert.deepEqual(parseVerdictBlock('```fgos-verdict\n{"clear": true, "verify": "npm test", "size": 5}\n```'), {
    clear: true,
    verify: 'npm test',
  });
  // An `unclear` verdict never carries classification fields at all — the
  // parser only reads them from the `clear: true` branch.
  assert.deepEqual(
    parseVerdictBlock('```fgos-verdict\n{"clear": false, "question": "which one?", "size": "heavy"}\n```'),
    { clear: false, question: 'which one?' },
  );
});

test('tsk-2yo: classificationPatchFromVerdict only builds a patch on a clear discovery outcome with a clear caller verdict, and only for fields actually reported', async () => {
  const { classificationPatchFromVerdict } = await import('../../../src/runner/loop.mjs');
  assert.deepEqual(classificationPatchFromVerdict('clear', { clear: true, size: 'heavy', rigor: 'high', kind: 'bug', risk: 'heavy' }), {
    size: 'heavy',
    rigor: 'high',
    kind: 'bug',
    risk: 'heavy',
  });
  assert.deepEqual(classificationPatchFromVerdict('clear', { clear: true, size: 'heavy' }), { size: 'heavy' }, 'partial classification stays partial');
  assert.deepEqual(classificationPatchFromVerdict('clear', { clear: true }), {}, 'no classification fields reported -> empty patch, no edit call');
  assert.deepEqual(
    classificationPatchFromVerdict('unclear', { clear: true, size: 'heavy' }),
    {},
    'never applies when the discovery outcome itself is not clear',
  );
  assert.deepEqual(classificationPatchFromVerdict('clear', { clear: false, tier: 'heavy' }), {}, 'never applies when the caller verdict itself is not clear');
  assert.deepEqual(classificationPatchFromVerdict('clear', null), {}, 'no caller verdict at all (fence absent/malformed) -> empty patch');
});

test('tsk-2yo: a headless clear verdict carrying tier/kind/risk actually applies them to the work item via editWork', async () => {
  const { classificationPatchFromVerdict } = await import('../../../src/runner/loop.mjs');
  const { editWork } = await import('../../../src/state/store.mjs');
  const { dir } = setup();
  addWork(dir, {
    id: 'item-headless-classify',
    title: 'Headless classify test',
    description: 'test',
    kind: 'task',
    status: 'todo',
    deps: [],
    risk: 'standard',
    refs: [],
    verify: 'npm test',
    size: 'standard',
    workflowStep: 'discovery',
    domain: 'coding',
  });
  const callerVerdict = { clear: true, verify: 'npm test', size: 'heavy', rigor: 'high', kind: 'bug', risk: 'heavy' };
  const patch = classificationPatchFromVerdict('clear', callerVerdict);
  editWork(dir, { id: 'item-headless-classify', patch, role: 'runner' });
  const item = listWork(dir).work['item-headless-classify'];
  assert.equal(item.size, 'heavy');
  assert.equal(item.rigor, 'high');
  assert.equal(item.kind, 'bug');
  assert.equal(item.risk, 'heavy');
});

test('tsk-34o5: startupReap parks a stale doing item with attestation-mismatch when baseCommit/headRef diverges', async () => {
  const { repoRoot, dir, worktreeDir } = setup();
  const id = 'stale-attest-item';
  seedItem(dir, { id });
  acquireClaim(dir, { id, actor: 'runner', preClaimStatus: 'todo', claimRole: 'runner' });

  const branch = branchNameFor(id);
  const baseCommit = execFileSync('git', ['rev-parse', 'HEAD'], { cwd: repoRoot, encoding: 'utf8' }).trim();
  execFileSync('git', ['checkout', '-b', branch], { cwd: repoRoot });
  fs.writeFileSync(path.join(repoRoot, 'stale.txt'), 'stale content');
  execFileSync('git', ['add', 'stale.txt'], { cwd: repoRoot });
  execFileSync('git', ['commit', '-m', 'stale commit'], { cwd: repoRoot });
  activateGitFixture(repoRoot);
  execFileSync('git', ['checkout', 'main'], { cwd: repoRoot });

  appendWorkEvent(dir, {
    type: 'executor.dispatch',
    payload: { id, executorId: 'cli', baseCommit, headRef: 'main' },
  });

  const { startupReap } = await import('../../../src/runner/loop.mjs');
  const result = await startupReap({ repoRoot, dir, worktreeDir, log: noLog });

  assert.equal(result.resolutions[0].to, 'blocked');
  assert.equal(result.resolutions[0].reason, 'attestation-mismatch');

  const view = listWork(dir);
  assert.equal(view.work[id].status, 'blocked');
});

test('tsk-34o5: startupReap does NOT halt a legitimate retry on a branch with previous commits if latest attestation baseCommit is ancestor', async () => {
  const { repoRoot, dir, worktreeDir } = setup();
  const id = 'retry-attest-item';
  seedItem(dir, { id, verify: 'exit 0' });
  acquireClaim(dir, { id, actor: 'runner', preClaimStatus: 'todo', claimRole: 'runner' });

  const branch = branchNameFor(id);
  const baseCommit = execFileSync('git', ['rev-parse', 'HEAD'], { cwd: repoRoot, encoding: 'utf8' }).trim();
  execFileSync('git', ['checkout', '-b', branch], { cwd: repoRoot });
  fs.writeFileSync(path.join(repoRoot, 'attempt1.txt'), 'failed attempt');
  execFileSync('git', ['add', 'attempt1.txt'], { cwd: repoRoot });
  execFileSync('git', ['commit', '-m', 'attempt 1'], { cwd: repoRoot });
  activateGitFixture(repoRoot);

  appendWorkEvent(dir, {
    type: 'executor.dispatch',
    payload: { id, executorId: 'cli', baseCommit, headRef: branch },
  });

  fs.writeFileSync(path.join(repoRoot, 'attempt2.txt'), 'successful attempt');
  execFileSync('git', ['add', 'attempt2.txt'], { cwd: repoRoot });
  execFileSync('git', ['commit', '-m', 'attempt 2'], { cwd: repoRoot });
  activateGitFixture(repoRoot);
  execFileSync('git', ['checkout', 'main'], { cwd: repoRoot });

  appendWorkEvent(dir, {
    type: 'executor.dispatch',
    payload: { id, executorId: 'cli', baseCommit, headRef: branch },
  });

  const { startupReap } = await import('../../../src/runner/loop.mjs');
  await startupReap({ repoRoot, dir, worktreeDir, log: noLog });

  const view = listWork(dir);
  assert.equal(view.work[id].status, 'awaiting-approval');
});

