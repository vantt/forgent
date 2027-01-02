import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { windowsGap } from '../cli/helpers/windows-gaps.mjs';

const sourceRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const hookSource = fs.readFileSync(path.join(sourceRoot, '.githooks/pre-commit'), 'utf8');
// The root guard asks the real Convention host, so the fixture's default host is the built one
// (FGOS_HOST_BIN as `npm test` stages it, else this checkout's debug build); a case that needs another
// answer names its own host.
const builtHost = process.env.FGOS_HOST_BIN || path.join(sourceRoot, 'target', 'debug', 'fgos');
const rulesPath = 'packages/convention/contracts/convention.rules.v1.json';
const env = { ...process.env, FGOS_HOST_BIN: builtHost };
delete env.CLAUDE_CODE_SESSION_ID;
delete env.FGOS_SESSION_ID;
// Only the hook may mark a documentation check as the commit moment's: an inherited mark would hide a hook that does not.
delete env.FGOS_DOC_CHECK_MOMENT;

function fixture(t, { marker = true } = {}) {
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-root-guard-'));
  t.after(() => fs.rmSync(temp, { recursive: true, force: true }));
  const repo = path.join(temp, 'repo');
  const host = path.join(temp, 'hook-host');
  fs.mkdirSync(repo);
  const git = (args, cwd = repo) => execFileSync('git', args, { cwd, env, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim();
  const put = (relative, content, cwd = repo) => {
    const destination = path.join(cwd, relative);
    fs.mkdirSync(path.dirname(destination), { recursive: true });
    fs.writeFileSync(destination, content);
  };
  git(['init', '-q', '-b', 'main']);
  git(['config', 'user.name', 'Root guard fixture']);
  git(['config', 'user.email', 'root-guard@example.invalid']);
  put('existing.txt', 'existing\n');
  put('.githooks/pre-commit', hookSource);
  put('.fgos/cache/state.json', '{}\n');
  if (marker) put('apps/fgos/Cargo.toml', '[package]\nname="fixture"\n');
  git(['add', '.']);
  git(['commit', '-q', '-m', 'fixture baseline']);
  const hookDestination = path.join(host, '.githooks/pre-commit');
  fs.mkdirSync(path.dirname(hookDestination), { recursive: true });
  fs.copyFileSync(path.join(sourceRoot, '.githooks/pre-commit'), hookDestination);
  // The hook's one static import resolves through a symlink to this checkout's host locator.
  fs.mkdirSync(path.join(host, 'scripts', 'lib'), { recursive: true });
  fs.symlinkSync(path.join(sourceRoot, 'scripts', 'lib', 'host-bin.mjs'), path.join(host, 'scripts', 'lib', 'host-bin.mjs'));
  fs.chmodSync(path.join(host, '.githooks/pre-commit'), 0o755);
  git(['config', 'core.hooksPath', path.join(host, '.githooks')]);
  const commit = (cwd = repo, extraEnv = {}) => spawnSync('git', ['commit', '-q', '-m', 'guard scenario'], {
    cwd, env: { ...env, ...extraEnv }, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], timeout: 30_000,
  });
  return { temp, repo, host, git, put, commit };
}

/** A host answering `convention classify`: kind `root-file` for `admitted` names, `otherwise` for the rest; it logs its argv. */
function classifyHost(f, name, { admitted = [], otherwise = { kind: 'unplaced-root' } } = {}) {
  const log = path.join(f.temp, `${name}.jsonl`);
  const host = path.join(f.temp, `${name}.mjs`);
  fs.writeFileSync(host, `#!/usr/bin/env node
import fs from 'node:fs';
fs.appendFileSync(${JSON.stringify(log)}, JSON.stringify(process.argv.slice(2)) + '\\n');
const admitted = ${JSON.stringify(admitted)};
const paths = process.argv.slice(process.argv.indexOf('--') + 1);
const classifications = paths.map((path) => ({ path, ...(admitted.includes(path) ? { kind: 'root-file' } : ${JSON.stringify(otherwise)}) }));
process.stdout.write(JSON.stringify({ contract: 'fgos.v1', data: { classifications } }));
`, { mode: 0o755 });
  return { host, calls: () => (fs.existsSync(log) ? fs.readFileSync(log, 'utf8').trim().split('\n').map((line) => JSON.parse(line)) : []) };
}

function refused(result, file) {
  assert.equal(result.error, undefined);
  assert.notEqual(result.status, 0, result.stderr);
  assert.ok(result.stderr.includes(file), result.stderr);
}

function passed(result) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stderr);
}

