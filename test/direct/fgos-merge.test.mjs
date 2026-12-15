// The merge-cluster use cases (sync-root, merge list/next), called in this process.
// test/cli/fgos-merge.test.mjs keeps what only the CLI adapter decides: flag parsing and forwarding, --trust-dir,
// and the refusal of a directory without .fgos/.
import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { checkRetrospectiveContent } from '../../src/state/cleanup-harness.mjs';
import { addWork, StoreError } from '../../src/state/store.mjs';
import { EXIT_CODES } from '../../src/cli/exit-codes.mjs';
import { syncRootUseCase } from '../../src/verbs/merge/sync-root.mjs';
import { approveUseCase } from '../../src/verbs/merge/approve.mjs';
import { mergeList, mergeNext } from '../../src/verbs/merge/merge.mjs';
import { addOk, commitPending, commitPendingBeforeApprove, eventLines, gitAtCwd, gitHead, initGitCwdMainFast, makeDriftedRoot, makeRunnerProposedItem, makeRunnerProposedItemTouching, moveOk, stateView, tmpCwdFast, toProposed } from '../cli/helpers/fgos-cli-harness.mjs';

const fgosDir = (cwd) => path.join(cwd, '.fgos');

// What the CLI resolves from its flags when none are given, except a fixed verify timeout in place of the runner config's.
const MERGE_OPTIONS = {
  resolveTimeoutMs: () => 60_000,
  resolveWaitFlags: () => ({ noWait: false, waitMs: undefined }),
  acknowledgeIronLaw: false,
  acknowledgeDrift: false,
  github: false,
};

const syncRoot = (cwd, id, repoRoot = cwd) => syncRootUseCase({ dir: fgosDir(cwd), repoRoot }, { ...MERGE_OPTIONS, id });
const approve = (cwd, id) => approveUseCase({ dir: fgosDir(cwd), repoRoot: cwd }, { ...MERGE_OPTIONS, id });
const list = (cwd) => mergeList({ dir: fgosDir(cwd), cwd });
const next = (cwd) => mergeNext(
  { dir: fgosDir(cwd), cwd, repoRoot: cwd },
  { acknowledgeIronLaw: false, approveOptions: MERGE_OPTIONS, syncRootOptions: MERGE_OPTIONS },
);

/** Matches the StoreError the CLI turns into `exitCode`, with a message matching `pattern` when one is given. */
function refusal(exitCode, pattern) {
  return (err) => err instanceof StoreError && EXIT_CODES[err.category] === exitCode && (!pattern || pattern.test(err.message));
}

/** An item written the way `fgos add` writes it without --stage: entry stage discovery, verify `true`. */
function addItem(cwd, id, extra = {}) {
  return addWork(fgosDir(cwd), {
    id,
    title: extra.title ?? id,
    kind: 'task',
    status: 'todo',
    deps: [],
    risk: 'light',
    refs: [],
    verify: 'true',
    description: 'merge fixture description.',
    workflowStep: 'discovery',
    ...extra,
  });
}

/** A root with a child (drift only tracks ids that are some other item's parent), awaiting approval and committed. */
async function makeDriftedRootAwaitingApproval(cwd, rootId, extra) {
  await makeDriftedRoot(cwd, rootId, extra);
  addItem(cwd, `${rootId}-child`, { title: 'child', parent: rootId });
  assert.equal(moveOk(cwd, rootId, 'awaiting-approval', { skipReturnGuard: "test fixture setup, not exercising return's own guard" }).status, 0);
  commitPendingBeforeApprove(cwd, rootId);
}

function decisionsFor(cwd, id) {
  return eventLines(cwd).map((l) => JSON.parse(l)).filter((e) => e.type === 'decision' && e.payload?.id === id);
}

function linkedWorktree(cwd, branch) {
  const wt = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-direct-merge-wt-')), 'wt');
  gitAtCwd(cwd, ['worktree', 'add', '-q', '-b', branch, wt]);
  return wt;
}

// ---------------------------------------------------------------------------
// sync-root
// ---------------------------------------------------------------------------

