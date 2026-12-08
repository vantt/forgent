// The owning proof of the plan a lead or planner head belongs to: the name rule (project handle prefix plus a unique
// prefix of a live plan directory), the footprint read from the trunk tip and never from the working file, and a plan
// that is done or withdrawn never makes a name ambiguous.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { discussionOfHead, HeadPlanError, isPlanHeadName, planOfHead, taskOfHead } from '../../src/session-host/head-plan.mjs';

const planText = (status, footprint) => `---\ncontract: plan-v1\nstatus: ${status}\nfootprint:\n${footprint.map((f) => `  - ${f}`).join('\n')}\n---\n# plan\n`;

/** A real repository whose trunk tip holds the given plans (dir -> [status, footprint]); returns its root. */
function repoWith(t, plans) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-head-plan-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const git = (...args) => execFileSync('git', ['-C', root, '-c', 'user.name=t', '-c', 'user.email=t@t', ...args], { encoding: 'utf8' });
  git('init', '-q', '-b', 'main');
  for (const [dir, [status, footprint]] of Object.entries(plans)) {
    fs.mkdirSync(path.join(root, 'plans', dir), { recursive: true });
    fs.writeFileSync(path.join(root, 'plans', dir, 'plan.md'), planText(status, footprint));
  }
  git('add', '-A');
  git('commit', '-q', '-m', 'plans');
  return root;
}

test('a lead name resolves to its plan directory and the footprint of its plan.md at the trunk tip', async (t) => {
  const root = repoWith(t, { '261118-1045-project-supervisor': ['running', ['src/a/**', 'docs/x.md']], '261118-1100-other-thing': ['ready', ['src/b/**']] });
  const found = await planOfHead(root, 'lead', 'projectx-261118-1045-project-sup', { handle: 'projectx' });
  assert.deepEqual(found, { dir: '261118-1045-project-supervisor', status: 'running', footprint: ['src/a/**', 'docs/x.md'] });
  const planner = await planOfHead(root, 'planner', 'projectx-261118-1100', { handle: 'projectx' });
  assert.equal(planner.dir, '261118-1100-other-thing');
});

test('the footprint is the trunk tip one: an edited working plan.md changes nothing', async (t) => {
  const root = repoWith(t, { '261118-1045-p': ['running', ['src/a/**']] });
  fs.writeFileSync(path.join(root, 'plans', '261118-1045-p', 'plan.md'), planText('running', ['.', '.git/**']));
  const found = await planOfHead(root, 'lead', 'proj-261118-1045-p', { handle: 'proj' });
  assert.deepEqual(found.footprint, ['src/a/**']);
});

test('a done or withdrawn plan never makes a name ambiguous, two live ones do, and no live one is not found', async (t) => {
  const root = repoWith(t, { '261118-1000-a-old': ['done', ['x']], '261118-1000-a-new': ['draft', ['y']], '261118-2000-b-one': ['ready', ['p']], '261118-2000-b-two': ['running', ['q']], '261118-3000-c': ['withdrawn', ['z']] });
  const ports = { handle: 'proj' };
  assert.equal((await planOfHead(root, 'lead', 'proj-261118-1000', ports)).dir, '261118-1000-a-new');
  await assert.rejects(planOfHead(root, 'lead', 'proj-261118-2000', ports), (err) => err instanceof HeadPlanError && err.code === 'plan-ambiguous' && /b-one, .*b-two/.test(err.message));
  await assert.rejects(planOfHead(root, 'lead', 'proj-261118-3000', ports), (err) => err.code === 'plan-not-found');
  await assert.rejects(planOfHead(root, 'lead', 'proj-999999', ports), (err) => err.code === 'plan-not-found');
});

