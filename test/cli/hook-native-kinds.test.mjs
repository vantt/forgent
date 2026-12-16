import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync, execFileSync } from 'node:child_process';
import { activateGitFixture } from '../helpers/git-fixture.mjs';

const repo = path.resolve(fileURLToPath(new URL('../..', import.meta.url)));
const FGOS = path.join(repo, 'bin', 'fgos.mjs');

// A repository with no project of its own: the payload refuses before it reads anything.
function mkRepo() {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-retired-doors-'));
  execFileSync('git', ['init', '-q', '-b', 'main'], { cwd: root });
  activateGitFixture(root);
  return root;
}

test('the legacy payload refuses the native hook kinds by name instead of answering them', () => {
  const root = mkRepo();
  for (const kind of ['mailbox', 'mailbox-sync', 'dispatch-decide', 'decision-question']) {
    // boundary: the refusal is the legacy payload's own exit status and streams, seen by the CLI that runs the hook line
    const out = spawnSync(process.execPath, [FGOS, 'hook', kind, '--cli', 'claude', '--event', 'stop'], {
      cwd: root,
      encoding: 'utf8',
      input: JSON.stringify({ hook_event_name: 'Stop', session_id: 'x' }),
    });
    assert.equal(out.status, 1, out.stderr);
    assert.equal(out.stdout, '');
    assert.match(out.stderr, new RegExp(`hook kind "${kind}" is served by the native fgos host`));
  }
});