test('sync-root on a nonexistent id is refused as validation', async () => {
  await assert.rejects(syncRoot(initGitCwdMainFast(), 'sync-root-ghost'), refusal(4));
});

test('sync-root on a root with no fgw/<id> branch is refused as validation', async () => {
  const cwd = initGitCwdMainFast();
  addOk(cwd, 'sync-root-no-branch', { verify: 'true' });
  await assert.rejects(syncRoot(cwd, 'sync-root-no-branch'), refusal(4, /does not exist/));
});

test('sync-root happy path: merges fgw/<root> into main, root item status/stage UNCHANGED, fgw/<root> survives (not deleted)', async () => {
  const cwd = initGitCwdMainFast();
  await makeDriftedRoot(cwd, 'sync-root-happy', { verify: `test -f sync-root-happy-produced.txt` });
  commitPendingBeforeApprove(cwd, 'sync-root-happy');

  const data = await syncRoot(cwd, 'sync-root-happy');
  assert.equal(data.outcome, 'synced');
  assert.equal(data.target, 'main');
  assert.equal(data.branch, 'fgw/sync-root-happy');

  assert.ok(fs.existsSync(path.join(cwd, 'sync-root-happy-produced.txt')), 'the synced content must land on main');
  assert.equal(stateView(cwd).work['sync-root-happy'].status, 'doing', 'sync-root must never change the root item\'s own status');

  const branches = gitAtCwd(cwd, ['for-each-ref', '--format=%(refname:short)', 'refs/heads/fgw/']);
  assert.match(branches, /fgw\/sync-root-happy\b/, 'sync-root must NOT delete the root branch — it stays open for further leaf merges');
});

// A branch sync is machinery, not reflection. The record still exists and
// still shows in `fgos show` (which filters decisions by id, never by kind)
// -- but it must not read as someone having thought about the work, because
// that is the one thing standing between an item and `done`. Asserted end to
// end, on the decision the real verb actually wrote, because the gate itself
// was never the defective half.
test('sync-root records exactly one decision on the root item, tagged as engine bookkeeping so it cannot satisfy the retrospective gate', async () => {
  const cwd = initGitCwdMainFast();
  await makeDriftedRoot(cwd, 'sync-root-decision', { verify: 'true' });
  commitPendingBeforeApprove(cwd, 'sync-root-decision');

  assert.equal((await syncRoot(cwd, 'sync-root-decision')).outcome, 'synced');

  const decisionEvents = decisionsFor(cwd, 'sync-root-decision');
  assert.equal(decisionEvents.length, 1, 'sync-root must append exactly one real decision record');
  assert.match(decisionEvents[0].payload.text, /sync-root-decision|fgw\/sync-root-decision/);
  assert.equal(decisionEvents[0].payload.kind, 'engine', 'a mechanical branch sync is engine bookkeeping, not a design decision');

  const gate = checkRetrospectiveContent(stateView(cwd), 'sync-root-decision', cwd);
  assert.equal(gate.ok, false, 'a synced root with no retrospective document must not pass the cleanup gate on its sync record alone');
});

test('sync-root nested: a root with a parent merges into fgw/<parentId>, not main; main stays untouched; the child root\'s status stays unchanged', async () => {
  const cwd = initGitCwdMainFast();
  // grandroot (target for the nested sync) is itself a plain root with a
  // real branch but no drift of its own.
  addWork(fgosDir(cwd), { id: 'sync-root-grandparent', title: 'Title grandparent', kind: 'task', status: 'todo', deps: [], risk: 'light', refs: [], verify: 'true' });
  commitPending(cwd, 'state: add grandparent');

  // fgw/<grandparent> must be cut AFTER the child's own state events (add +
  // claim, inside makeDriftedRoot) already landed on main — cutting it
  // earlier leaves fgw/child's later commits carrying a legitimate .fgos/
  // diff relative to fgw/grandparent, which mergeRunnerItem's guard
  // correctly refuses as fgos-write-rejected.
  await makeDriftedRoot(cwd, 'sync-root-nested-child', { parent: 'sync-root-grandparent', verify: `test -f sync-root-nested-child-produced.txt` });
  gitAtCwd(cwd, ['branch', 'fgw/sync-root-grandparent', 'main']);
  commitPendingBeforeApprove(cwd, 'sync-root-nested-child');

  const headBefore = gitHead(cwd);
  const data = await syncRoot(cwd, 'sync-root-nested-child');
  assert.equal(data.target, 'fgw/sync-root-grandparent');

  assert.equal(gitHead(cwd), headBefore, 'main must be byte-for-byte unchanged by a nested sync-root');
  assert.equal(
    fs.existsSync(path.join(cwd, 'sync-root-nested-child-produced.txt')),
    false,
    'the nested child\'s content must not land on the human\'s own main checkout',
  );
  assert.match(gitAtCwd(cwd, ['show', 'fgw/sync-root-grandparent:sync-root-nested-child-produced.txt']), /ok/);
  assert.equal(stateView(cwd).work['sync-root-nested-child'].status, 'doing');
});

