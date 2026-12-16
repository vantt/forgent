// fgos-disconnected-worktree-guard.test.mjs -- regression coverage for the
// dataDir()-level guard added in docs/history/agent-coordination-state-root
// (coord_state_root_rfc_20260909): a worktree made OUTSIDE fgOS's own
// lifecycle (a plain `git worktree add`, never `fgos pick`/`take`'s
// `createWorktree` (ADR0020-stripped)) can carry a real, git-tracked, but frozen-at-branch-point
// `.fgos/` snapshot. Because that snapshot physically exists, the
// pre-existing `store require` ENOENT guard never fires, and a
// mutatesStore: true verb run there without `--dir` would silently
// read/write that disconnected snapshot instead of the live main store.
//
// The admission rule itself (which calls from which checkout are admitted or
// refused, and why) is owned by the tests of
// `packages/git/rust/src/store_admission.rs`, and its wiring into every native
// verb (a frozen store refused, `--dir` resolved, a subdirectory acting on its
// project) by `apps/fgos/src/invocation_doors.rs`; which invocation of which
// verb mutates the store is owned by
// `test/rust-host/fixtures/store-declaration-vectors.json`. No verb runs in the
// Node payload any more, so this file keeps only the invocation-root cases below
// through the real CLI.

import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  execFileSync,
  fs,
  path,
  run,
  tmpCwd,
} from './helpers/fgos-cli-harness.mjs';
import { activateGitFixture } from '../helpers/git-fixture.mjs';

// A real main checkout whose `.fgos/` is committed into HEAD -- mirrors this
// product repo's own convention (`.fgos/events.jsonl` and friends are
// git-tracked, not gitignored), the exact precondition that makes a plain
// `git worktree add` check out a real (not symlinked, not stripped) `.fgos/`
// copy into the new worktree.
function initGitCwdMainWithCommittedFgos() {
  const cwd = tmpCwd(); // bootstraps .fgos/ via a real `fgos init`
  execFileSync('git', ['init', '-q', '-b', 'main'], { cwd });
  execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd });
  execFileSync('git', ['config', 'user.name', 'Test'], { cwd });
  fs.writeFileSync(path.join(cwd, '.gitignore'), '.fgos/cache/\n.fgos/runtime/\n.fgos/logs/\n.fgos/locks/\n.fgos/*.lock\n');
  fs.writeFileSync(path.join(cwd, 'seed.txt'), 'seed\n');
  execFileSync('git', ['add', '-A'], { cwd });
  execFileSync('git', ['commit', '-q', '-m', 'seed with committed .fgos'], { cwd });
  activateGitFixture(cwd);
  return cwd;
}

// --- Invocation root ---------------------------------------------------

test('invocation root: init from a subdirectory of a repository is refused naming the top level, creating nothing', () => {
  const cwd = initGitCwdMainWithCommittedFgos();
  const docs = path.join(cwd, 'docs');
  fs.mkdirSync(docs);
  const result = run(docs, ['init']);
  assert.equal(result.status, 4, result.stderr);
  assert.match(result.stderr, /top level/);
  assert.match(result.stderr, new RegExp(fs.realpathSync(cwd).replace(/[.*+?^${}()|[\]\\]/g, '\\$&')));
  assert.equal(fs.existsSync(path.join(docs, '.fgos')), false);
});

test('invocation root: main-checkout-reset --dir naming another repository is refused before anything is read', () => {
  const main = initGitCwdMainWithCommittedFgos();
  const other = initGitCwdMainWithCommittedFgos();
  const result = run(main, ['main-checkout-reset', '--sha', 'HEAD', '--dir', other]);
  assert.equal(result.status, 4, result.stderr);
  assert.match(result.stderr, /not the main checkout/);
});