test('a lead still resolves the one plan its land just closed as done, never a withdrawn one, and two closed ones are not guessed between', async (t) => {
  const root = repoWith(t, { '261118-1000-a-closed': ['done', ['x/**']], '261118-2000-b-gone': ['withdrawn', ['y']], '261118-3000-c-old': ['done', ['p']], '261118-3000-c-older': ['done', ['q']] });
  const ports = { handle: 'proj' };
  assert.deepEqual(await planOfHead(root, 'lead', 'proj-261118-1000', ports), { dir: '261118-1000-a-closed', status: 'done', footprint: ['x/**'] });
  await assert.rejects(planOfHead(root, 'lead', 'proj-261118-2000', ports), (err) => err.code === 'plan-not-found');
  await assert.rejects(planOfHead(root, 'lead', 'proj-261118-3000', ports), (err) => err.code === 'plan-not-found');
});

test('a persona that owns no plan, or a name of another project, is not found', async (t) => {
  const root = repoWith(t, { '261118-1045-p': ['running', ['a']] });
  await assert.rejects(planOfHead(root, 'secretary', 'proj-261118-1045', { handle: 'proj' }), (err) => err.code === 'plan-not-found');
  await assert.rejects(planOfHead(root, 'lead', 'zzz-261118-1045', { handle: 'proj' }), (err) => err.code === 'plan-not-found');
  assert.equal(isPlanHeadName(root, 'lead', 'proj-x', { handle: 'proj' }), true);
  assert.equal(isPlanHeadName(root, 'shaper', 'proj-x', { handle: 'proj' }), false);
  assert.equal(isPlanHeadName(root, 'lead', 'zzz-x', { handle: 'proj' }), false);
});

test('the project handle is cut to the name prefix limit like the portfolio writes it', async (t) => {
  const root = repoWith(t, { '261118-1045-p': ['running', ['a']] });
  assert.equal((await planOfHead(root, 'lead', 'forgentp-261118-1045', { handle: 'forgentproject' })).dir, '261118-1045-p');
});

test('without an injected handle the Identity project handle of project.json names the heads, not the folder name', async (t) => {
  const root = repoWith(t, { '261118-1045-p': ['running', ['a']] });
  fs.mkdirSync(path.join(root, '.fgos'), { recursive: true });
  fs.writeFileSync(path.join(root, '.fgos', 'project.json'), JSON.stringify({ v: 1, projectId: '0123456789abcdef0123456789abcdef', handle: 'forgent', createdAt: '2026-10-24T00:00:00.000Z' }));
  assert.equal((await planOfHead(root, 'lead', 'forgent-261118-1045')).dir, '261118-1045-p');
  assert.equal(isPlanHeadName(root, 'lead', 'forgent-x'), true);
  assert.equal(isPlanHeadName(root, 'lead', `${path.basename(root)}-x`), false);
});

test('a project with no minted handle resolves no head name', async (t) => {
  const root = repoWith(t, { '261118-1045-p': ['running', ['a']] });
  await assert.rejects(planOfHead(root, 'lead', 'forgent-261118-1045'), (err) => err instanceof HeadPlanError && err.code === 'plan-not-found' && /no minted handle/.test(err.message));
});

/** Feature directories (name -> has DISCUSSION.md) under a root, written into a scratch project. */
function discussionsIn(t, tree) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-head-disc-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  for (const [dir, has] of Object.entries(tree)) {
    fs.mkdirSync(path.join(root, dir), { recursive: true });
    if (has) fs.writeFileSync(path.join(root, dir, 'DISCUSSION.md'), '# d\n');
  }
  return root;
}

test('a discussion directory resolves by its topic, with or without the handle prefix, and keeps its id-named path', (t) => {
  const root = discussionsIn(t, { 'plans/discussions/ds-abcdefghij-account-lease': true, 'plans/discussions/ds-klmnopqrst-execution-fanout': true, 'plans/discussions/ds-uvwxyzabcd-no-file': false });
  const ports = { handle: 'proj' };
  const want = { kind: 'discussion', dir: 'ds-abcdefghij-account-lease', path: 'plans/discussions/ds-abcdefghij-account-lease/DISCUSSION.md' };
  assert.deepEqual(discussionOfHead(root, 'planner', 'proj-account-lease', ports), want);
  assert.deepEqual(discussionOfHead(root, 'shaper', 'account', ports), want);
  assert.deepEqual(discussionOfHead(root, 'shaper', 'ds-abcdefghij', ports), want);
  assert.throws(() => discussionOfHead(root, 'shaper', 'no-file', ports), { code: 'discussion-not-found' });
});