test('source checkout refuses newly staged root additions, copies and renames the Convention rules do not admit, but accepts nested files', (t) => {
  const f = fixture(t);
  f.put('scratch.cjs', 'scratch\n');
  f.git(['add', 'scratch.cjs']);
  const scratch = f.commit();
  refused(scratch, 'scratch.cjs');
  assert.match(scratch.stderr, /scratch\.cjs \(unplaced-root\)/);
  assert.equal(f.git(['show', 'HEAD:existing.txt']), 'existing');
  f.git(['reset', '-q']);
  f.put('copied.txt', 'existing\n');
  f.git(['add', 'copied.txt']);
  refused(f.commit(), 'copied.txt');
  f.git(['reset', '-q']);
  f.git(['mv', 'existing.txt', 'renamed.txt']);
  refused(f.commit(), 'renamed.txt');
  f.git(['reset', '--hard', '-q']);
  f.put('src/new.mjs', 'export const value = 1;\n');
  f.git(['add', 'src/new.mjs']);
  passed(f.commit());
  assert.equal(f.git(['show', 'HEAD:src/new.mjs']), 'export const value = 1;');
});

test('existing root modifications and deletions remain permitted whatever the rules say of the name', (t) => {
  const f = fixture(t);
  f.put('existing.txt', 'modified\n');
  f.git(['add', 'existing.txt']);
  passed(f.commit());
  assert.equal(f.git(['show', 'HEAD:existing.txt']), 'modified');
  f.git(['rm', 'existing.txt']);
  passed(f.commit());
  assert.equal(f.git(['ls-tree', '--name-only', 'HEAD', 'existing.txt']), '');
});

test('a new root file the Convention rules admit is accepted', (t) => {
  const f = fixture(t);
  f.put('README.md', '# Fixture\n');
  f.git(['add', 'README.md']);
  passed(f.commit());
  assert.equal(f.git(['show', 'HEAD:README.md']), '# Fixture');
});

test('unrelated repository sharing the absolute hook is not root guarded', (t) => {
  const f = fixture(t, { marker: false });
  f.put('seed.txt', 'unrelated\n');
  f.git(['add', 'seed.txt']);
  passed(f.commit());
  assert.equal(f.git(['show', 'HEAD:seed.txt']), 'unrelated');
});

test('linked fgw branch is guarded before the hook-home early exit', (t) => {
  const f = fixture(t);
  const worktree = path.join(f.temp, 'worktree');
  f.git(['worktree', 'add', '-q', '-b', 'fgw/root-guard', worktree]);
  f.put('scratch.cjs', 'worker scratch\n', worktree);
  f.git(['add', 'scratch.cjs'], worktree);
  refused(f.commit(worktree), 'scratch.cjs');
  assert.equal(f.git(['log', '-1', '--format=%s'], worktree), 'fixture baseline');
});

test('root rule changes cannot authorize root additions in the same commit and work once a host carries the landed rule', { skip: windowsGap('script-executable') }, (t) => {
  const f = fixture(t);
  const rules = fs.readFileSync(path.join(sourceRoot, rulesPath), 'utf8');
  f.git(['config', '--unset', 'core.hooksPath']);
  f.put(rulesPath, rules);
  f.git(['add', rulesPath]);
  f.git(['commit', '-qm', 'seed rules']);
  f.git(['config', 'core.hooksPath', path.join(f.host, '.githooks')]);
  const approvedRule = '    {"id":"root-approved-cjs","kind":"root-file","shape":"placement-glob","glob":"approved.cjs","cardinality":"singleton","roots":[],"scope":[],"posture":"block"},\n';
  const anchor = '    {"id":"unplaced-root",';
  assert.ok(rules.includes(anchor), 'the packaged rules carry the root catch-all');
  f.put(rulesPath, rules.replace(anchor, `${approvedRule}${anchor}`));
  f.put('README.md', '# Admitted but cannot accompany a root rule edit\n');
  f.git(['add', rulesPath, 'README.md']);
  const together = f.commit();
  refused(together, 'README.md');
  assert.match(together.stderr, /root rule changes .* cannot accompany new root files/);
  f.git(['reset', '-q', '--', 'README.md']);
  passed(f.commit());
  // The host judges with its own release's rules: one carrying the landed rule admits the file.
  const landed = classifyHost(f, 'landed-host', { admitted: ['approved.cjs'] });
  f.put('approved.cjs', 'legitimate new root entry\n');
  f.git(['add', 'approved.cjs']);
  passed(f.commit(f.repo, { FGOS_HOST_BIN: landed.host }));
  assert.equal(f.git(['show', 'HEAD:approved.cjs']), 'legitimate new root entry');
});

