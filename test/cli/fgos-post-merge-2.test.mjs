// fgos-post-merge.test.mjs -- phần "catchup, cleanup, retrospective, docs-index" của bộ test CLI, tách nguyên văn
// từ test/cli/fgos.test.mjs (tsk-3um). Nội dung test không đổi, chỉ chỗ ở đổi.
// Bộ đồ nghề dùng chung nằm ở ./helpers/fgos-cli-harness.mjs.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import {
  ADD_BAD_FLAG_CASES,
  FGOS,
  REAL_REPO_ROOT,
  StoreError,
  addAdHocWorktree,
  addBareOrigin,
  addDiscovery,
  addOk,
  moveOk,
  addWork,
  assert,
  coexistPath,
  commitFile,
  commitPending,
  commitPendingBeforeApprove,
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
  makeBlockedBranchItem,
  makeDriftedRoot,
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
  removeAdHocWorktree,
  run,
  spawnSync,
  stateView,
  tmpCwdFromTemplate,
  tmpLinkedWorktree,
  toDoneViaChain,
  viewPath,
  writeAuthFailFake,
  writeCleanupTtlConfig,
  writeCreateFake,
  writeFakeGh,
  writeHangScript,
  writeMarkerFake,
  writeMergeSuccessFake,
  writeShortRunnerConfig,
  writeViewFake,
} from './helpers/fgos-cli-harness.mjs';



test('a corrupt trailing line in the event log is reported as corrupt-log, exit 5', () => {
  const cwd = tmpCwdFromTemplate();
  addOk(cwd, 'before-corruption');
  corruptEventStore(cwd);

  const result = run(cwd, ['merge', 'list']);
  assert.equal(result.status, 5);
});


test('an unknown verb is rejected as validation, exit 4, printing no stdout envelope, and its usage lists the verbs of the surface', () => {
  const cwd = tmpCwdFromTemplate();
  const result = run(cwd, ['bogus-verb']);
  assert.equal(result.status, 4);
  // O1: the error path never prints a fgos.v1 envelope on stdout — diagnostics
  // go to stderr only, so a consumer can trust "stdout parses" as "success".
  assert.equal(result.stdout, '', 'a failing verb prints no stdout envelope');
  assert.throws(() => JSON.parse(result.stdout), 'stdout is not parseable JSON on the error path');
  // The usage line names every verb of the surface (the route table's selectors), not a hand-kept subset.
  const listed = /Usage: fgos <([^>]*)> \.\.\./.exec(result.stderr)?.[1].split('|') ?? [];
  const routes = JSON.parse(fs.readFileSync(new URL('../../packages/host-runtime/contracts/command-routes.json', import.meta.url), 'utf8'));
  assert.deepEqual([...listed].sort(), Object.keys(routes).sort());
});


test('the retired preflight verb is an unknown verb: exit 4 and no stdout envelope', () => {
  const cwd = tmpCwdFromTemplate();
  // boundary: the host's verb routing answers an unknown verb; no lower layer sees the selector table.
  const result = run(cwd, ['preflight']);
  assert.equal(result.status, 4);
  assert.equal(result.stdout, '');
  assert.match(result.stderr, /unknown verb "preflight"/);
});