test('an unbound discussion name is not found, a prefix of two is ambiguous, an exact name wins over longer ones', (t) => {
  const root = discussionsIn(t, { 'plans/discussions/ds-aaaaaaaaaa-dispatch-a': true, 'plans/discussions/ds-bbbbbbbbbb-dispatch-b': true, 'plans/discussions/ds-cccccccccc-fan': true, 'plans/discussions/ds-dddddddddd-fan-out': true });
  const ports = { handle: 'proj' };
  assert.throws(() => discussionOfHead(root, 'planner', 'zzz', ports), (err) => err instanceof HeadPlanError && err.code === 'discussion-not-found');
  assert.throws(() => discussionOfHead(root, 'planner', 'dispatch', ports), { code: 'task-ambiguous' });
  assert.equal(discussionOfHead(root, 'planner', 'fan', ports).dir, 'ds-cccccccccc-fan');
});

test('taskOfHead binds a lead to its plan, a planner to its discussion, and a secretary or supervisor to nothing; the item\'s domain comes along only when its frontmatter names one', async (t) => {
  const root = repoWith(t, { '261118-1045-p': ['running', ['src/a/**']] });
  fs.mkdirSync(path.join(root, 'plans', 'discussions', 'ds-aaaaaaaaaa-feat'), { recursive: true });
  fs.writeFileSync(path.join(root, 'plans', 'discussions', 'ds-aaaaaaaaaa-feat', 'DISCUSSION.md'), '# d\n');
  const ports = { handle: 'proj' };
  assert.deepEqual(await taskOfHead(root, 'lead', 'proj-261118-1045', ports), { kind: 'plan', dir: '261118-1045-p', path: 'plans/261118-1045-p/plan.md', footprint: ['src/a/**'] });
  assert.equal((await taskOfHead(root, 'planner', 'feat', ports)).path, 'plans/discussions/ds-aaaaaaaaaa-feat/DISCUSSION.md');
  assert.equal(await taskOfHead(root, 'secretary', 'miu', ports), null);
  assert.equal(await taskOfHead(root, 'supervisor', 'sv', ports), null);
  await assert.rejects(taskOfHead(root, 'lead', 'proj-999', ports), { code: 'plan-not-found' });

  const withDomain = repoWith(t, { '261118-1200-q': ['running', ['src/q/**']] });
  const planFile = path.join(withDomain, 'plans', '261118-1200-q', 'plan.md');
  fs.writeFileSync(planFile, fs.readFileSync(planFile, 'utf8').replace('status: running\n', 'status: running\ndomain: coding\n'));
  execFileSync('git', ['-C', withDomain, '-c', 'user.name=t', '-c', 'user.email=t@t', 'commit', '-qam', 'domain']);
  assert.equal((await taskOfHead(withDomain, 'lead', 'proj-261118-1200', ports)).domain, 'coding');
  fs.mkdirSync(path.join(withDomain, 'plans', 'discussions', 'ds-bbbbbbbbbb-topic'), { recursive: true });
  fs.writeFileSync(path.join(withDomain, 'plans', 'discussions', 'ds-bbbbbbbbbb-topic', 'DISCUSSION.md'), '---\nid: ds-bbbbbbbbbb\ndomain: marketing\n---\n# d\n');
  assert.equal((await taskOfHead(withDomain, 'shaper', 'topic', ports)).domain, 'marketing');
  assert.equal('domain' in (await taskOfHead(root, 'planner', 'feat', ports)), false);
});