test('an edit of nested rules may accompany an admitted root addition', (t) => {
  const f = fixture(t);
  const rules = fs.readFileSync(path.join(sourceRoot, rulesPath), 'utf8');
  f.git(['config', '--unset', 'core.hooksPath']);
  f.put(rulesPath, rules);
  f.git(['add', rulesPath]);
  f.git(['commit', '-qm', 'seed rules']);
  f.git(['config', 'core.hooksPath', path.join(f.host, '.githooks')]);
  const anchor = '    {"id":"unplaced-root",';
  f.put(rulesPath, rules.replace(anchor, `    {"id":"nested-sample","kind":"nested-sample","shape":"placement-glob","glob":"samples/<file>","cardinality":"collection","roots":["samples/"],"scope":[],"posture":"warn"},\n${anchor}`));
  f.put('README.md', '# Legitimate addition\n');
  f.git(['add', rulesPath, 'README.md']);
  passed(f.commit());
  assert.equal(f.git(['show', 'HEAD:README.md']), '# Legitimate addition');
});

test('the root guard fails closed: no host, or a host that predates the root rules, refuses a new root file', { skip: windowsGap('script-executable') }, (t) => {
  const f = fixture(t);
  f.put('README.md', '# Would be admitted\n');
  f.put('notes.txt', 'notes\n');
  f.put('src/nested.mjs', 'export {};\n');
  f.git(['add', 'README.md', 'notes.txt', 'src/nested.mjs']);
  const hostless = f.commit(f.repo, { FGOS_HOST_BIN: path.join(f.temp, 'no-such-host') });
  refused(hostless, 'README.md');
  assert.match(hostless.stderr, /could not be judged by the Convention rules \(no fgos host binary found\)/);

  const old = classifyHost(f, 'old-host', { otherwise: { error: 'unknown-kind', message: 'path does not match a placement rule' } });
  const stale = f.commit(f.repo, { FGOS_HOST_BIN: old.host });
  refused(stale, 'README.md (unknown-kind)');
  assert.match(stale.stderr, /notes\.txt \(unknown-kind\)/);
  const calls = old.calls();
  assert.equal(calls.length, 1, 'the root guard asks the host once for every new root path');
  assert.deepEqual(calls[0].slice(0, 3), ['convention', 'classify', '--json']);
  assert.deepEqual(calls[0].slice(calls[0].indexOf('--') + 1), ['README.md', 'notes.txt']);
  assert.equal(f.git(['log', '-1', '--format=%s']), 'fixture baseline');
});

test('merge commits skip only root guarding and continue to reject staged fgOS deletions', (t) => {
  const f = fixture(t);
  f.git(['checkout', '-q', '-b', 'incoming']);
  f.git(['config', '--unset', 'core.hooksPath']);
  f.put('incoming.cjs', 'already integrated incoming root\n');
  f.git(['add', 'incoming.cjs']);
  f.git(['commit', '-q', '-m', 'incoming root']);
  f.git(['config', 'core.hooksPath', path.join(f.host, '.githooks')]);
  f.git(['checkout', '-q', 'main']);
  f.git(['merge', '--no-commit', '--no-ff', 'incoming']);
  f.git(['rm', '.fgos/cache/state.json']);
  refused(f.commit(), '.fgos/cache/state.json');
  f.git(['restore', '--source=HEAD', '--staged', '--worktree', '.fgos/cache/state.json']);
  passed(f.commit());
  assert.equal(f.git(['show', 'HEAD:incoming.cjs']), 'already integrated incoming root');
  assert.equal(f.git(['rev-list', '--parents', '-1', 'HEAD']).split(' ').length, 3);
});

// The documentation gate hands the whole judgment to the host verb `fgos doc check --staged --json`: this file proves
// the wiring (one call, its findings and warnings printed, a host that cannot answer refuses) with stand-in hosts, and
// the refusal itself, the ticket included, through the built host. The rules are owned by the Rust suites
// (`packages/documentation/rust/tests/`, `apps/fgos/tests/doc_check.rs`).
function docHost(f, name, answer, { exit = 0 } = {}) {
  const log = path.join(f.temp, `${name}.jsonl`);
  const host = path.join(f.temp, `${name}.mjs`);
  fs.writeFileSync(host, `#!/usr/bin/env node
import fs from 'node:fs';
fs.appendFileSync(${JSON.stringify(log)}, JSON.stringify({ args: process.argv.slice(2), moment: process.env.FGOS_DOC_CHECK_MOMENT ?? null }) + '\\n');
process.stdout.write(JSON.stringify({ contract: 'fgos.v1', data: ${JSON.stringify(answer)} }));
process.exit(${exit});
`, { mode: 0o755 });
  return { host, calls: () => fs.readFileSync(log, 'utf8').trim().split('\n').map((line) => JSON.parse(line)) };
}

