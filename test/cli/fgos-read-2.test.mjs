// fgos-read.test.mjs -- phần "list, show, ready, triage, graph, rollup, stale, conflicts, goal, check" của bộ test CLI, tách nguyên văn
// từ test/cli/fgos.test.mjs (tsk-3um). Nội dung test không đổi, chỉ chỗ ở đổi.
// Bộ đồ nghề dùng chung nằm ở ./helpers/fgos-cli-harness.mjs.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import {
  ADD_BAD_FLAG_CASES,
  FGOS,
  REAL_REPO_ROOT,
  SUBMIT_BAD_FLAG_CASES,
  StoreError,
  addAdHocWorktree,
  addBareOrigin,
  addDiscovery,
  addOk,
  addOutcome,
  addWork,
  advanceThroughDiscoveryToPlanning,
  assert,
  coexistPath,
  commitFile,
  commitPending,
  commitPendingBeforeApprove,
  cutMemberBranch,
  docsIndexManifestPath,
  editWork,
  envelopeData,
  eventLines,
  execFileSync,
  fileURLToPath,
  fs,
  gitAtCwd,
  gitHead,
  initGitCwd,
  initGitCwdInSubdir,
  initGitCwdMain,
  initGitCwdWithWorktree,
  initHeadlessGitCwd,
  linkFgosBinInto,
  logPath,
  corruptEventStore,
  makeAlreadyCaughtUpItem,
  makeBlockedBranchItem,
  makeBlockedLeafItem,
  makeBlockedRunnerItem,
  makeDriftedRoot,
  makeFlatMember,
  makeLegacyProposedItem,
  makeMilestone,
  makeRunnerProposedItem,
  makeRunnerProposedItemTouching,
  makeRunnerProposedLeafItem,
  mkLocalDependency,
  moveStep,
  moveWork,
  os,
  path,
  rawTmpCwd,
  registerFlatMember,
  removeAdHocWorktree,
  run,
  spawnSync,
  stateView,
  tmpCwdFromTemplate,
  tmpLinkedWorktree,
  toDoneViaChain,
  toProposed,
  viewPath,
  writeAuthFailFake,
  writeCleanupTtlConfig,
  writeCreateFake,
  writeFakeGh,
  writeHangScript,
  writeMarkerFake,
  writeMergeSuccessFake,
  writeRunnerConfig,
  writeShortRunnerConfig,
  writeViewFake,
} from './helpers/fgos-cli-harness.mjs';


// tsk-56t D2: `list`/`ready`/etc. stay `store is not require` (a
// fresh non-worktree dir with no store is legitimately "not evaluated",
// not an error) — but a worktree-resident session that forgets `--dir`
// should not read that as "no open work" with zero signal. One
// object-shaped verb (`list`) and one array-shaped verb (`ready`, which
// returns a bare array via paginateVerbResult when unpaginated — the
// reason this is a stderr line, never a JSON field: JSON.stringify drops
// a named property set on an array).

test('list prints the current view as parseable envelope data, exit 0', () => {
  const cwd = tmpCwdFromTemplate();
  addOk(cwd, 'listed');
  const result = run(cwd, ['list']);
  assert.equal(result.status, 0);
  const data = envelopeData(result.stdout);
  assert.ok(data.work.listed);
});


test('goal is retired: the verb is unknown and nothing is written (the goal list lives behind fgos backlog query goal|goals)', () => {
  const cwd = tmpCwdFromTemplate();
  const before = eventLines(cwd).length;
  for (const args of [['goal', 'show'], ['goal', 'set', 'any-id']]) {
    const result = run(cwd, args);
    assert.equal(result.status, 4);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, /unknown verb "goal"/);
  }
  assert.equal(eventLines(cwd).length, before);
});


test('list shows size and the proposed status for the real CLI view, exit 0', () => {
  const cwd = tmpCwdFromTemplate();
  toProposed(cwd, 'listed-proposed');
  const result = run(cwd, ['list']);
  assert.equal(result.status, 0);
  const data = envelopeData(result.stdout);
  assert.equal(data.work['listed-proposed'].status, 'awaiting-approval');
  assert.equal(data.work['listed-proposed'].size, 'standard');
});


// --- `fgos ready` (phase-2-routing-5) ---

test('ready prints the frontier as parseable, machine-readable envelope data, exit 0', () => {
  const cwd = tmpCwdFromTemplate();
  addOk(cwd, 'freestanding');
  const result = run(cwd, ['ready']);
  assert.equal(result.status, 0);
  const data = envelopeData(result.stdout);
  assert.ok(Array.isArray(data));
  assert.equal(data.length, 1);
  assert.equal(data[0].id, 'freestanding');
});


test('ready excludes a todo item whose dep sits at proposed (proposed is not done): dep at proposed does NOT open dependent work', () => {
  const cwd = tmpCwdFromTemplate();
  toProposed(cwd, 'dep-in-proposed');
  const result = run(cwd, ['add', 'blocked-on-proposed', '--title', 'T', '--kind', 'task', '--risk', 'light', '--verify', 'x', '--deps', 'dep-in-proposed', '--description', 'tsk-535 fixture description.']);
  assert.equal(result.status, 0);

  const ready = envelopeData(run(cwd, ['ready']).stdout);
  assert.ok(!ready.some((item) => item.id === 'blocked-on-proposed'));
  assert.ok(!ready.some((item) => item.id === 'dep-in-proposed'));
});


