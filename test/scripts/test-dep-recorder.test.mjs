// The dependency recorder (scripts/lib/test-dep-recorder.mjs), preloaded by scripts/run-tests.mjs when a run records:
// the records it writes for each test file. The lists kept from them are the coding pack's
// (`fgos coding test`, domains/coding/rust/src/test/adapters/node/record.rs) and have their own proofs there.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { pathToFileURL } from 'node:url';

const RECORDER = path.resolve('scripts/lib/test-dep-recorder.mjs');

/** The records of a recorder log, one JSON object per line. */
function readRecords(file) {
  return fs.readFileSync(file, 'utf8').split('\n').filter(Boolean).map((line) => JSON.parse(line));
}

test('the recorder writes the repository files a test process loads, reads, lists and starts, and nothing outside the root', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'test-dep-recorder-'));
  try {
    fs.mkdirSync(path.join(dir, 'lib'));
    fs.mkdirSync(path.join(dir, 'data'));
    fs.mkdirSync(path.join(dir, '.fgos/runtime/git-addon/h1/h2'), { recursive: true });
    fs.mkdirSync(path.join(dir, 'apps/fgos'), { recursive: true });
    fs.writeFileSync(path.join(dir, 'lib', 'helper.mjs'), 'export const h = 1;\n');
    fs.writeFileSync(path.join(dir, 'data', 'note.txt'), 'n');
    fs.writeFileSync(path.join(dir, 'data', 'listed.txt'), 'l');
    fs.writeFileSync(path.join(dir, 'tool.mjs'), 'process.exit(0);\n');
    const stagedHost = path.join(dir, '.fgos/runtime/git-addon/h1/h2/fgos');
    const stagedAddon = path.join(dir, '.fgos/runtime/git-addon/h1/h2/fgos.node');
    fs.writeFileSync(stagedHost, '#!/bin/sh\nexit 0\n', { mode: 0o755 });
    fs.writeFileSync(stagedAddon, '');
    fs.writeFileSync(path.join(dir, 'x.test.mjs'), [
      "import fs from 'node:fs';",
      "import { fileURLToPath } from 'node:url';",
      "import { spawnSync } from 'node:child_process';",
      "import './lib/helper.mjs';",
      "fs.readFileSync(new URL('./data/note.txt', import.meta.url));",
      "fs.readdirSync(fileURLToPath(new URL('./data/', import.meta.url)).replace(/[\\\\/]$/, ''));",
      "fs.existsSync(new URL('./absent.json', import.meta.url));",
      "fs.statSync(process.execPath);",
      "spawnSync(process.execPath, [fileURLToPath(new URL('./tool.mjs', import.meta.url))]);",
      '',
    ].join('\n'));
    fs.writeFileSync(path.join(dir, 'probe.test.mjs'), [
      "import fs from 'node:fs';",
      "import { spawnSync } from 'node:child_process';",
      `const host = ${JSON.stringify(stagedHost)};`,
      `const addon = ${JSON.stringify(stagedAddon)};`,
      `const dirArg = ${JSON.stringify(path.join(dir, 'apps/fgos'))};`,
      'fs.statSync(host);',
      'fs.accessSync(host);',
      'fs.realpathSync(host);',
      'fs.readFileSync(host);',
      'fs.statSync(addon);',
      'spawnSync(process.execPath, ["-e", "0", dirArg]);',
      '',
    ].join('\n'));
    fs.writeFileSync(path.join(dir, 'start.test.mjs'), [
      "import { spawnSync } from 'node:child_process';",
      `spawnSync(${JSON.stringify(stagedHost)}, []);`,
      '',
    ].join('\n'));
    fs.writeFileSync(path.join(dir, 'arg.test.mjs'), [
      "import { spawnSync } from 'node:child_process';",
      `spawnSync(process.execPath, ["-e", "0", ${JSON.stringify(stagedHost)}]);`,
      '',
    ].join('\n'));
    fs.writeFileSync(path.join(dir, 'shell.test.mjs'), [
      "import { spawnSync } from 'node:child_process';",
      `spawnSync('bash', ['-c', ${JSON.stringify(stagedHost)}]);`,
      '',
    ].join('\n'));
    fs.writeFileSync(path.join(dir, 'text.test.mjs'), [
      "import { spawnSync } from 'node:child_process';",
      `spawnSync(process.execPath, ['-e', ${JSON.stringify(`JSON.stringify({ entries: { fgos: ${JSON.stringify(stagedHost)} } })`)}]);`,
      '',
    ].join('\n'));
    fs.writeFileSync(path.join(dir, 'exec.test.mjs'), [
      "import assert from 'node:assert/strict';",
      "import { exec } from 'node:child_process';",
      "import { promisify } from 'node:util';",
      "const out = await promisify(exec)('printf ok');",
      "assert.deepEqual(out, { stdout: 'ok', stderr: '' });",
      '',
    ].join('\n'));
    const log = path.join(dir, 'deps.jsonl');
    const recordFile = (file) => spawnSync(process.execPath, [`--import=${pathToFileURL(RECORDER).href}`, path.join(dir, file)], {
      // Without the outer run's own recorder state: this process is a fresh test file, not a child of the one running here.
      cwd: dir, encoding: 'utf8', env: { ...process.env, NODE_OPTIONS: '', FGOS_TEST_DEP_OWNER: '', FGOS_TEST_DEP_LOG: log, FGOS_TEST_DEP_ROOT: dir },
    });
    for (const file of ['x.test.mjs', 'probe.test.mjs', 'start.test.mjs', 'arg.test.mjs', 'shell.test.mjs', 'text.test.mjs', 'exec.test.mjs']) {
      const run = recordFile(file);
      assert.equal(run.status, 0, `${file}: ${run.stderr}`);
    }
    const records = readRecords(log);
    // Each test file's record as the recorder wrote it, folded over its processes: the raw paths and `rust:bin:`
    // starts. What a path means for selection (a built artifact, run output) is owned by the tests of
    // `test/adapters/node/record.rs` of `fgos-coding`.
    const mapped = {};
    for (const { owner, deps } of records) mapped[owner] = [...new Set([...(mapped[owner] ?? []), ...deps])];
    const deps = mapped['x.test.mjs'];
    assert.ok(deps, 'the record is owned by the test file');
    for (const expected of ['lib/helper.mjs', 'data/note.txt', 'data/', 'absent.json', 'tool.mjs', 'x.test.mjs']) {
      assert.ok(deps.includes(expected), `${expected} recorded in ${JSON.stringify(deps)}`);
    }
    assert.ok(deps.every((d) => !d.startsWith('/') && !d.startsWith('..')), 'a path outside the root is never recorded');
    const child = records.filter((r) => r.owner === 'x.test.mjs');
    assert.ok(child.length >= 2, 'the child process the test started records under the same test file');
    assert.ok(!mapped['probe.test.mjs'].includes('rust:bin:fgos'), 'a probed staged host is never recorded as started');
    assert.ok(mapped['probe.test.mjs'].includes('.fgos/runtime/git-addon/h1/h2/fgos.node'), 'the probed staged addon is recorded');
    assert.ok(mapped['start.test.mjs'].includes('rust:bin:fgos'), 'a started staged host is a dependency');
    assert.ok(mapped['arg.test.mjs'].includes('rust:bin:fgos'), 'a staged host passed as an argument to a started process is a dependency');
    assert.ok(mapped['shell.test.mjs'].includes('rust:bin:fgos'), 'a staged host started inside bash -c is a dependency');
    assert.ok(!mapped['text.test.mjs'].includes('rust:bin:fgos'), 'a node -e source containing the host path as text is no dependency');
    assert.ok(!mapped['exec.test.mjs'].includes('rust:bin:fgos'), 'promisify(exec) resolves to { stdout, stderr } without false host deps');
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('a listing is recorded apart from a directory whose content a child is handed, a git child lists its working directory, and the checkout root is its own entry', () => {
  const dir = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'test-dep-recorder-dirs-')));
  const outside = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'test-dep-recorder-outside-')));
  try {
    for (const name of ['listed', 'handed', 'flagged', 'copied', 'sub', 'moved', 'shelled']) fs.mkdirSync(path.join(dir, name));
    const noop = JSON.stringify(process.execPath);
    const files = {
      // Only names: a listing of a directory and of the root.
      'names.test.mjs': ["import fs from 'node:fs';", "fs.readdirSync('listed');", "fs.readdirSync('.');"],
      // Content: a directory handed as an argument, as a flag's value, or copied; a bare word is no directory.
      'content.test.mjs': ["import fs from 'node:fs';", "import { spawnSync } from 'node:child_process';",
        `spawnSync(${noop}, ['-e', '0', ${JSON.stringify(path.join(dir, 'handed'))}, '--from=./flagged', 'sub']);`,
        `fs.cpSync('copied', ${JSON.stringify(path.join(outside, 'copy'))}, { recursive: true });`],
      'root.test.mjs': ["import { spawnSync } from 'node:child_process';", `spawnSync(${noop}, ['-e', '0', ${JSON.stringify(dir)}]);`],
      'git.test.mjs': ["import { spawnSync, execSync } from 'node:child_process';", "spawnSync('git', ['ls-files'], { cwd: 'sub' });",
        "spawnSync('git', ['-C', 'moved', 'status']);", "try { execSync('git status', { cwd: 'shelled', stdio: 'ignore' }); } catch {}",
        `spawnSync('git', ['status'], { cwd: ${JSON.stringify(outside)} });`,
        // What names no file below the checkout: another repository's `.`, the version, the user's own config.
        `spawnSync('git', ['-C', ${JSON.stringify(outside)}, 'add', '.']);`, "spawnSync('git', ['--version']);",
        "spawnSync('git', ['config', '--global', '--get', 'user.name']);"],
      'gitroot.test.mjs': ["import { spawnSync } from 'node:child_process';", "spawnSync('git', ['ls-files']);"],
      'gitmoved.test.mjs': ["import { spawnSync } from 'node:child_process';", "spawnSync('git', ['-C', 'moved', 'ls-files']);"],
      // These verbs read content, at the root and in a shell.
      ...Object.fromEntries(['show', 'diff', 'grep', 'cat-file', 'status', 'archive'].map((verb) => [`git-${verb}.test.mjs`,
        ["import { spawnSync } from 'node:child_process';", `spawnSync('git', ['-c', 'core.pager=cat', '${verb}']);`]])),
      'gitshell.test.mjs': ["import { execSync } from 'node:child_process';", "try { execSync('git diff', { stdio: 'ignore' }); } catch {}"],
    };
    const log = path.join(outside, 'deps.jsonl');
    for (const [name, lines] of Object.entries(files)) {
      fs.writeFileSync(path.join(dir, name), `${lines.join('\n')}\n`);
      const run = spawnSync(process.execPath, [`--import=${pathToFileURL(RECORDER).href}`, path.join(dir, name)], {
        cwd: dir, encoding: 'utf8', env: { ...process.env, NODE_OPTIONS: '', FGOS_TEST_DEP_OWNER: '', FGOS_TEST_DEP_LOG: log, FGOS_TEST_DEP_ROOT: dir },
      });
      assert.equal(run.status, 0, `${name}: ${run.stderr}`);
    }
    const of = {};
    for (const { owner, deps, trees = [] } of readRecords(log)) {
      of[owner] ??= { deps: new Set(), trees: new Set() };
      deps.filter((d) => d.endsWith('/')).forEach((d) => of[owner].deps.add(d));
      trees.forEach((t) => of[owner].trees.add(t));
    }
    const got = Object.fromEntries(Object.entries(of).map(([owner, v]) => [owner, { dirs: [...v.deps].sort(), trees: [...v.trees].sort() }]));
    assert.deepEqual(got, {
      'names.test.mjs': { dirs: ['./', 'listed/'], trees: [] },
      'content.test.mjs': { dirs: ['copied/', 'flagged/', 'handed/'], trees: ['copied', 'flagged', 'handed'] },
      'root.test.mjs': { dirs: ['**/'], trees: ['.'] },
      'git.test.mjs': { dirs: ['moved/', 'shelled/', 'sub/'], trees: ['moved', 'shelled'] },
      'gitroot.test.mjs': { dirs: ['./'], trees: [] },
      'gitmoved.test.mjs': { dirs: ['moved/'], trees: [] },
      ...Object.fromEntries(['show', 'diff', 'grep', 'cat-file', 'status', 'archive'].map((verb) => [`git-${verb}.test.mjs`, { dirs: ['**/'], trees: ['.'] }])),
      'gitshell.test.mjs': { dirs: ['**/'], trees: ['.'] },
    });
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
    fs.rmSync(outside, { recursive: true, force: true });
  }
});

