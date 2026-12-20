import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { ensureGitAddon, root } from '../../scripts/git-addon.mjs';
import { createGitInspect } from '../../scripts/lib/git-ports.mjs';
import { readStagedManifest } from '../../scripts/lib/dev-host-manifest.mjs';
const built = ensureGitAddon();
const loader = { descriptor: { manifest: readStagedManifest(built.manifest), releaseRoot: root } };
const bytes = p => [...Buffer.from(p)];

test('Inspect marshals real byte paths, explicit absence, reads, pages and snapshots', () => {
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-p02-inspect-node-'));
  const repoPath = path.join(temp, 'repo'); fs.mkdirSync(repoPath);
  const git = (...args) => execFileSync('git', ['-C', repoPath, ...args], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim();
  try {
    git('init', '-q', '--initial-branch=trunk'); git('config', 'core.autocrlf', 'false'); git('config', 'user.name', 'Fixture'); git('config', 'user.email', 'fixture@example.invalid');
    // A non-UTF-8 name cannot exist on APFS (macOS refuses it with EILSEQ).
    const name = process.platform === 'win32'
      ? Buffer.from('strange [name]')
      : process.platform === 'darwin'
        ? Buffer.from([0x61, 0x0a, 0x09, 0x5b, 0x2a, 0x5d])
        : Buffer.from([0x61, 0xff, 0x0a, 0x09, 0x5b, 0x2a, 0x5d]);
    const weird = Buffer.concat([Buffer.from(repoPath + path.sep), name]);
    fs.writeFileSync(weird, Buffer.from([1,0,255,10])); git('add', '.'); git('commit', '-qm', 'first');
    const first = git('rev-parse', 'HEAD');
    fs.writeFileSync(path.join(repoPath, 'new'), 'second'); git('add', '.'); git('commit', '-qm', 'second'); const second = git('rev-parse', 'HEAD');
    const port = createGitInspect({ stateRoot: temp, repoPath, trustedMain: repoPath }, loader);
    assert.equal(port.resolveRepo().trustedMainRoot, repoPath);
    assert.equal(port.resolveRef({ name: 'refs/heads/trunk' }).oid, second);
    assert.deepEqual(port.resolveRef({ name: 'refs/heads/absent' }), { kind: 'absent' });
    assert.deepEqual(port.resolveTrunk(), { kind: 'known', value: 'refs/heads/trunk', source: 'attached-head' });
    assert.deepEqual(port.ancestry({ ancestor: first, descendant: second }), { answer: 'yes' });
    assert.deepEqual(port.ancestry({ ancestor: second, descendant: first }), { answer: 'no' });
    assert.deepEqual(port.compareContent({ before: first, after: second }), { equal: false });
    assert.deepEqual(port.diff({ before: first, after: second }).entries[0].path, bytes('new'));
    assert.equal(port.diffText({ before: first, after: second }), execFileSync('git', ['-C', repoPath, 'diff', '--no-relative', '--no-ext-diff', '--no-textconv', first, second, '--'], { encoding: 'utf8' }));
    assert.throws(() => port.diffText({ before: first, after: second, maxBytes: 16 }), /git-output-limit/);
    assert.throws(() => port.diffText({ before: first, after: second, maxBytes: 0 }), /invalid-diff-bound/);
    git('config', 'diff.external', 'false');
    assert.throws(() => port.diffText({ before: first, after: second }), /repository-config-untrusted/);
    git('config', '--unset', 'diff.external');
    assert.equal(port.lastPathCommitTime({files: ['new']}), Number(git('log', '-1', '--format=%ct', '--', 'new')));
    assert.equal(port.lastPathCommitTime({files: ['absent']}), null);
    assert.throws(() => port.lastPathCommitTime({files: ['../outside']}), /invalid-literal-path/);
    const blob = git('rev-parse', 'HEAD:new');
    const objects = port.readObjects({ oids: [blob, '1'.repeat(40)], maxBytes: 4096 });
    assert.deepEqual(objects, [{ kind: 'present', objectType: 'blob', bytes: bytes('second') }, { kind: 'missing' }]);
    const paths = port.pathsAtRevision({ revision: first, paths: [[...name], bytes('absent')], maxBlobBytes: 4096 });
    assert.deepEqual(paths[0].value.bytes, [1,0,255,10]); assert.equal(paths[1].value.kind, 'absent');
    fs.writeFileSync(weird, 'dirty'); fs.writeFileSync(path.join(repoPath, 'untracked'), 'new');
    const lock = path.join(repoPath, '.git', 'index.lock'); fs.writeFileSync(lock, 'foreign');
    const index = fs.readFileSync(path.join(repoPath, '.git', 'index'));
    const firstPage = port.status({ untracked: 'all', maxEntries: 1 }); assert.equal(firstPage.complete, false);
    const secondPage = port.status({ untracked: 'all', maxEntries: 1, cursor: firstPage.nextCursor }); assert.equal(secondPage.complete, true);
    assert.deepEqual(firstPage.entries[0].path, [...name]);
    assert.deepEqual(fs.readFileSync(path.join(repoPath, '.git', 'index')), index); assert.equal(fs.readFileSync(lock, 'utf8'), 'foreign');
    assert.throws(() => port.status(), /missing string: untracked/);
    assert.equal(port.listWorktrees().entries[0].branch, 'refs/heads/trunk');
    if (process.platform !== 'win32') {
      const snapshot = port.snapshotWrites({ paths: [bytes('missing')], maxBytes: 4096 });
      assert.equal(snapshot.head, second); assert.equal(snapshot.files.find(f => Buffer.from(f.path).toString() === 'missing').fingerprint.kind, 'missing');
      assert.throws(() => port.snapshotWrites({ paths: [bytes('../outside')], maxBytes: 4096 }), /invalid-literal-path/);
    }
    const outside = path.join(temp, 'outside'); fs.mkdirSync(outside);
    const nonRepo = createGitInspect({ stateRoot: temp, repoPath: outside, trustedMain: outside }, loader);
    assert.deepEqual(nonRepo.resolveRepo(), { notARepository: true });
  } finally { fs.rmSync(temp, { recursive: true, force: true }); }
});

// The constructor maps the driver's refusal through the addon's one operation() mapping; no other test reads the
// fields of a constructor error.
test('a GitInspect constructor refusal carries every field of the driver error', () => {
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-inspect-ctor-'));
  try {
    const repoPath = path.join(temp, 'repo'); fs.mkdirSync(repoPath);
    execFileSync('git', ['-C', repoPath, 'init', '-q']);
    const stateRoot = path.join(temp, 'state-root-is-a-file');
    fs.writeFileSync(stateRoot, 'not a directory');
    let refusal = null;
    try { createGitInspect({ stateRoot, repoPath, trustedMain: repoPath }, loader); } catch (error) { refusal = error; }
    assert.ok(refusal, 'a state root that is a file is refused');
    const fields = JSON.parse(refusal.message);
    for (const key of ['code', 'cause', 'retryable', 'operationId', 'receipt', 'exitCode', 'signal', 'stderr', 'detail']) {
      assert.ok(Object.hasOwn(fields, key), `${key} in ${refusal.message}`);
    }
  } finally {
    fs.rmSync(temp, { recursive: true, force: true });
  }
});