test('Documentation hook asks the host once with the staged scope, prints its warnings, and a finding or a failed commit moment refuses the commit', { skip: windowsGap('script-executable') }, (t) => {
  const f = fixture(t);
  f.git(['config', 'core.hooksPath', path.join(sourceRoot, '.githooks')]);
  f.put('plans/reports/-đổi-tên.md', '# report\n');
  f.put('plans/reports/not-markdown.txt', 'not Markdown\n');
  f.git(['add', 'plans/reports']);

  const clean = docHost(f, 'clean', { findings: [], warnings: [{ path: 'plans/reports/-đổi-tên.md', line: 1, type: 'convention-pattern-mismatch', message: 'bad fixture name' }], commit: { passed: true, groups: [] } });
  const result = f.commit(f.repo, { FGOS_HOST_BIN: clean.host });
  passed(result);
  assert.match(result.stderr, /warning: plans\/reports\/-đổi-tên\.md:1: convention-pattern-mismatch: bad fixture name/);
  assert.deepEqual(clean.calls(), [{ args: ['doc', 'check', '--staged', '--json'], moment: 'commit' }], 'one host call for every staged document, marked as the commit moment');

  f.put('plans/reports/more.md', '# more\n');
  f.git(['add', 'plans/reports/more.md']);
  const finding = docHost(f, 'finding', { findings: [{ path: 'plans/reports/more.md', line: 3, type: 'unresolved-link', message: 'link target does not resolve: gone.md' }], warnings: [], commit: { passed: true, groups: [] } }, { exit: 1 });
  const refusedFinding = f.commit(f.repo, { FGOS_HOST_BIN: finding.host });
  refused(refusedFinding, 'plans/reports/more.md');
  assert.match(refusedFinding.stderr, /error: plans\/reports\/more\.md:3: unresolved-link: link target does not resolve: gone\.md/);
  assert.match(refusedFinding.stderr, /the documentation check found 1 finding\(s\)/);

  const moment = docHost(f, 'moment', { findings: [], warnings: [], commit: { passed: false, groups: [[{ name: 'target-matches', passed: false, findings: ['plans/reports/more.md is a new file and no ticket names it'] }]] } }, { exit: 1 });
  const refusedMoment = f.commit(f.repo, { FGOS_HOST_BIN: moment.host });
  refused(refusedMoment, 'plans/reports/more.md');
  assert.match(refusedMoment.stderr, /error: target-matches: plans\/reports\/more\.md is a new file and no ticket names it/);
  // A check that failed but is set to record (search-again, near-copy by default) leaves the commit through: the host
  // answers commit.passed true, and the hook must not read the check's findings as a refusal.
  const recorded = docHost(f, 'recorded', { findings: [], warnings: [], commit: { passed: true, groups: [[{ name: 'search-again', onFail: 'record', passed: false, findings: ['plans/reports/more.md adds text the search does not find there'] }]] } });
  passed(f.commit(f.repo, { FGOS_HOST_BIN: recorded.host }));
  assert.equal(f.git(['rev-list', '--count', 'HEAD']), '3', 'the recorded check let the commit through');
});

