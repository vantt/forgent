import '../helpers/process-tmp-root.mjs';
import { test, describe, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { createFakeHerdr } from '../helpers/fake-herdr-pane.mjs';
import { startTerminalHarness } from '../helpers/terminal-host-harness.mjs';
import { windowsGap } from '../cli/helpers/windows-gaps.mjs';

// The terminal-control port attaches only the caller's own pane, and no plugin skill
// calls herdr's pane rename or close directly. The /fgOS:terminal and
// /fgOS:terminal-close skills whose scripts used the port were retired in
// 6943966d04, with their cases here. The port is the real host route against a
// fake herdr binary whose panes belong to this test process.

const repo = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const skills = path.join(repo, 'plugins/fgOS/skills');
const hostBin = process.env.FGOS_HOST_BIN;

// The fake herdr, its sh wrapper and the host's herdr driver are POSIX-only: where that gap is open the port case
// below is skipped by name and the file scan still runs.
const herdrGap = windowsGap('confinement');

let harness;
let scratch;
let fake;
let binDir;
let allocationsDir;

// The fake reports shell_pid 100 for every pane; the port's attach needs the pane's
// shell to be an ancestor of the caller, so the wrapper reports this process instead,
// except for the pane named in FAKE_FOREIGN_PANE, whose shell is FAKE_FOREIGN_PID.
function installShims() {
  binDir = path.join(scratch, 'bin');
  fs.mkdirSync(binDir);
  fs.symlinkSync(hostBin, path.join(binDir, 'fgos'));
  fs.writeFileSync(
    path.join(binDir, 'herdr'),
    `#!/bin/sh
case "$1 $2" in
  "pane process-info")
    pid=${process.pid}
    [ "$4" = "$FAKE_FOREIGN_PANE" ] && pid=$FAKE_FOREIGN_PID
    "${fake.herdrBin}" "$@" | sed "s/\\"shell_pid\\":100/\\"shell_pid\\":$pid/" ;;
  *) exec "${fake.herdrBin}" "$@" ;;
esac
`,
    { mode: 0o755 },
  );
}

function openPane(label) {
  const out = spawnSync(fake.herdrBin, ['tab', 'create', '--label', label], { encoding: 'utf8' });
  return JSON.parse(out.stdout).result.root_pane.pane_id;
}

const callerEnv = (env = {}) => ({
  PATH: `${binDir}:${process.env.PATH}`,
  HOME: process.env.HOME,
  FGOS_STATE_ROOT: harness.stateRoot,
  HERDR_SOCKET_PATH: harness.socketPath,
  FGOS_HERDR_BIN: path.join(binDir, 'herdr'),
  FGOS_SESSION_ID: 'sess-skill',
  HERDR_ENV: '1',
  ...env,
});

/** A live process that is a sibling of the caller: it descends from this test, it is not an ancestor of anything it starts. */
function siblingProcess() {
  const sleeper = spawn('sleep', ['30'], { stdio: 'ignore' });
  after(() => sleeper.kill());
  return sleeper.pid;
}

// The hooks belong to this suite, never to the file: a run filtered by test name leaves a suite with no matching case
// without running its hooks, but runs a file-level `after` before an async `before` has finished, so the server that
// `before` opens is never closed and the process never ends.
describe('the terminal port against a fake herdr', { skip: herdrGap }, () => {
  before(async () => {
    assert.ok(hostBin, 'FGOS_HOST_BIN must name a host built from this checkout');
    harness = await startTerminalHarness();
    scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-terminal-skill-'));
    fake = createFakeHerdr(path.join(scratch, 'herdr'));
    installShims();
    allocationsDir = () => {
      const root = path.join(harness.stateRoot, 'terminal', 'herdr');
      const [incarnation] = fs.existsSync(root) ? fs.readdirSync(root) : [];
      return incarnation ? path.join(root, incarnation, 'allocations') : null;
    };
  });

  after(() => {
    fake?.cleanup();
    harness?.stop();
    if (scratch) fs.rmSync(scratch, { recursive: true, force: true });
  });

  test('attach names the refusal when the pane belongs to a sibling process, and records nothing', () => {
    const sibling = siblingProcess();
    const foreign = openPane('named-refusal');
    const attach = (pane, key, env) => {
      const out = spawnSync(hostBin, ['internal', 'terminal-control', 'attach', '--protocol', '1', '--json'], {
        input: JSON.stringify({ v: 1, herdrBin: path.join(binDir, 'herdr'), request: { key, pane } }),
        encoding: 'utf8',
        env: callerEnv(env),
      });
      assert.equal(out.status, 0, out.stderr);
      return JSON.parse(out.stdout);
    };
    const refused = attach(foreign, 'sess-sibling', { FAKE_FOREIGN_PANE: foreign, FAKE_FOREIGN_PID: String(sibling) });
    assert.equal(refused.result, 'unknown');
    assert.match(refused.reason, /^pane-not-owned: the shell of pane \S+ \(process \d+\) is not among the caller's ancestors/);
    assert.equal(attach(openPane('mine-direct'), 'sess-direct', {}).result, 'slot', 'a pane whose shell is the caller is taken');
    assert.equal(fs.existsSync(path.join(allocationsDir(), 'sess-sibling.json')), false);
  });
});

test('the plugin skills no longer call herdr pane rename or close', () => {
  const hits = [];
  for (const entry of fs.readdirSync(skills, { recursive: true, withFileTypes: true })) {
    if (!entry.isFile()) continue;
    const file = path.join(entry.parentPath, entry.name);
    fs.readFileSync(file, 'utf8').split('\n').forEach((text, i) => { if (/herdr pane (rename|close)/.test(text)) hits.push(`${file}:${i + 1}: ${text}`); });
  }
  assert.deepEqual(hits, []);
});