test('sync-root aborts cleanly on a genuine conflict: main left byte-for-byte unchanged, root status untouched', async () => {
  const cwd = initGitCwdMainFast();
  await makeDriftedRoot(cwd, 'sync-root-conflict', { verify: 'true' });
  // A conflicting change on main AFTER the root branch forked, on the exact
  // same path the root's own commit touches.
  fs.writeFileSync(path.join(cwd, 'sync-root-conflict-produced.txt'), 'conflicting main content\n');
  gitAtCwd(cwd, ['add', 'sync-root-conflict-produced.txt']);
  gitAtCwd(cwd, ['commit', '-q', '-m', 'unrelated main edit that collides']);
  commitPendingBeforeApprove(cwd, 'sync-root-conflict');

  const headBefore = gitHead(cwd);
  const data = await syncRoot(cwd, 'sync-root-conflict');
  assert.equal(data.outcome, 'blocked');
  assert.equal(data.reason, 'merge-conflict');

  assert.equal(gitHead(cwd), headBefore, 'main must be byte-for-byte unchanged after an aborted sync-root');
  assert.equal(stateView(cwd).work['sync-root-conflict'].status, 'doing', 'a blocked sync-root must never touch the root item\'s status');
});

test('sync-root on a no-parent root refuses when the shared main checkout carries an uncommitted change on a path the root itself touches; no merge lands', async () => {
  const cwd = initGitCwdMainFast();
  await makeDriftedRoot(cwd, 'sync-root-dirty', { verify: 'true' });
  // sync-root-dirty-produced.txt IS in this root's own fgw/sync-root-dirty
  // diff — re-dirtying that SAME path on main, uncommitted, is the
  // own-file-set conflict this gate exists to catch (an UNRELATED dirty path
  // is tolerated by isMainTreeClean's ownFileSet scoping, so the negative
  // case here must be a same-path one).
  fs.writeFileSync(path.join(cwd, 'sync-root-dirty-produced.txt'), 'clobbered by another writer\n'); // never git add/commit

  const headBefore = gitHead(cwd);
  await assert.rejects(syncRoot(cwd, 'sync-root-dirty'), refusal(4, /is not clean/));

  assert.equal(gitHead(cwd), headBefore, 'main must be byte-for-byte unchanged when sync-root refuses on a dirty tree');
  assert.equal(fs.readFileSync(path.join(cwd, 'sync-root-dirty-produced.txt'), 'utf8'), 'clobbered by another writer\n', 'the uncommitted local change must survive untouched');
  assert.equal(stateView(cwd).work['sync-root-dirty'].status, 'doing', 'a refused sync-root must never touch the root item\'s status');
});

test('sync-root refuses a linked worktree as its repo root (it must land on the real main checkout)', async () => {
  const cwd = initGitCwdMainFast();
  await makeDriftedRoot(cwd, 'sync-root-worktree-guard', { verify: 'true' });
  commitPendingBeforeApprove(cwd, 'sync-root-worktree-guard');
  const wt = linkedWorktree(cwd, 'sync-root-side-branch');

  try {
    await assert.rejects(syncRoot(cwd, 'sync-root-worktree-guard', wt), refusal(4, /main checkout/));
  } finally {
    gitAtCwd(cwd, ['worktree', 'remove', '--force', wt]);
  }
});