test('Documentation hook refuses the commit, and names the fix, when the host of an activated workspace does not know the verb or cannot answer', { skip: windowsGap('script-executable') }, (t) => {
  const f = fixture(t);
  f.git(['config', 'core.hooksPath', path.join(sourceRoot, '.githooks')]);
  f.put('plans/reports/bad.md', '# bad report\n');
  f.git(['add', 'plans/reports/bad.md']);
  const host = path.join(f.temp, 'old-host');
  fs.writeFileSync(
    host,
    "#!/bin/sh\necho 'fgos: unknown verb \"doc\". Usage: fgos <command> [args...]' >&2\nexit 4\n",
    { mode: 0o755 },
  );
  const result = f.commit(f.repo, { FGOS_HOST_BIN: host });
  assert.equal(result.error, undefined);
  assert.notEqual(result.status, 0, result.stderr);
  assert.match(result.stderr, /the staged documentation could not be checked \(fgos: unknown verb "doc"/);
  assert.match(result.stderr, /activate one that has it/);
  assert.equal(f.git(['log', '-1', '--format=%s']), 'fixture baseline');
});

// The door through the real hook and the built host: an agent's commit (the host reads the committer from
// FGOS_COMMIT_FOR), a project that is not fgOS, so the links rule and the commit moment's ticket checks are the ones that run.
const GUIDE = '# Guide\n\nIntro.\n\n## Rules\n\nThe rules are short.\n\n## Reclaim\n\nOne claim lives here.\n';
function doorFixture(t) {
  const f = fixture(t);
  f.git(['config', 'core.hooksPath', path.join(sourceRoot, '.githooks')]);
  f.git(['config', '--unset', 'core.hooksPath']);
  f.put('docs/guide.md', GUIDE);
  f.put('docs/other.md', '# Other\n\nIntro.\n');
  f.git(['add', 'docs']);
  f.git(['commit', '-qm', 'seed docs']);
  f.git(['config', 'core.hooksPath', path.join(sourceRoot, '.githooks')]);
  const home = path.join(f.temp, 'home');
  fs.mkdirSync(home);
  const agent = { HOME: home, FGOS_COMMIT_FOR: 'worker-1' };
  const ticket = (decision, target, extra = {}) => f.put('.fgos-doc/tickets/t-0123456789ab.json', `${JSON.stringify({ v: 1, id: 't-0123456789ab', decision, target, alsoEdits: [], ...extra })}\n`);
  const stage = (file, text) => { f.put(file, text); f.git(['add', file]); };
  // The checks that search start the index worker of the project's search space; each test stops it, and waits for it, before its fixture goes.
  const stopSearch = () => spawnSync(builtHost, ['search-space', 'stop', '--space', 'doc-locate'], { cwd: f.repo, env: { ...env, ...agent }, stdio: 'ignore', timeout: 30_000 });
  return { f, agent, ticket, stage, stopSearch, commit: () => f.commit(f.repo, agent) };
}

test('Documentation hook with the built host: a new section with no ticket is refused and the same section with its ticket passes', { skip: windowsGap('script-executable') }, (t) => {
  const d = doorFixture(t);
  d.stage('docs/guide.md', `${GUIDE}\n## Fresh\n\nA claim nobody located.\n`);
  const refusal = d.commit();
  refused(refusal, 'docs/guide.md');
  assert.match(refusal.stderr, /is a new section of docs\/guide\.md/);
  d.ticket('grow', { path: 'docs/guide.md', section: ['Fresh'] });
  passed(d.commit());
  assert.match(d.f.git(['show', 'HEAD:docs/guide.md']), /## Fresh/);
  d.stopSearch();
});

test('Documentation hook with the built host: an edit inside a section passes: a short one unrecorded, one of 40 words or more recorded', { skip: windowsGap('script-executable') }, (t) => {
  const d = doorFixture(t);
  d.stage('docs/guide.md', GUIDE.replace('The rules are short.', 'The rules are short, said better.'));
  passed(d.commit());
  const longEdit = Array.from({ length: 45 }, (_, i) => `longword${i}`).join(' ');
  d.stage('docs/guide.md', GUIDE.replace('The rules are short.', `The rules are short, said better. ${longEdit}`));
  passed(d.commit());
  const recorded = JSON.parse(execFileSync(builtHost, ['metrics', 'query', '--kind', 'fgos.doc.write-check', '--json'], {
    cwd: d.f.repo, env: { ...env, ...d.agent }, encoding: 'utf8',
  })).data;
  assert.equal(recorded.rows[0].count, 1, 'only the grown place of 40 words or more is a judged change');
  const byMoment = JSON.parse(execFileSync(builtHost, ['metrics', 'query', '--kind', 'fgos.doc.write-check', '--by', 'fgos.doc.write-check.moment', '--json'], {
    cwd: d.f.repo, env: { ...env, ...d.agent }, encoding: 'utf8',
  })).data;
  assert.equal(byMoment.rows[0].group['fgos.doc.write-check.moment'], 'commit', 'the hook marks the record of a real commit');
  d.stopSearch();
});

test('Documentation hook with the built host: a section moved without its link in the old place is refused and with the link passes', { skip: windowsGap('script-executable') }, (t) => {
  const d = doorFixture(t);
  const withLink = (link) => GUIDE.replace('One claim lives here.', link);
  const without = withLink('Gone.');
  d.stage('docs/guide.md', without);
  d.stage('docs/other.md', '# Other\n\nIntro.\n\n## Reclaim\n\nOne claim lives here.\n');
  d.ticket('move', { path: 'docs/other.md', section: ['Reclaim'] }, { from: { path: 'docs/guide.md', section: ['Reclaim'] } });
  const refusal = d.commit();
  refused(refusal, 'docs/guide.md');
  d.stage('docs/guide.md', withLink('Moved to [other](other.md#reclaim).'));
  passed(d.commit());
  d.stopSearch();
});