test('a planner whose name matches no discussion binds to the draft plan it names, and to no plan of any other status', async (t) => {
  const root = discussionsIn(t, {});
  const texts = { '261118-1300-drafty': planText('draft', ['src/d/**']), '261118-1400-readyish': planText('ready', ['src/r/**']) };
  const ports = { handle: 'proj', listPlanDirs: async () => Object.keys(texts), readPlan: async (_root, dir) => texts[dir] ?? null };
  assert.deepEqual(await taskOfHead(root, 'planner', 'proj-261118-1300', ports), { kind: 'plan', dir: '261118-1300-drafty', path: 'plans/261118-1300-drafty/plan.md', footprint: ['src/d/**'] });
  await assert.rejects(taskOfHead(root, 'planner', 'proj-261118-1400', ports), { code: 'discussion-not-found' });
  await assert.rejects(taskOfHead(root, 'planner', 'proj-261118-9999', ports), { code: 'discussion-not-found' });
  await assert.rejects(taskOfHead(root, 'shaper', 'proj-261118-1300', ports), { code: 'discussion-not-found' });
});

test('a planner name that matches several plans is plan-ambiguous, not discussion-not-found', async (t) => {
  const root = discussionsIn(t, {});
  const texts = { '261118-1300-one': planText('draft', ['src/a/**']), '261118-1300-two': planText('draft', ['src/b/**']) };
  const ports = { handle: 'proj', listPlanDirs: async () => Object.keys(texts), readPlan: async (_root, dir) => texts[dir] ?? null };
  await assert.rejects(taskOfHead(root, 'planner', 'proj-261118-1300', ports), { code: 'plan-ambiguous' });
});

test('a discussion that exists only on its branch tip resolves by its full name, and an absent one is still discussion-not-found', (t) => {
  const root = repoWith(t, { '261118-1045-p': ['running', ['src/a/**']] });
  const git = (...args) => execFileSync('git', ['-C', root, '-c', 'user.name=t', '-c', 'user.email=t@t', ...args], { encoding: 'utf8' });
  const dir = 'ds-abcdefghij-branch-only';
  git('checkout', '-q', '-b', `discussion/${dir}`);
  fs.mkdirSync(path.join(root, 'plans', 'discussions', dir), { recursive: true });
  fs.writeFileSync(path.join(root, 'plans', 'discussions', dir, 'DISCUSSION.md'), '---\nid: ds-abcdefghij\ndomain: coding\n---\n# d\n');
  git('add', '-A');
  git('commit', '-q', '-m', 'discussion');
  git('checkout', '-q', 'main');
  assert.equal(fs.existsSync(path.join(root, 'plans', 'discussions', dir)), false);
  const ports = { handle: 'proj', branch: `discussion/${dir}` };
  assert.deepEqual(discussionOfHead(root, 'shaper', 'proj-branch-only', ports), { kind: 'discussion', dir, path: `plans/discussions/${dir}/DISCUSSION.md`, domain: 'coding' });
  assert.throws(() => discussionOfHead(root, 'shaper', 'proj-branch-only', { handle: 'proj' }), { code: 'discussion-not-found' });
  assert.throws(() => discussionOfHead(root, 'shaper', 'x', { handle: 'proj', branch: 'discussion/ds-abcdefghij-other' }), { code: 'discussion-not-found' });
  assert.throws(() => discussionOfHead(root, 'shaper', 'x', { handle: 'proj', branch: 'discussion/ds-abcdefghij-branch' }), { code: 'discussion-not-found' });
});

test('a branch discussion that does not belong to the head name is refused land-branch-not-own', () => {
  const dir = 'ds-abcdefghij-branch-only';
  const ports = { handle: 'proj', branch: `discussion/${dir}`, listDiscussionDirs: () => [dir], readDiscussion: () => null };
  assert.equal(discussionOfHead('/nowhere', 'shaper', 'proj-branch-only', ports).dir, dir);
  assert.equal(discussionOfHead('/nowhere', 'shaper', dir, ports).dir, dir);
  assert.throws(() => discussionOfHead('/nowhere', 'shaper', 'proj-another-topic', ports), { code: 'land-branch-not-own' });
});