// The Iron Law refusal (before any git mutation) and the verify-fail blocked
// outcome, adapted to sync-root's own makeDriftedRoot helper and outcome
// shape -- unlike approve, sync-root never changes the root item's own status.

test('sync-root of a root whose staged merge fails its own verify: outcome blocked reason verify-fail, root status untouched', async () => {
  const cwd = initGitCwdMainFast();
  await makeDriftedRoot(cwd, 'sync-root-verify-fail', { verify: 'test -f file-never-produced.txt' });
  commitPendingBeforeApprove(cwd, 'sync-root-verify-fail');

  const headBefore = gitHead(cwd);
  const data = await syncRoot(cwd, 'sync-root-verify-fail');
  assert.equal(data.outcome, 'blocked');
  assert.equal(data.reason, 'verify-fail');

  assert.equal(gitHead(cwd), headBefore, 'main must be byte-for-byte unchanged after an aborted sync-root');
  assert.equal(fs.existsSync(path.join(cwd, 'sync-root-verify-fail-produced.txt')), false, 'a staged-then-aborted merge must not leave its file behind');
  assert.equal(stateView(cwd).work['sync-root-verify-fail'].status, 'doing', 'sync-root must never change the root item\'s own status, including on a verify-fail block');
});

test('sync-root never reports outcome "synced" when landRunnerItem returns an outcome it does not explicitly handle', async () => {
  const cwd = initGitCwdMainFast();
  await makeDriftedRoot(cwd, 'sync-root-blocked-other', { verify: 'true' });

  // Another item's in-progress/abandoned merge already staged on the main
  // checkout -- a real, unrelated branch, staged but never committed or
  // aborted, which makes landRunnerItem return 'merge-blocked-other-item'.
  gitAtCwd(cwd, ['checkout', '-b', 'fgw/sync-root-other-blocker']);
  fs.writeFileSync(path.join(cwd, 'sync-root-other-blocker-produced.txt'), 'other\n');
  gitAtCwd(cwd, ['add', 'sync-root-other-blocker-produced.txt']);
  gitAtCwd(cwd, ['commit', '-q', '-m', 'worker output for sync-root-other-blocker']);
  gitAtCwd(cwd, ['checkout', 'main']);
  gitAtCwd(cwd, ['merge', '--no-commit', '--no-ff', 'fgw/sync-root-other-blocker']);

  const headBefore = gitHead(cwd);
  const data = await syncRoot(cwd, 'sync-root-blocked-other');
  assert.notEqual(data.outcome, 'synced', 'must never report success for an outcome it does not recognize');
  assert.equal(data.outcome, 'blocked');
  assert.equal(data.reason, 'merge-blocked-other-item');

  assert.equal(gitHead(cwd), headBefore, 'main must be unchanged');
  assert.doesNotThrow(
    () => gitAtCwd(cwd, ['rev-parse', '--verify', 'MERGE_HEAD']),
    'the other item\'s MERGE_HEAD must survive untouched',
  );
  assert.equal(fs.existsSync(path.join(cwd, 'sync-root-blocked-other-produced.txt')), false, 'the drifted root\'s own content must NOT have landed on main');
  assert.equal(stateView(cwd).work['sync-root-blocked-other'].status, 'doing', 'a blocked sync-root must never touch the root item\'s status');
  const mergedDecisions = decisionsFor(cwd, 'sync-root-blocked-other').filter((e) => /merged/.test(e.payload?.text ?? ''));
  assert.equal(mergedDecisions.length, 0, 'must never record a "merged" decision for a merge that never actually completed');
});

