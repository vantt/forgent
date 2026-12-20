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
  // The hook's one static import resolves through a symlink to this checkout's host locator; the
  // optional checker beside it (doc-health) is left out on purpose (a copied hook without it must pass).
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

test('Documentation hook warns on a non-blocking placement verdict and asks placement once for the scoped staged paths that exist', { skip: windowsGap('script-executable') }, (t) => {
  const f = fixture(t);
  f.git(['config', '--unset', 'core.hooksPath']);
  f.put('plans/reports/old.md', '# old report\n');
  f.git(['add', 'plans/reports/old.md']);
  f.git(['commit', '-qm', 'seed report']);
  f.git(['config', 'core.hooksPath', path.join(sourceRoot, '.githooks')]);

  f.git(['mv', 'plans/reports/old.md', 'plans/reports/-đổi-tên.md']);
  f.put('plans/journals/tạp chí.md', '# journal\n');
  f.put('plans/example/reports/nested-bad.md', '# nested\n');
  f.put('plans/reports/not-markdown.txt', 'not Markdown\n');
  f.git(['add', 'plans/reports/-đổi-tên.md', 'plans/journals/tạp chí.md', 'plans/example/reports/nested-bad.md', 'plans/reports/not-markdown.txt']);

  const argsLog = path.join(f.temp, 'host-args.jsonl');
  const host = path.join(f.temp, 'fake-host.mjs');
  fs.writeFileSync(host, `#!/usr/bin/env node
import fs from 'node:fs';
fs.appendFileSync(process.env.ARGS_LOG, JSON.stringify(process.argv.slice(2)) + '\\n');
const separator = process.argv.indexOf('--');
const paths = separator === -1 ? [] : process.argv.slice(separator + 1);
const violations = paths.map((path) => ({ path, code: 'pattern-mismatch', message: 'bad fixture name' }));
process.stdout.write(JSON.stringify({ contract: 'fgos.v1', data: { checked: paths.length, violations } }));
`, { mode: 0o755 });

  const result = f.commit(f.repo, { FGOS_HOST_BIN: host, ARGS_LOG: argsLog });
  passed(result);
  assert.match(result.stderr, /warning: plans\/reports\/-đổi-tên\.md:1: convention-pattern-mismatch/);
  assert.match(result.stderr, /warning: plans\/journals\/tạp chí\.md:1: convention-pattern-mismatch/);
  const calls = fs.readFileSync(argsLog, 'utf8').trim().split('\n').map((line) => JSON.parse(line));
  assert.equal(calls.length, 1, 'placement is one host call for every staged path');
  assert.deepEqual(calls[0].slice(calls[0].indexOf('--') + 1), [
    'plans/journals/tạp chí.md',
    'plans/reports/-đổi-tên.md',
  ]);
});

// Wiring only: the rules are owned by test/scripts/doc-health.test.mjs; this proves the hook hands
// doc-health the index, so the commit is judged on what it records and not on the working tree.
test('Documentation hook judges staged content: a modified document is checked, a staged deletion breaks its links and an unstaged fix does not count', { skip: windowsGap('script-executable') }, (t) => {
  const f = fixture(t);
  f.git(['config', '--unset', 'core.hooksPath']);
  f.put('docs/platform/governance.md', 'Required baseline:\n```txt\nDocument type:\n```\n');
  f.put('docs/platform/a.md', '# A\n\nNo links yet.\n');
  f.put('docs/platform/b.md', '# B\n');
  f.git(['add', 'docs']);
  f.git(['commit', '-qm', 'seed docs']);
  f.git(['config', 'core.hooksPath', path.join(sourceRoot, '.githooks')]);
  const host = path.join(f.temp, 'docs-host.mjs');
  fs.writeFileSync(host, `#!/usr/bin/env node
const args = process.argv.slice(2);
const paths = args.slice(args.indexOf('--') + 1);
const data = args[1] === 'classify'
  ? { classifications: paths.map((path) => ({ path, kind: 'spec', cardinality: 'collection', scope: [], canonical: true, metadataExempt: true, generated: false })) }
  : { checked: paths.length, violations: [] };
process.stdout.write(JSON.stringify({ contract: 'fgos.v1', data }));
`, { mode: 0o755 });
  const hostEnv = { FGOS_HOST_BIN: host };

  f.put('docs/platform/a.md', '# A\n\n[b](b.md)\n');
  f.git(['add', 'docs/platform/a.md']);
  f.git(['rm', '-q', '--cached', 'docs/platform/b.md']);
  const deleted = f.commit(f.repo, hostEnv);
  refused(deleted, 'docs/platform/a.md');
  assert.match(deleted.stderr, /unresolved-link: link target does not resolve: b\.md/);

  f.put('docs/platform/a.md', '# A\n\nFixed on disk only.\n');
  refused(f.commit(f.repo, hostEnv), 'docs/platform/a.md');

  f.git(['add', 'docs/platform/a.md']);
  passed(f.commit(f.repo, hostEnv));
  assert.equal(f.git(['ls-tree', '--name-only', 'HEAD', 'docs/platform/b.md']), '');
});

test('Documentation hook pass-skips a missing checker in a copied hook fixture', (t) => {
  const f = fixture(t);
  f.put('plans/reports/bad.md', '# bad report\n');
  f.git(['add', 'plans/reports/bad.md']);
  const result = f.commit();
  passed(result);
  assert.match(result.stderr, /warning: documentation check skipped \(client-load-error\)/);
});

test('Documentation hook refuses the commit when the host of an activated workspace cannot answer', { skip: windowsGap('script-executable') }, (t) => {
  const f = fixture(t);
  f.git(['config', 'core.hooksPath', path.join(sourceRoot, '.githooks')]);
  f.put('plans/reports/bad.md', '# bad report\n');
  f.git(['add', 'plans/reports/bad.md']);
  const host = path.join(f.temp, 'old-host');
  fs.writeFileSync(
    host,
    "#!/bin/sh\necho 'fgos: unknown verb \"convention\". Usage: fgos <command> [args...]' >&2\nexit 4\n",
    { mode: 0o755 },
  );
  const result = f.commit(f.repo, { FGOS_HOST_BIN: host });
  assert.equal(result.error, undefined);
  assert.notEqual(result.status, 0, result.stderr);
  assert.match(result.stderr, /the staged documentation could not be checked \(host-version-mismatch/);
  assert.equal(f.git(['log', '-1', '--format=%s']), 'fixture baseline');
});

// Wiring only: the native rule cases are owned by Convention's Rust golden suite.
test('Documentation hook refuses a native block-posture placement finding', { skip: windowsGap('script-executable') }, (t) => {
  const f = fixture(t);
  f.git(['config', 'core.hooksPath', path.join(sourceRoot, '.githooks')]);
  f.put('docs/misplaced.md', '# Misplaced\n');
  f.git(['add', 'docs/misplaced.md']);
  const host = path.join(f.temp, 'blocking-host.mjs');
  fs.writeFileSync(host, `#!/usr/bin/env node
const paths = process.argv.slice(process.argv.indexOf('--') + 1);
const violations = paths.map(path => ({path, code:'forbidden-placement', message:'native fixture refusal', posture:'block'}));
process.stdout.write(JSON.stringify({contract:'fgos.v1', data:{checked:paths.length, violations}}));
`, { mode: 0o755 });
  const result = f.commit(f.repo, { FGOS_HOST_BIN: host });
  refused(result, 'docs/misplaced.md');
  assert.match(result.stderr, /error: docs\/misplaced\.md:1: convention-forbidden-placement: native fixture refusal/);
  assert.match(result.stderr, /the documentation check found 1 finding\(s\)/);
});