test('a record says when a test file\'s input list is not whole: a Node child that never ended or was given an env without the recorder; a relative script argument is an input', { skip: process.platform === 'win32' }, () => {
  const dir = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'test-dep-recorder-whole-')));
  const outside = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'test-dep-recorder-log-')));
  try {
    fs.mkdirSync(path.join(dir, 'lib'));
    fs.writeFileSync(path.join(dir, 'lib', 'y.mjs'), '');
    fs.writeFileSync(path.join(dir, 'z.mjs'), '');
    fs.writeFileSync(path.join(dir, 'lib', 'sh.mjs'), '#!/usr/bin/env node\n', { mode: 0o755 });
    const node = JSON.stringify(process.execPath);
    const ownNodePath = `{ PATH: ${JSON.stringify(path.dirname(process.execPath))} }`;
    const spawning = (...calls) => ["import { spawnSync } from 'node:child_process';", ...calls];
    const files = {
      'whole.test.mjs': spawning(`spawnSync(${node}, ['lib/y.mjs']);`, `spawnSync(${node}, ['z.mjs']);`,
        `spawnSync(${node}, ['--version'], { env: {} });`, `spawnSync('true', [], { env: {} });`,
        `spawnSync(${node}, ['z.mjs'], { env: { ...process.env, EXTRA: '1' } });`),
      'killed.test.mjs': spawning(`spawnSync(${node}, ['-e', "process.kill(process.pid, 'SIGTERM'); setTimeout(() => {}, 5000)"]);`),
      'ownenv.test.mjs': spawning(`spawnSync(${node}, ['z.mjs'], { env: { PATH: process.env.PATH } });`),
      // The same with no argument at all: a fork, a script run by its own first line, a program read from stdin.
      'forked.test.mjs': ["import { fork } from 'node:child_process';", `fork('lib/y.mjs', [], { env: ${ownNodePath} });`],
      'shebang.test.mjs': spawning(`spawnSync('./lib/sh.mjs', [], { env: ${ownNodePath} });`),
      'stdin.test.mjs': spawning(`spawnSync(${node}, [], { env: ${ownNodePath}, input: '' });`),
      'wrapped.test.mjs': spawning(`spawnSync('env', [${node}, 'z.mjs'], { env: { PATH: process.env.PATH } });`),
    };
    const log = path.join(outside, 'deps.jsonl');
    for (const [name, lines] of Object.entries(files)) {
      fs.writeFileSync(path.join(dir, name), `${lines.join('\n')}\n`);
      const run = spawnSync(process.execPath, [`--import=${pathToFileURL(RECORDER).href}`, path.join(dir, name)], {
        cwd: dir, encoding: 'utf8', env: { ...process.env, NODE_OPTIONS: '', FGOS_TEST_DEP_OWNER: '', FGOS_TEST_DEP_LOG: log, FGOS_TEST_DEP_ROOT: dir },
      });
      assert.equal(run.status, 0, `${name}: ${run.stderr}`);
    }
    const open = new Map();
    const marked = new Set();
    const deps = {};
    for (const record of readRecords(log)) {
      const key = `${record.owner} ${record.pid}`;
      open.set(key, (open.get(key) ?? 0) + (record.start ? 1 : -1));
      if (record.incomplete) marked.add(record.owner);
      (deps[record.owner] ??= new Set());
      record.deps.forEach((d) => deps[record.owner].add(d));
    }
    for (const [key, n] of open) if (n > 0) marked.add(key.split(' ')[0]);
    assert.deepEqual([...marked].sort(), ['forked.test.mjs', 'killed.test.mjs', 'ownenv.test.mjs', 'shebang.test.mjs', 'stdin.test.mjs', 'wrapped.test.mjs']);
    assert.ok(deps['forked.test.mjs'].has('lib/y.mjs'), 'a forked relative script is an input');
    assert.ok(deps['shebang.test.mjs'].has('lib/sh.mjs'), 'a relative script given as the command is an input');
    for (const script of ['lib/y.mjs', 'z.mjs']) assert.ok(deps['whole.test.mjs'].has(script), `${script} in ${JSON.stringify([...deps['whole.test.mjs']])}`);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
    fs.rmSync(outside, { recursive: true, force: true });
  }
});