test('sync-root outcome guard catches a publication Land refuses over an untracked collision and records unhandled-outcome friction', async () => {
  const cwd = initGitCwdMainFast();
  await makeDriftedRoot(cwd, 'sync-root-merge-failed', { verify: 'true' });

  // `git merge --no-commit --no-ff` can fail WITHOUT ever creating
  // MERGE_HEAD when an untracked file at the target checkout collides with a
  // DIRECTORY path the incoming branch needs to create. The collision path
  // must be the directory itself, never the leaf file the branch's own diff
  // introduces -- an untracked file at that leaf path would instead trip the
  // earlier dirty-tree refusal (isMainTreeClean's ownFileSet only ever
  // contains leaf paths), so this reaches landRunnerItem itself.
  gitAtCwd(cwd, ['checkout', 'fgw/sync-root-merge-failed']);
  fs.mkdirSync(path.join(cwd, 'sync-root-merge-failed-dir'), { recursive: true });
  fs.writeFileSync(path.join(cwd, 'sync-root-merge-failed-dir', 'leaf.txt'), 'from-branch\n');
  gitAtCwd(cwd, ['add', 'sync-root-merge-failed-dir/leaf.txt']);
  gitAtCwd(cwd, ['commit', '-q', '-m', 'branch adds a nested leaf file']);
  gitAtCwd(cwd, ['checkout', 'main']);

  // A stray untracked file already sitting at the exact directory path the
  // branch needs to create. Land never writes over it: its publication gate
  // refuses before the ref moves, an outcome sync-root does not handle by
  // name, never 'conflict'.
  fs.writeFileSync(path.join(cwd, 'sync-root-merge-failed-dir'), 'stray-untracked\n');

  const headBefore = gitHead(cwd);
  const data = await syncRoot(cwd, 'sync-root-merge-failed');
  assert.notEqual(data.outcome, 'synced', 'must never report success for an outcome it does not recognize');
  assert.equal(data.outcome, 'blocked');
  assert.equal(data.reason, 'main-checkout-dirty-overlap');

  assert.equal(gitHead(cwd), headBefore, 'main must be unchanged');
  assert.throws(
    () => gitAtCwd(cwd, ['rev-parse', '--verify', 'MERGE_HEAD']),
    'MERGE_HEAD must never have existed -- this was never a real conflict, git refused before staging anything',
  );
  assert.equal(fs.existsSync(path.join(cwd, 'sync-root-merge-failed-produced.txt')), false, 'the drifted root\'s own top-level content must NOT have landed on main');
  assert.equal(fs.readFileSync(path.join(cwd, 'sync-root-merge-failed-dir'), 'utf8'), 'stray-untracked\n', 'the stray untracked file must survive untouched');
  assert.equal(stateView(cwd).work['sync-root-merge-failed'].status, 'doing', 'a blocked sync-root must never touch the root item\'s status');

  const frictions = stateView(cwd).frictions?.['sync-root-merge-failed'] ?? [];
  const unhandledFriction = frictions.find((f) => f.errorClass === 'sync-root-unhandled-outcome');
  assert.ok(unhandledFriction, 'frictions must contain an entry with errorClass === "sync-root-unhandled-outcome"');
  assert.match(unhandledFriction.detail, /unrecognized outcome "main-checkout-dirty-overlap"/, 'friction detail names the outcome it refused to report as success');

  const mergedDecisions = decisionsFor(cwd, 'sync-root-merge-failed').filter((e) => /merged/.test(e.payload?.text ?? ''));
  assert.equal(mergedDecisions.length, 0, 'must never record a "merged" decision for a merge that never actually completed');
});

// ---------------------------------------------------------------------------
// merge list
// ---------------------------------------------------------------------------

const EMPTY_LIST = { ready: [], waiting: [], conflicts: [], mergeSets: [], blockedOnSync: [], strandedByResolvedRoot: [], mergeTier: {}, supersededOut: [], stepByItem: {}, tree: [] };

test('merge list on an empty store: empty ready/waiting/conflicts, no event appended', () => {
  const cwd = tmpCwdFast();
  const before = eventLines(cwd).length;
  assert.deepEqual(list(cwd), EMPTY_LIST);
  assert.equal(eventLines(cwd).length, before, 'merge list must not append any event');
});

