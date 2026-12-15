// fgos-intake.test.mjs -- phần "add, submit, move, decision, ask, answer, ask/answer" của bộ test CLI, tách nguyên văn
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
  addOutcome,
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
  tmpCwd,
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
  writeShortRunnerConfig,
  writeViewFake,
} from './helpers/fgos-cli-harness.mjs';


// tsk-4fu-2: store require guard (command-registry.mjs) — a
// state-write verb no longer silently auto-vivifies `.fgos/` via
// creating a store itself when it's missing; it refuses instead.

// --- `fgos ask`/`fgos answer` (async-human-gate-3): the human-gate round-trip ---
//
// e2e per D5/D6/D7: `ask` parks a work item into `awaiting-human` carrying
// the question; while parked, `ready` must exclude it (D6) and `list` must
// surface it — status + its question, via the existing view.gates fold, no
// new formatter (D7); `answer` records the answer and resumes the item to
// `todo`, at which point it is actionable again (back in `ready`).

const VALID_ASK_TEXT = `## Chuyện gì đang xảy ra

We need to decide on the authentication mechanism for the application endpoints.

## Nguyên nhân

The chosen mechanism determines security requirements and user authentication flows.

## Các lựa chọn

(a) giữ cách hiện tại; (b) đổi sang cách đã đề xuất ở trên.

## Khuyến nghị

(b), vì nó giải quyết đúng vấn đề đã nêu.

## Phạm vi của câu trả lời

Đồng ý chỉ cho phép làm đúng thay đổi này, không gì thêm.`;


test('decision logs one event and appears in the view, exit 0', () => {
  const cwd = tmpCwd();
  run(cwd, ['init']);
  const before = eventLines(cwd).length;
  const result = run(cwd, ['decision', '--text', 'locked D5 naming', '--rationale', 'avoids a naming collision with an existing verb', '--relation', 'none']);
  assert.equal(result.status, 0);
  assert.equal(eventLines(cwd).length, before + 1);
  assert.equal(stateView(cwd).decisions.length, 1);
  assert.equal(stateView(cwd).decisions[0].text, 'locked D5 naming');
  assert.equal(stateView(cwd).decisions[0].rationale, 'avoids a naming collision with an existing verb');
  // source defaults to 'session' when omitted (tsk-63c D3)
  assert.equal(stateView(cwd).decisions[0].source, 'session');
});


test('decision without --text is rejected as validation, exit 4, no event written', () => {
  const cwd = tmpCwd();
  run(cwd, ['init']);
  const before = eventLines(cwd).length;
  const result = run(cwd, ['decision']);
  assert.equal(result.status, 4);
  assert.equal(eventLines(cwd).length, before);
});


// tsk-63c D2: rationale is required on `decision`, mirroring bee's own
// throw-if-blank rule -- --text alone is no longer sufficient.
test('decision without --rationale is rejected as validation, exit 4, no event written', () => {
  const cwd = tmpCwd();
  run(cwd, ['init']);
  const before = eventLines(cwd).length;
  const result = run(cwd, ['decision', '--text', 'locked D5 naming']);
  assert.equal(result.status, 4);
  assert.equal(eventLines(cwd).length, before);
});


// tsk-63c D1/D3: alternatives/source are optional free text, and an explicit
// --source overrides the 'session' default.
test('decision with --alternatives, --source, and --id folds all fields, exit 0', () => {
  const cwd = tmpCwd();
  addOk(cwd, 'item-a');
  const before = eventLines(cwd).length;
  const result = run(cwd, [
    'decision',
    '--text', 'chose option B',
    '--rationale', 'option B has no external dependency',
    '--alternatives', 'option A was rejected -- needs a new package',
    '--source', 'human',
    '--id', 'item-a',
    '--relation', 'none',
  ]);
  assert.equal(result.status, 0);
  assert.equal(eventLines(cwd).length, before + 1);
  const view = stateView(cwd);
  const logged = view.decisions.at(-1);
  assert.equal(logged.alternatives, 'option A was rejected -- needs a new package');
  assert.equal(logged.source, 'human');
  assert.equal(logged.id, 'item-a');
  assert.equal(view.decisionsById['item-a'].length, 1);
  assert.equal(view.decisionsById['item-a'][0].text, 'chose option B');
});
