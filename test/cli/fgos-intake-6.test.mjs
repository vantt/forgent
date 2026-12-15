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


// --- settlement channel role attribution (phase-3-compound-learning-5,
// S3-closeout) — real CLI call sites stamp `role` per vision §8: the
// `move`/`answer` verbs are always a human at the keyboard; `discover` is
// the sync, session-driven call site (the async runner sweep is 'runner',
// covered at the runner unit-test layer). ---------------------------------

test('answer via the real CLI stamps role "human" on the event payload and folds into an "answer" settlement', () => {
  const cwd = tmpCwdFromTemplate();
  addOk(cwd, 'answer-actor-item');
  run(cwd, ['move', 'answer-actor-item', '--to', 'doing']);
  run(cwd, ['ask', 'answer-actor-item', '--text', VALID_ASK_TEXT]);

  const result = run(cwd, ['answer', 'answer-actor-item', '--text', 'OAuth']);
  assert.equal(result.status, 0);

  const lines = eventLines(cwd);
  const lastEvent = JSON.parse(lines[lines.length - 1]);
  assert.equal(lastEvent.payload.role, 'human');

  const view = stateView(cwd);
  assert.equal(view.settlements['answer-actor-item'].length, 1);
  assert.equal(view.settlements['answer-actor-item'][0].kind, 'answer');
  assert.equal(view.settlements['answer-actor-item'][0].role, 'human');
});


test('move to done via the real CLI stamps role "human" on the event payload and folds into a "close" settlement', () => {
  const cwd = tmpCwdFromTemplate();
  toProposed(cwd, 'close-actor-item');

  for (const to of ['delivered', 'retrospective', 'cleanup']) assert.equal(run(cwd, ['move', 'close-actor-item', '--to', to]).status, 0);
  const result = run(cwd, ['move', 'close-actor-item', '--to', 'done']);
  assert.equal(result.status, 0);

  const lines = eventLines(cwd);
  const lastEvent = JSON.parse(lines[lines.length - 1]);
  assert.equal(lastEvent.payload.role, 'human');

  const view = stateView(cwd);
  assert.equal(view.settlements['close-actor-item'].length, 1);
  assert.equal(view.settlements['close-actor-item'][0].kind, 'close');
  assert.equal(view.settlements['close-actor-item'][0].role, 'human');
});