test('merge list: a proposed item whose dep is already done is ready', async () => {
  const cwd = tmpCwdFast();
  // verify `true`: the bare sandbox has no package.json, so a default
  // 'npm test' verify would park the dep 'blocked' instead of delivering it.
  addItem(cwd, 'dep', { title: 'Dep' });
  // No real claim needed (no branch) -- straight todo -> awaiting-approval.
  assert.equal(moveOk(cwd, 'dep', 'awaiting-approval').status, 0);
  const approveResult = await approve(cwd, 'dep');
  assert.equal(approveResult.to, 'delivered', `expected dep to reach delivered, got: ${JSON.stringify(approveResult)}`);
  // merge list reads RESOLVED_STATUSES = {done, wontfix}: walk the rest of the chain.
  for (const to of ['retrospective', 'cleanup', 'done']) assert.equal(moveOk(cwd, 'dep', to).status, 0);
  addItem(cwd, 'leaf', { title: 'Leaf', deps: ['dep'] });
  toProposed(cwd, 'leaf');

  // Both items keep their entry stage: every move above only touches `status`.
  assert.deepEqual(list(cwd), {
    ...EMPTY_LIST,
    ready: ['leaf'],
    mergeTier: { leaf: 'root-to-main' },
    stepByItem: { dep: 'discovery', leaf: 'discovery' },
    tree: [{ id: 'leaf', title: 'Leaf', status: 'ready', children: [] }],
  });
});

test('merge list: a proposed item whose dep is NOT done waits, never ready', () => {
  const cwd = tmpCwdFast();
  assert.equal(addOk(cwd, 'dep').status, 0); // stays todo, at addOk's executing stage
  addItem(cwd, 'leaf', { title: 'Leaf', deps: ['dep'] });
  toProposed(cwd, 'leaf');

  assert.deepEqual(list(cwd), {
    ...EMPTY_LIST,
    waiting: ['leaf'],
    mergeTier: { leaf: 'root-to-main' },
    stepByItem: { dep: 'executing', leaf: 'discovery' },
    tree: [{ id: 'leaf', title: 'Leaf', status: 'waiting', children: [] }],
  });
});

test('merge list: two dep-clear proposed items sharing a footprint are excluded from ready and listed as conflicts', () => {
  const cwd = tmpCwdFast();
  addItem(cwd, 'a', { footprint: ['src/x.mjs'] });
  addItem(cwd, 'b', { footprint: ['src/x.mjs'] });
  toProposed(cwd, 'a');
  toProposed(cwd, 'b');
  const data = list(cwd);
  assert.deepEqual(data.ready, []);
  assert.deepEqual(data.conflicts, [{ a: 'a', b: 'b', shared: ['src/x.mjs'], suggestions: ['sequence', 'hoist', 're-slice'] }]);
});

test('merge list: items whose footprints contain one another (a directory and a file in it) are conflicts and leave ready; exact-match was the old rule', () => {
  const cwd = tmpCwdFast();
  addItem(cwd, 'dir', { footprint: ['src/state/'] });
  addItem(cwd, 'file', { footprint: ['src/state/frontier.mjs'] });
  addItem(cwd, 'apart', { footprint: ['docs/x.md'] });
  for (const id of ['dir', 'file', 'apart']) toProposed(cwd, id);
  const data = list(cwd);
  assert.deepEqual(data.ready, ['apart']);
  assert.deepEqual(data.conflicts, [{ a: 'dir', b: 'file', shared: ['src/state/'], suggestions: ['sequence', 'hoist', 're-slice'] }]);
});

// ---------------------------------------------------------------------------
// merge next
// ---------------------------------------------------------------------------

test('merge next with nothing ready and no blockedOnSync candidate reports nothing ready, attempts no merge, and carries no syncRoot key', async () => {
  const data = await next(tmpCwdFast());
  assert.deepEqual(data, { picked: null, reason: 'nothing ready to merge' });
});

test('merge next merges the single ready item through approve, and the item reaches delivered', async () => {
  const cwd = tmpCwdFast();
  addItem(cwd, 'solo', { title: 'Solo' });
  assert.equal(moveOk(cwd, 'solo', 'awaiting-approval').status, 0);

  const data = await next(cwd);
  assert.equal(data.picked, 'solo');
  assert.equal(data.approve.to, 'delivered', `expected the picked item to reach delivered: ${JSON.stringify(data)}`);
  assert.equal(stateView(cwd).work.solo.status, 'delivered');
});