test('a test file that starts a program whose reads are unseen has no whole list, and git counts as names only for a plain ls-files', { skip: process.platform === 'win32' }, () => {
  const dir = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'test-dep-recorder-unseen-')));
  const outside = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'test-dep-recorder-unseen-log-')));
  try {
    fs.mkdirSync(path.join(dir, 'sub'));
    fs.writeFileSync(path.join(dir, 'z.mjs'), '');
    fs.writeFileSync(path.join(dir, 'run.sh'), '#!/bin/sh\ncat z.mjs >/dev/null\n', { mode: 0o755 });
    const node = JSON.stringify(process.execPath);
    const spawning = (...calls) => ["import { spawnSync, execSync } from 'node:child_process';", ...calls];
    const files = {
      'shell.test.mjs': spawning("spawnSync('bash', ['-c', 'cat z.mjs']);"),
      'script.test.mjs': spawning("spawnSync('./run.sh');"),
      'execshell.test.mjs': spawning("execSync('cat z.mjs | cat', { stdio: 'ignore' });"),
      'binary.test.mjs': spawning("spawnSync('fgos', ['doctor']);"),
      'other.test.mjs': spawning("spawnSync('cat', ['z.mjs']);"),
      'optionshell.test.mjs': spawning("spawnSync('cat z.mjs', { shell: true });"),
      'index.test.mjs': ["import fs from 'node:fs';", "try { fs.readFileSync('.git/index'); } catch {}"],
      'plain.test.mjs': spawning(`spawnSync(${node}, ['z.mjs']);`, "spawnSync('git', ['ls-files'], { cwd: 'sub' });",
        "try { execSync('git ls-files', { cwd: 'sub', stdio: 'ignore' }); } catch {}", "spawnSync('true');"),
      'ignored.test.mjs': spawning("spawnSync('git', ['check-ignore', '-q', 'x'], { cwd: 'sub' });"),
      'excluded.test.mjs': spawning("spawnSync('git', ['ls-files', '--others', '--exclude-standard'], { cwd: 'sub' });"),
      'revparse.test.mjs': spawning("spawnSync('git', ['log', '-1'], { cwd: 'sub' });"),
    };
    const log = path.join(outside, 'deps.jsonl');
    for (const [name, lines] of Object.entries(files)) {
      fs.writeFileSync(path.join(dir, name), `${lines.join('\n')}\n`);
      const run = spawnSync(process.execPath, [`--import=${pathToFileURL(RECORDER).href}`, path.join(dir, name)], {
        cwd: dir, encoding: 'utf8', env: { ...process.env, NODE_OPTIONS: '', FGOS_TEST_DEP_OWNER: '', FGOS_TEST_DEP_LOG: log, FGOS_TEST_DEP_ROOT: dir },
      });
      assert.equal(run.status, 0, `${name}: ${run.stderr}`);
    }
    const unseen = new Set();
    const trees = {};
    for (const record of readRecords(log)) {
      if (record.incomplete) unseen.add(record.owner);
      if (record.trees) trees[record.owner] = record.trees;
    }
    assert.deepEqual([...unseen].sort(), ['binary.test.mjs', 'execshell.test.mjs', 'index.test.mjs', 'optionshell.test.mjs',
      'other.test.mjs', 'script.test.mjs', 'shell.test.mjs']);
    assert.deepEqual(trees, { 'excluded.test.mjs': ['sub'], 'ignored.test.mjs': ['sub'], 'revparse.test.mjs': ['sub'] });
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
    fs.rmSync(outside, { recursive: true, force: true });
  }
});