test('ready opens a todo item once its dep reaches done (approved, not merely proposed)', () => {
  const cwd = tmpCwdFromTemplate();
  toProposed(cwd, 'dep-approved');
  assert.equal(toDoneViaChain(cwd, 'dep-approved').status, 0);
  assert.equal(
    run(cwd, ['add', 'unblocked-item', '--title', 'T', '--kind', 'task', '--risk', 'light', '--verify', 'x', '--deps', 'dep-approved', '--step', 'executing', '--description', 'tsk-535 fixture description.']).status,
    0,
  );

  const ready = envelopeData(run(cwd, ['ready']).stdout);
  assert.ok(ready.some((item) => item.id === 'unblocked-item'));
});


test('ready on a directory with no log at all returns an empty result, exit 0 (a read never initializes .fgos/)', () => {
  const cwd = rawTmpCwd();
  const result = run(cwd, ['ready']);
  assert.equal(result.status, 0);
  assert.deepEqual(envelopeData(result.stdout), []);
  assert.ok(!fs.existsSync(path.join(cwd, '.fgos')));
});


test('ready on a corrupt log is refused as corrupt-log, exit 5', () => {
  const cwd = tmpCwdFromTemplate();
  addOk(cwd, 'before-corruption-ready');
  corruptEventStore(cwd);

  const result = run(cwd, ['ready']);
  assert.equal(result.status, 5);
});


// --- tsk-4so D1: `ready --step` wiring (docs/history/execution-fanout/
// CONTEXT-tsk-4so.md) -- the flag existed in `frontier.mjs` since tsk-19j
// D9 but was silently swallowed by the CLI/store layer until now ---------

test('ready --step Divide returns only planning-stage items, not the default Execute frontier (tsk-qod D1/D2: Clarify no longer maps to any coding stage, so Divide is the demonstration step now)', () => {
  const cwd = tmpCwdFromTemplate();
  addOk(cwd, 'atplanning', { workflowStep: 'planning' });
  addOk(cwd, 'atexecuting', { workflowStep: 'executing' });

  const divide = envelopeData(run(cwd, ['ready', '--phase', 'plan']).stdout);
  assert.deepEqual(divide.map((i) => i.id), ['atplanning']);

  // tsk-qod D1/D2: `clarify` is retired as a coding stage entirely --
  // stageForStep(domain, 'Clarify') is undefined for coding now, so no
  // item (whatever its own `stage` field reads) can ever match this step.
  const clarify = envelopeData(run(cwd, ['ready', '--phase', 'clarify']).stdout);
  assert.deepEqual(clarify, []);
});


test('ready with no --step defaults to Execute, byte-identical to before --step wiring existed', () => {
  const cwd = tmpCwdFromTemplate();
  addOk(cwd, 'atdiscovery', { workflowStep: 'discovery' });
  addOk(cwd, 'atexecuting', { workflowStep: 'executing' });

  const bare = envelopeData(run(cwd, ['ready']).stdout);
  const explicitExecute = envelopeData(run(cwd, ['ready', '--phase', 'execute']).stdout);
  assert.deepEqual(bare.map((i) => i.id), ['atexecuting']);
  assert.deepEqual(bare, explicitExecute);
});


// --- pagination (str46-io-contract D5/D35): `ready`/`triage`/`evolve`/`list`
// opt in to --cursor/--limit; omitting both keeps every one of these verbs'
// default output byte-identical to before this cell (asserted throughout
// this file's existing `ready`/`triage`/`evolve`/`list` tests above, none of
// which pass --cursor/--limit) — this section only exercises the opt-in
// paginated shape through the real CLI binary.

test('ready --limit paginates through the real CLI binary: envelope data carries items+nextCursor, and the cursor round-trips into the remaining items', () => {
  const cwd = tmpCwdFromTemplate();
  addOk(cwd, 'page-a');
  addOk(cwd, 'page-b');
  addOk(cwd, 'page-c');

  const first = run(cwd, ['ready', '--limit', '1']);
  assert.equal(first.status, 0);
  const firstData = envelopeData(first.stdout);
  assert.deepEqual(Object.keys(firstData).sort(), ['items', 'nextCursor']);
  assert.equal(firstData.items.length, 1);
  assert.ok(typeof firstData.nextCursor === 'string' && firstData.nextCursor.length > 0);

  const second = run(cwd, ['ready', '--limit', '1', '--cursor', firstData.nextCursor]);
  assert.equal(second.status, 0);
  const secondData = envelopeData(second.stdout);
  assert.equal(secondData.items.length, 1);
  assert.notEqual(secondData.items[0].id, firstData.items[0].id);

  const third = run(cwd, ['ready', '--limit', '1', '--cursor', secondData.nextCursor]);
  const thirdData = envelopeData(third.stdout);
  assert.equal(thirdData.items.length, 1);
  assert.equal(thirdData.nextCursor, null);

  const allIds = [firstData.items[0].id, secondData.items[0].id, thirdData.items[0].id].sort();
  assert.deepEqual(allIds, ['page-a', 'page-b', 'page-c']);
});


test('ready with no --cursor/--limit still returns the bare frontier array, not the paginated shape (byte-identical default)', () => {
  const cwd = tmpCwdFromTemplate();
  addOk(cwd, 'unpaginated-item');
  const result = run(cwd, ['ready']);
  assert.equal(result.status, 0);
  const data = envelopeData(result.stdout);
  assert.ok(Array.isArray(data));
});


test('ready --cursor rejects a stale cursor (id no longer in the current frontier) as validation, exit 4, message states the restart remedy', () => {
  const cwd = tmpCwdFromTemplate();
  addOk(cwd, 'only-item');
  const staleCursor = Buffer.from(JSON.stringify({ order: 'ready-v1', lastId: 'never-existed' }), 'utf8').toString('base64');
  const result = run(cwd, ['ready', '--cursor', staleCursor]);
  assert.equal(result.status, 4);
  assert.match(result.stderr, /re-issue the call without --cursor/);
});