// The picker SKIPS a provably Iron-Law-required candidate instead of
// returning it as "picked" and merging nothing -- the Iron Law reads only the
// item's own diff against the project's riskPaths classes, so this is decided before any merge is attempted. A SOLE ready item that
// trips the Iron Law is never attempted ("every ready item is blocked"), and
// when a second, non-blocked ready item also exists, THAT one gets picked.

test('merge next on a SOLE ready item that trips the Iron Law: skips it without attempting a merge, never auto-acknowledges', async () => {
  const cwd = initGitCwdMainFast();
  await makeRunnerProposedItemTouching(cwd, 'iron-next-item', 'src/runner/probe.mjs', { verify: 'test -f src/runner/probe.mjs' });

  const headBefore = gitHead(cwd);
  const data = await next(cwd);
  assert.equal(data.picked, null, 'the Iron-Law-required item must never be reported as picked -- it was never attempted');
  assert.equal(data.reason, 'every ready item is blocked');
  assert.deepEqual(data.skipped, [{ id: 'iron-next-item', reason: 'iron-law' }]);
  assert.ok(!('blocked' in data), 'blocked is for a real attempted-and-failed merge -- this candidate was never attempted');

  assert.equal(stateView(cwd).work['iron-next-item'].status, 'awaiting-approval', 'a skipped pick leaves the item exactly where it was');
  assert.equal(gitHead(cwd), headBefore, 'a skipped pick attempts no merge -- HEAD is unchanged');
  assert.match(gitAtCwd(cwd, ['for-each-ref', '--format=%(refname:short)', 'refs/heads/']), /fgw\/iron-next-item/, 'the branch survives -- nothing was merged or cleaned up');
});

test('merge next with one Iron-Law-required ready item AND one ordinary ready item: skips the first, picks and merges the other', async () => {
  const cwd = initGitCwdMainFast();
  await makeRunnerProposedItemTouching(cwd, 'iron-next-item', 'src/runner/probe.mjs', { verify: 'test -f src/runner/probe.mjs' });
  await makeRunnerProposedItem(cwd, 'ordinary-next-item', { verify: 'true' });

  const data = await next(cwd);
  assert.equal(data.picked, 'ordinary-next-item', 'the non-blocked ready item must be picked, not the Iron-Law one, regardless of rank order');
  assert.equal(data.approve.to, 'delivered');
  assert.deepEqual(data.skipped, [{ id: 'iron-next-item', reason: 'iron-law' }]);

  assert.equal(stateView(cwd).work['ordinary-next-item'].status, 'delivered');
  assert.equal(stateView(cwd).work['iron-next-item'].status, 'awaiting-approval', 'the skipped item is untouched -- still there for a human to acknowledge, next call');
});

test('merge next on a ready item whose merge waits for the owner\'s consent reports it blocked on merge-consent, naming the question, and merges nothing', async () => {
  const cwd = initGitCwdMainFast();
  await makeRunnerProposedItemTouching(cwd, 'consent-next-item', 'db/migrations/next.sql', { verify: 'test -f db/migrations/next.sql' });

  const headBefore = gitHead(cwd);
  // The MCP channel never consents, whoever this test process runs under.
  process.env.FGOS_CALLER_CHANNEL = 'mcp';
  let data;
  try {
    data = await next(cwd);
  } finally {
    delete process.env.FGOS_CALLER_CHANNEL;
  }
  assert.equal(data.picked, 'consent-next-item');
  assert.equal(data.blocked, 'merge-consent');
  assert.match(data.message, /\[merge-consent-missing\]/);
  assert.match(data.message, /q-[a-z0-9]+/, 'the report names the owner\'s question');
  assert.equal(stateView(cwd).work['consent-next-item'].status, 'awaiting-approval');
  assert.equal(gitHead(cwd), headBefore, 'nothing was merged');
});

// Before giving up, merge next tries the single top-ranked blockedOnSync root
// through sync-root. `picked` is the resolved root id on every real attempt,
// never null: `picked: null` is merge-loop's frontier-empty signal, which
// would silently swallow a real conflict as if nothing were wrong.