test('a shaper whose name is a unique prefix of its discussion topic lands its own branch, and never another shaper\'s', () => {
  const own = 'ds-abcdefghij-branch-only';
  const other = 'ds-klmnopqrst-branch-else';
  const readDiscussion = () => null;
  const both = (branch) => ({ handle: 'proj', branch: `discussion/${branch}`, listDiscussionDirs: () => [own, other], readDiscussion });
  assert.equal(discussionOfHead('/nowhere', 'shaper', 'proj-branch-o', both(own)).dir, own);
  assert.equal(discussionOfHead('/nowhere', 'shaper', 'proj-ds-abcdef', both(own)).dir, own);
  assert.throws(() => discussionOfHead('/nowhere', 'shaper', 'proj-branch-o', both(other)), { code: 'land-branch-not-own' });
  assert.throws(() => discussionOfHead('/nowhere', 'shaper', 'proj-branch', both(own)), { code: 'task-ambiguous' });
});

/** A checkout whose plans/backlog holds the given row files (name -> text). */
function backlogIn(t, files) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-head-plan-backlog-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  fs.mkdirSync(path.join(root, 'plans', 'backlog'), { recursive: true });
  for (const [name, text] of Object.entries(files)) fs.writeFileSync(path.join(root, 'plans', 'backlog', name), text);
  return root;
}

test('a planner name that is a backlog row id binds to that row file, with or without the handle prefix, and a discussion name is unaffected', (t) => {
  const root = backlogIn(t, { 'p-abcdefghij-some-row.md': '# row\n', 'p-klmnopqrst-other.md': '---\ndomain: coding\n---\n# row\n' });
  const ports = { handle: 'proj' };
  const want = { kind: 'backlog', dir: 'p-abcdefghij', path: 'plans/backlog/p-abcdefghij-some-row.md' };
  assert.deepEqual(discussionOfHead(root, 'planner', 'p-abcdefghij', ports), want);
  assert.deepEqual(discussionOfHead(root, 'planner', 'proj-p-abcdefghij', ports), want);
  assert.deepEqual(discussionOfHead(root, 'planner', 'p-klmnopqrst', ports), { kind: 'backlog', dir: 'p-klmnopqrst', path: 'plans/backlog/p-klmnopqrst-other.md', domain: 'coding' });
  fs.mkdirSync(path.join(root, 'plans', 'discussions', 'p-topic'), { recursive: true });
  fs.writeFileSync(path.join(root, 'plans', 'discussions', 'p-topic', 'DISCUSSION.md'), '# d\n');
  assert.equal(discussionOfHead(root, 'planner', 'p-topic', ports).kind, 'discussion');
});

test('a backlog row name with no row is row-not-found, two files of one id are task-ambiguous, and a shaper is refused row-not-shapeable', async (t) => {
  const root = backlogIn(t, { 'p-abcdefghij-a.md': '# a\n', 'p-abcdefghij-b.md': '# b\n' });
  const ports = { handle: 'proj' };
  assert.throws(() => discussionOfHead(root, 'planner', 'p-zzzzzzzzzz', ports), { code: 'row-not-found' });
  assert.throws(() => discussionOfHead(root, 'planner', 'p-abcdefghij', ports), { code: 'task-ambiguous' });
  assert.throws(() => discussionOfHead(root, 'shaper', 'p-abcdefghij', ports), { code: 'row-not-shapeable' });
  const one = await taskOfHead(root, 'planner', 'p-abcdefghij', Object.assign({}, ports, { listBacklogRows: () => ['p-abcdefghij-a.md'] }));
  assert.deepEqual(one, { kind: 'backlog', dir: 'p-abcdefghij', path: 'plans/backlog/p-abcdefghij-a.md' });
});
