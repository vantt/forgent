import '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { fixture, installFetchMapping, LEDGER, MACHINE } from './host-fixture.mjs';
import { macosGap } from '../helpers/macos-gaps.mjs';

const row = (status) => status.streams.find((s) => s.stream === LEDGER);
const ownRef = `refs/fgos/events/${MACHINE}`;

test('status exposes real open counts, receipt, refs and linked/subdir discovery', { skip: macosGap('store') }, (t) => {
  const f = fixture(t, { remote: true }); installFetchMapping(f); f.write();
  let got = f.events(['status']);
  const unsealed = row(got).unsealedCount;
  assert.ok(unsealed >= 1);
  assert.equal(got.machineId, MACHINE); assert.deepEqual(got.missing, []);
  assert.ok(got.guarantee); assert.equal(got.remoteUrl, path.join(f.temp, 'remote'));
  // A sync seals every ledger; `events seal --stream` names only the plain ones.
  f.events(['sync', '--no-push']);
  got = f.events(['status']);
  assert.ok(got.refs[ownRef]);
  assert.equal(row(got).unsealedCount, 0);
  assert.equal(row(got).lastReceipt.lastSeq, unsealed);
  const linked = path.join(f.temp, 'linked'); f.git('worktree', 'add', '-qb', 'linked', linked);
  fs.mkdirSync(path.join(linked, 'sub'));
  assert.equal(f.events(['status'], { cwd: path.join(linked, 'sub') }).storeId, got.storeId);
});
// Integrity errors need two writers with one clone id: apps/fgos/src/wiring/doctor/store.rs
// (two_events_under_one_number_fail_the_incidents_row) owns that case.
test('status reports what the doctor pointer counts: orphan branch refs, skipped peer mirrors and the sync warning kept for them', { skip: macosGap('store') }, (t) => {
  const f = fixture(t, { remote: true }); installFetchMapping(f); f.write();
  f.git('update-ref', `refs/fgos/branch-events/${MACHINE}/gone`, 'HEAD');
  assert.deepEqual(f.events(['status']).orphanBranches, ['branch:gone']);
  // A peer pushed a ref whose commit is no sealed history (no seal.json).
  const remote = (...args) => execFileSync('git', ['-C', path.join(f.temp, 'remote'), ...args], { encoding: 'utf8', input: '',
    env: { ...process.env, GIT_AUTHOR_NAME: 'Peer', GIT_AUTHOR_EMAIL: 'peer@example.test', GIT_COMMITTER_NAME: 'Peer', GIT_COMMITTER_EMAIL: 'peer@example.test' } }).trim();
  remote('update-ref', 'refs/fgos/events/peer-bb', remote('commit-tree', '-m', 'not a seal', remote('mktree')));
  f.events(['sync']);
  const got = f.events(['status']);
  assert.match(got.skippedMirrors.map((m) => `${m.code} ${m.refName}`).join(), /store-[a-z-]+ refs\/fgos\/remotes\/origin\/events\/peer-bb/, 'the read skipped the mirror by name');
  assert.ok(got.sync.warnings.some((w) => w.includes('peer-bb')), 'the warning the sync kept is reported');
  assert.equal(got.lastPush.error ?? null, null);
});
test('status never prints the credentials of a remote URL: Git redacts userinfo and query before any verb sees it', { skip: macosGap('store') }, (t) => {
  const f = fixture(t, { remote: true });
  f.git('remote', 'set-url', 'origin', 'https://user:ghp_secret@example.test/repo.git?token=querysecret');
  const got = f.events(['status']);
  assert.equal(got.remoteUrl, 'https://[redacted]@example.test/repo.git?[redacted]');
  assert.doesNotMatch(JSON.stringify(got), /ghp_secret|querysecret/, 'neither the status fields nor the whole facts carry the credential');
});
test('sync waits, seals and records actual fetch/push; no-push preserves last push', { skip: macosGap('store') }, (t) => {
  const f = fixture(t, { remote: true }); installFetchMapping(f); f.write();
  const got = f.events(['sync']);
  assert.equal(got.status.aheadBehind.ahead, 0); assert.ok(got.status.lastPush.time); assert.ok(got.status.lastFetch.time);
  const second = f.events(['sync', '--no-push']);
  assert.deepEqual(second.status.lastPush, got.status.lastPush);
});
test('JSONL export writes canonical reader order, cursors and refuses existing output', { skip: macosGap('store') }, (t) => {
  const f = fixture(t); f.write();
  const lines = (dir) => fs.readFileSync(path.join(dir, 'events.jsonl'), 'utf8').split('\n').filter(Boolean).map((line) => JSON.parse(line));
  const out = path.join(f.temp, 'export'); const result = f.events(['export', '--out', out, '--stream', LEDGER]);
  const first = lines(out);
  assert.ok(first.length >= 1);
  assert.deepEqual(first.map((e) => e.seq), first.map((_, i) => i + 1));
  assert.notEqual(f.run(['events', 'export', '--out', out, '--stream', LEDGER]).status, 0);
  const none = path.join(f.temp, 'none'); f.events(['export', '--out', none, '--since', JSON.stringify(result.cursor)]);
  assert.deepEqual(lines(none), []);
  f.write('Which late form do we keep?');
  const delta = path.join(f.temp, 'delta'); f.events(['export', '--out', delta, '--since', JSON.stringify(result.cursor)]);
  assert.equal(lines(delta)[0].seq, first.length + 1);
});

test('ahead and behind count only commits outside the opposite tip ancestry', { skip: macosGap('store') }, (t) => {
  const f = fixture(t, { remote: true }); installFetchMapping(f);
  f.write(); f.events(['sync', '--no-push']);
  const first = f.git('rev-parse', ownRef);
  f.write('Which late form do we keep?'); f.events(['sync', '--no-push']);
  const second = f.git('rev-parse', ownRef);
  const mirror = `refs/fgos/remotes/origin/events/${MACHINE}`;
  const aheadBehind = () => f.events(['status']).aheadBehind;
  f.git('update-ref', mirror, first);
  assert.deepEqual(aheadBehind(), { ahead: 1, behind: 0 });
  f.git('update-ref', mirror, second);
  f.git('update-ref', ownRef, first);
  assert.deepEqual(aheadBehind(), { ahead: 0, behind: 1 });
  f.git('update-ref', ownRef, second);
  assert.deepEqual(aheadBehind(), { ahead: 0, behind: 0 });
});