test('merge next auto-syncs a blockedOnSync root before giving up: drift clears, the now-ready item merges to delivered', async () => {
  const cwd = initGitCwdMainFast();
  await makeDriftedRootAwaitingApproval(cwd, 'auto-sync-happy', { verify: 'test -f auto-sync-happy-produced.txt' });

  const data = await next(cwd);
  assert.equal(data.syncRoot.id, 'auto-sync-happy');
  assert.equal(data.syncRoot.outcome, 'synced');
  assert.equal(data.picked, 'auto-sync-happy', `expected the synced root to be picked next: ${JSON.stringify(data)}`);
  assert.equal(data.approve.to, 'delivered', `expected the synced+ready item to reach delivered: ${JSON.stringify(data)}`);
  assert.ok(fs.existsSync(path.join(cwd, 'auto-sync-happy-produced.txt')), 'sync-root\'s merge must land on main before approve re-verifies');
  assert.equal(stateView(cwd).work['auto-sync-happy'].status, 'delivered');
});

test('merge next on a blockedOnSync root whose sync-root attempt hits a genuine conflict: picked is the root id, blocked, main untouched', async () => {
  const cwd = initGitCwdMainFast();
  await makeDriftedRoot(cwd, 'auto-sync-conflict', { verify: 'true' });
  // An unrelated main commit on the exact path the root's own commit touches.
  fs.writeFileSync(path.join(cwd, 'auto-sync-conflict-produced.txt'), 'conflicting main content\n');
  gitAtCwd(cwd, ['add', 'auto-sync-conflict-produced.txt']);
  gitAtCwd(cwd, ['commit', '-q', '-m', 'unrelated main edit that collides']);
  addItem(cwd, 'auto-sync-conflict-child', { title: 'child', parent: 'auto-sync-conflict' });
  assert.equal(moveOk(cwd, 'auto-sync-conflict', 'awaiting-approval', { skipReturnGuard: "test fixture setup, not exercising return's own guard" }).status, 0);
  commitPendingBeforeApprove(cwd, 'auto-sync-conflict');

  const headBefore = gitHead(cwd);
  const data = await next(cwd);
  assert.equal(data.picked, 'auto-sync-conflict');
  assert.equal(data.blocked, 'merge-conflict');
  assert.equal(data.syncRoot.outcome, 'blocked');
  assert.equal(data.syncRoot.reason, 'merge-conflict');

  assert.equal(gitHead(cwd), headBefore, 'main must be byte-for-byte unchanged after an aborted auto-sync');
  assert.equal(stateView(cwd).work['auto-sync-conflict'].status, 'awaiting-approval', 'a blocked sync must never touch the root item\'s own status');
});

test('merge next on a blockedOnSync root whose sync-root attempt hits a dirty main checkout: picked is the root id, blocked: dirty-tree, main untouched', async () => {
  const cwd = initGitCwdMainFast();
  await makeDriftedRootAwaitingApproval(cwd, 'auto-sync-dirty', { verify: 'true' });
  // auto-sync-dirty-produced.txt IS in this root's own branch diff —
  // re-dirtying that SAME path on main, uncommitted, after the state commits
  // is the own-file-set conflict the gate catches on the unattended path.
  fs.writeFileSync(path.join(cwd, 'auto-sync-dirty-produced.txt'), 'clobbered by another writer\n'); // never git add/commit

  const headBefore = gitHead(cwd);
  const data = await next(cwd);
  assert.equal(data.picked, 'auto-sync-dirty');
  assert.equal(data.blocked, 'dirty-tree');
  assert.match(data.message, /is not clean/);
  assert.equal(data.syncRoot.id, 'auto-sync-dirty');

  assert.equal(gitHead(cwd), headBefore, 'main must be byte-for-byte unchanged after a refused auto-sync');
  assert.equal(fs.readFileSync(path.join(cwd, 'auto-sync-dirty-produced.txt'), 'utf8'), 'clobbered by another writer\n', 'the uncommitted local change must survive untouched');
  assert.equal(stateView(cwd).work['auto-sync-dirty'].status, 'awaiting-approval', 'a blocked sync must never touch the root item\'s own status');
});