test('a git hook, an emptied environment and a shell asked for its version leave a record incomplete', { skip: process.platform === 'win32' }, () => {
  const dir = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'test-dep-recorder-hook-')));
  const outside = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'test-dep-recorder-hook-log-')));
  try {
    fs.writeFileSync(path.join(dir, 'z.mjs'), '');
    const env = { ...process.env, NODE_OPTIONS: '', GIT_CONFIG_GLOBAL: os.devNull, GIT_CONFIG_NOSYSTEM: '1' };
    for (const repo of ['bare', 'hooked', 'elsewhere']) spawnSync('git', ['init', '-q', path.join(dir, repo)], { env });
    fs.mkdirSync(path.join(dir, 'hooks'));
    fs.writeFileSync(path.join(dir, 'hooks', 'pre-commit'), '#!/bin/sh\ncat z.mjs >/dev/null\n', { mode: 0o755 });
    fs.writeFileSync(path.join(dir, 'hooked', '.git', 'hooks', 'pre-commit'), '#!/bin/sh\n', { mode: 0o755 });
    spawnSync('git', ['config', 'core.hooksPath', path.join(dir, 'hooks')], { cwd: path.join(dir, 'elsewhere'), env });
    const spawning = (...calls) => ["import { spawnSync, execSync } from 'node:child_process';", ...calls];
    const commit = (repo) => `spawnSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', 'commit', '-q', '--allow-empty', '-m', 'x'], { cwd: '${repo}' });`;
    const node = JSON.stringify(process.execPath);
    const files = {
      'hooked.test.mjs': spawning(commit('hooked')),
      'redirected.test.mjs': spawning(commit('elsewhere')),
      'flag.test.mjs': spawning(`spawnSync('git', ['-c', 'core.hooksPath=${path.join(dir, 'hooks')}', '-C', 'bare', 'commit', '--allow-empty', '-m', 'x']);`),
      'shelled.test.mjs': spawning("execSync('git -c user.name=t -c user.email=t@t commit -q --allow-empty -m x', { cwd: 'hooked', stdio: 'ignore' });"),
      'emptied.test.mjs': spawning(`spawnSync('env', ['-i', ${node}, 'z.mjs']);`),
      'shellversion.test.mjs': spawning("spawnSync('bash', ['--version']);"),
      'unhooked.test.mjs': spawning(commit('bare'), "spawnSync('git', ['log', '-1'], { cwd: 'hooked' });", `spawnSync('env', ['A=1', ${node}, 'z.mjs']);`),
    };
    const log = path.join(outside, 'deps.jsonl');
    for (const [name, lines] of Object.entries(files)) {
      fs.writeFileSync(path.join(dir, name), `${lines.join('\n')}\n`);
      const run = spawnSync(process.execPath, [`--import=${pathToFileURL(RECORDER).href}`, path.join(dir, name)], {
        cwd: dir, encoding: 'utf8', env: { ...env, FGOS_TEST_DEP_OWNER: '', FGOS_TEST_DEP_LOG: log, FGOS_TEST_DEP_ROOT: dir },
      });
      assert.equal(run.status, 0, `${name}: ${run.stderr}`);
    }
    const unseen = new Set(readRecords(log).filter((record) => record.incomplete).map((record) => record.owner));
    assert.deepEqual([...unseen].sort(), ['emptied.test.mjs', 'flag.test.mjs', 'hooked.test.mjs', 'redirected.test.mjs',
      'shelled.test.mjs', 'shellversion.test.mjs']);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
    fs.rmSync(outside, { recursive: true, force: true });
  }
});
