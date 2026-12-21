// tsk-5z0: a malformed `fgos` call leaves a record naming the call site. The calls here run through the native host,
// the one writer of the record (apps/fgos/src/invocation_doors.rs over packages/observe/rust/src/invocation_fault.rs,
// whose unit tests own the record's shape, key order, argv shape, redaction, log path, cap and file mode against
// test/rust-host/fixtures/invocation-fault-vectors.json); this file is the wiring proof of a whole call.
//
// Two properties matter more than the recording itself and are asserted
// throughout: a verb's own refusal is NOT a malformed call and must stay
// unrecorded, and nothing here may create a `.fgos/` that was not already
// there (ADR0020 — a linked worktree never carries one).

import '../helpers/process-tmp-root.mjs';
import { initializeWorkRepository } from '../helpers/work-store-release.mjs';
import { test } from 'node:test';
import { initFixtureRepo } from '../helpers/git-fixture.mjs';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync, spawnSync } from 'node:child_process';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, '../..');
const FAULT_LOG = 'invocation-faults.jsonl';
const HOST = process.env.FGOS_HOST_BIN;
assert.ok(HOST, 'the native host records the faults: run this file through node scripts/run-tests.mjs <file>');

// Every call, an unknown verb included, goes to the host: the payload entry records nothing.
function run(cwd, args) {
  return spawnSync(HOST, args, { cwd, encoding: 'utf8' });
}

function rawTmpCwd() {
  return fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-fault-'));
}

function tmpCwd() {
  const cwd = rawTmpCwd();
  initializeWorkRepository(cwd);
  assert.equal(run(cwd, ['init']).status, 0, 'tmpCwd(): "fgos init" failed to bootstrap .fgos/');
  return cwd;
}

function gitInit(cwd) {
  initFixtureRepo(cwd, { branch: 'main', ignore: '.fgos/locks/\n' });
}

// A store that is also a git repo — the shape most real faults happen in.
function tmpGitCwd() {
  const cwd = tmpCwd();
  gitInit(cwd);
  return cwd;
}

// A linked worktree, which by design carries no `.fgos/` of its own.
function tmpLinkedWorktree() {
  const main = tmpGitCwd();
  const wt = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-fault-wt-'));
  fs.rmdirSync(wt);
  execFileSync('git', ['worktree', 'add', '-q', '-b', 'tsk-5z0-fault-test', wt], { cwd: main });
  return { main, wt };
}

function faultLogPath(root) {
  return path.join(root, '.fgos', 'logs', FAULT_LOG);
}

function faultRecords(root) {
  const p = faultLogPath(root);
  if (!fs.existsSync(p)) return [];
  return fs.readFileSync(p, 'utf8').split('\n').filter(Boolean).map((line) => JSON.parse(line));
}

function eventLineCount(root) {
  const p = path.join(root, '.fgos', 'events.jsonl');
  if (!fs.existsSync(p)) return 0;
  return fs.readFileSync(p, 'utf8').split('\n').filter(Boolean).length;
}

test('an unknown verb is recorded with its argv, cwd and writer identity', () => {
  const cwd = tmpGitCwd();
  const result = run(cwd, ['nosuchverb', '--whatever']);

  assert.equal(result.status, 4);
  const records = faultRecords(cwd);
  assert.equal(records.length, 1, `expected exactly one record, got: ${JSON.stringify(records)}`);
  assert.equal(records[0].faultClass, 'unknown-verb');
  assert.equal(records[0].verb, 'nosuchverb');
  assert.deepEqual(records[0].argv, ['nosuchverb', '--whatever']);
  assert.equal(records[0].cwd, fs.realpathSync(cwd));
  assert.ok(records[0].writer?.id, 'a record must name who wrote it');
  assert.match(records[0].message, /unknown verb/);
});

test('a malformed worktree call exits 4 as a validation refusal, never 1, and is not recorded', () => {
  const cwd = tmpGitCwd();
  for (const args of [['worktree', 'frobnicate'], ['worktree', 'create'], ['worktree', 'remove', 'a', 'b']]) {
    const result = run(cwd, args);
    assert.equal(result.status, 4, `${args.join(' ')}: ${result.stderr}`);
  }
  assert.deepEqual(faultRecords(cwd), []);
});

test('recording never writes to events.jsonl', () => {
  const cwd = tmpGitCwd();
  const before = eventLineCount(cwd);
  run(cwd, ['nosuchverb']);

  assert.equal(eventLineCount(cwd), before, 'the fault log must not touch the event log');
  assert.equal(faultRecords(cwd).length, 1);
});

test('the fault is announced on stderr, after the error itself, and only when a record landed', () => {
  const cwd = tmpGitCwd();
  const recorded = run(cwd, ['nosuchverb']);
  const lines = recorded.stderr.split('\n').filter(Boolean);

  assert.equal(lines.length, 2, `expected the error plus one notice, got: ${JSON.stringify(lines)}`);
  assert.match(lines[0], /^fgos: unknown verb/, 'the original error line must come first, unchanged');
  assert.match(lines[1], new RegExp(`invocation fault recorded to .*${FAULT_LOG}$`));

  // Nowhere to record — no notice, and the error line is untouched.
  const nowhere = rawTmpCwd();
  const silent = run(nowhere, ['nosuchverb']);
  assert.equal(silent.status, 4);
  assert.doesNotMatch(silent.stderr, /invocation fault recorded/);
  assert.equal(silent.stderr.split('\n').filter(Boolean).length, 1);
});

test('a fault from a linked worktree records into the main checkout, never into the worktree', () => {
  const { main, wt } = tmpLinkedWorktree();
  assert.ok(!fs.existsSync(path.join(wt, '.fgos')));

  const result = run(wt, ['nosuchverb']);

  assert.equal(result.status, 4);
  assert.match(result.stderr, /unknown verb/, 'the existing refusal must be unchanged');
  assert.ok(
    !fs.existsSync(path.join(wt, '.fgos')),
    'recording must never create .fgos/ in a worktree (ADR0020)',
  );

  const records = faultRecords(main);
  assert.equal(records.length, 1, 'the record belongs in the one real store');
  assert.equal(records[0].faultClass, 'unknown-verb');
  assert.equal(records[0].cwd, fs.realpathSync(wt), 'the record must name where the bad call came from');
});

test('faults that differ each append a whole line, never a torn one', () => {
  const cwd = tmpGitCwd();
  const runs = [
    ['nosuchverb-one'],
    ['nosuchverb-two'],
    ['nosuchverb-three'],
  ].map((args) => run(cwd, args));

  for (const r of runs) assert.equal(r.status, 4);
  const records = faultRecords(cwd); // parses every line — a torn line throws here
  assert.equal(records.length, 3);
  assert.deepEqual(
    records.map((r) => r.argv[0]).sort(),
    ['nosuchverb-one', 'nosuchverb-three', 'nosuchverb-two'],
  );
});

test('the fault log is gitignored in this repo — recorded argv must never be committed', () => {
  const checked = spawnSync('git', ['check-ignore', `.fgos/logs/${FAULT_LOG}`], {
    cwd: REPO_ROOT,
    encoding: 'utf8',
  });
  assert.equal(
    checked.status,
    0,
    `.fgos/logs/${FAULT_LOG} must be gitignored: the records carry the raw argv of the bad call`,
  );
});
