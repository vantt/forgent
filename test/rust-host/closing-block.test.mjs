// What `fgctl init`, `upgrade` and `repair` print and exit with once the activation is done: the closing block built
// from `fgos doctor --json`. The doctor is the host's, judged over a project this file sets up so that every row it
// reads passes, fails or names a fix on purpose; the block's wording has its own unit tests beside `closing_block`.
import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { gatewayTokenPath } from '../helpers/config-fixture.mjs';
import { useReleaseFixture, useInitializedWorkspace, fixture, runFgctl, runFgctlRaw, removeStateHome } from './fgctl-init-fixture.mjs';
import { macosGap } from '../helpers/macos-gaps.mjs';
import { windowsGap } from '../cli/helpers/windows-gaps.mjs';

useReleaseFixture();

// Init copies the fixture release into each case's own state home and never writes into it.
const release = { get dir() { return fixture.releaseDir; }, get digest() { return fixture.digest; } };

function withProject(fn) {
  const home = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-closing-home-'));
  const state = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-closing-state-'));
  const proj = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-closing-proj-'));
  try {
    execFileSync('git', ['init'], { cwd: proj, stdio: 'ignore' });
    execFileSync('git', ['config', 'user.name', 'Test User'], { cwd: proj });
    execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: proj });
    return fn({ home, state, proj });
  } finally {
    removeStateHome(state);
    for (const d of [home, proj]) fs.rmSync(d, { recursive: true, force: true });
  }
}

/** The machine files a machine that has been set up holds (the gateway token and the confinement backend registry):
 * the host judges them itself, so a doctor over a bare home would name a fix. */
function withMachineFiles(home) {
  const token = gatewayTokenPath(path.join(home, '.fgos'));
  fs.mkdirSync(path.dirname(token), { recursive: true, mode: 0o700 });
  fs.writeFileSync(token, 'closing-block-token\n', { mode: 0o600 });
  const registry = { contract: 'confinement-backend-registry.v1', confinementBackends: { bwrap: { type: 'bwrap', enabled: true, executable: '/usr/bin/bwrap' } } };
  fs.writeFileSync(path.join(home, '.fgos', 'confinement-backends.json'), `${JSON.stringify(registry)}\n`);
}

/** The machine environment of a case: its own home, and a temp and cache dir under it. The host's confinement rows
 * (`confinement-orphaned-resources-reaped`, `credential-copies-retained`) scan the temp and cache roots, so an
 * inherited TMPDIR would hand them whatever other runs on this machine left there. */
function machineEnv(home) {
  const tmp = path.join(home, 'tmp');
  fs.mkdirSync(tmp, { recursive: true });
  return { HOME: home, TMPDIR: tmp, XDG_CACHE_HOME: path.join(home, '.cache') };
}

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');

/** What the host's own packaging rows read in a project that is set up: the Claude Code hook file the table writes
 * (its bytes are the recorded install of the hook vectors), and a project launcher first on PATH (the launcher body
 * is the one file the doctor compares against). Returns the PATH the run needs. */
function withHostPackagingRows(home, proj) {
  withMachineFiles(home);
  const vectors = JSON.parse(fs.readFileSync(path.join(REPO, 'packages/distribution/rust/tests/goldens/agent-hooks-vectors.json'), 'utf8'));
  const settings = vectors.cases.find((c) => c.id === 'claude-fresh-default').install.files['.claude/settings.json'];
  fs.mkdirSync(path.join(proj, '.claude'), { recursive: true });
  fs.writeFileSync(path.join(proj, '.claude', 'settings.json'), settings);
  // A set-up project also pins Claude Code's shell to a bash the doctor's probe accepts, as the install does.
  const bash = ['/bin/bash', '/usr/bin/bash'].find((candidate) => fs.existsSync(candidate));
  fs.writeFileSync(path.join(proj, '.claude', 'settings.local.json'), `${JSON.stringify({ env: { CLAUDE_CODE_SHELL: bash } })}\n`);
  const bin = path.join(home, 'bin');
  fs.mkdirSync(bin, { recursive: true });
  fs.writeFileSync(path.join(bin, 'fgos'), fs.readFileSync(path.join(REPO, 'packages/distribution/rust/src/launcher.sh')), { mode: 0o755 });
  // A Windows machine has no /usr/bin: git and the system tools come from the machine's own PATH.
  const system = process.platform === 'win32' ? [process.env.PATH ?? ''] : ['/usr/bin', '/bin'];
  return [bin, path.dirname(process.execPath), ...system].join(path.delimiter);
}

const transactionStatus = (state) => {
  const dir = path.join(state, 'installs');
  const [file] = fs.readdirSync(dir);
  return JSON.parse(fs.readFileSync(path.join(dir, file), 'utf8')).status;
};

// The doctor runs of a tail, read from the host's invocation records (`FGOS_INVOCATION_RECORD_PATH`): one
// `doctor.run` record per `fgos doctor` call, `--fix` included.
const doctorRuns = (records) => (fs.existsSync(records) ? fs.readFileSync(records, 'utf8').trim().split('\n') : [])
  .filter((line) => line && JSON.parse(line).operation_id === 'doctor.run').length;

test('init ends on Ready and one runnable next step, exits 0 and completes the transaction when doctor is ok; a clean doctor ends the tail after init and one doctor run, and a rerun of the active release says nothing to do', { skip: macosGap('git-wal', 'event-store') || windowsGap('hook-shim-probe') }, () => {
  withProject(({ home, state, proj }) => {
    const PATH = withHostPackagingRows(home, proj);
    const log = path.join(home, 'records.jsonl');
    const env = { ...machineEnv(home), PATH, FGOS_INVOCATION_RECORD_PATH: log };
    const first = runFgctlRaw(['init', '--from', release.dir], { cwd: proj, stateHome: state, env });
    assert.equal(first.status, 0, first.stderr);
    const lines = first.stdout.trim().split('\n');
    assert.match(lines[0], new RegExp(`^Ready: fgOS (.+ )?active \\(${release.digest.slice(7, 19)}\\)$`));
    assert.match(lines[1], /^Next: .*fgos run "<prompt>"$/);
    assert.equal(lines.length, 2);
    assert.equal(transactionStatus(state), 'complete');
    // `init` creates the Git journal, so a fresh project's first doctor is clean: init, then one doctor run.
    assert.equal(doctorRuns(log), 1, 'a clean doctor ends the tail after one doctor run');
    fs.rmSync(log);

    for (const args of [['init', '--from', release.dir], ['upgrade', '--from', release.dir]]) {
      const again = runFgctlRaw(args, { cwd: proj, stateHome: state, env });
      assert.equal(again.status, 0, `${args[0]}: ${again.stderr}`);
      assert.match(again.stdout, /^nothing to do: fgOS (.+ )?already active, doctor ok\nNext: .*fgos run "<prompt>"\n$/, args[0]);
      assert.equal(doctorRuns(log), 1, `${args[0]} runs init and one doctor`);
      fs.rmSync(log);
    }
    assert.equal(transactionStatus(state), 'complete');

    const repaired = runFgctlRaw(['repair'], { cwd: proj, stateHome: state, env });
    assert.equal(repaired.status, 0, repaired.stderr);
    assert.match(repaired.stdout, /^Ready: fgOS (.+ )?active /, 'repair re-publishes, so it is never a no-op');
    assert.equal(doctorRuns(log), 1);
  });
});

test('a doctor that still names a fix runs doctor --fix and a second doctor before the closing block', { skip: macosGap('git-wal', 'event-store') || windowsGap('hook-shim-probe') }, () => {
  withProject(({ home, state, proj }) => {
    const PATH = withHostPackagingRows(home, proj);
    const log = path.join(home, 'records.jsonl');
    const env = { ...machineEnv(home), PATH, FGOS_INVOCATION_RECORD_PATH: log };
    // A missing gateway token fails a row its registered fix repairs: the first doctor names `fgos doctor --fix`.
    const token = gatewayTokenPath(path.join(home, '.fgos'));
    assert.equal(runFgctlRaw(['init', '--from', release.dir], { cwd: proj, stateHome: state, env }).status, 0);
    fs.rmSync(log);
    fs.rmSync(token);
    const again = runFgctlRaw(['init', '--from', release.dir], { cwd: proj, stateHome: state, env });
    assert.equal(again.status, 0, again.stderr);
    assert.match(again.stdout, /^Ready: already up to date at /);
    assert.ok(fs.existsSync(token), 'doctor --fix wrote the token');
    // The first doctor, the --fix run and the second doctor.
    assert.equal(doctorRuns(log), 3);
  });
});

test('init lists each failing check with its fix, exits 2 (precondition) and marks the transaction degraded when doctor is not ok', { skip: macosGap('git-wal', 'event-store') || windowsGap('hook-shim-probe') }, () => {
  withProject(({ home, state, proj }) => {
    const PATH = withHostPackagingRows(home, proj);
    // A project that ships fgOS's own pre-commit guard with core.hooksPath unwired fails a release row no fix repairs.
    // The row must be a release row, or init does not stop; a test in apps/fgos/src/wiring/doctor/mod.rs checks that.
    fs.mkdirSync(path.join(proj, '.githooks'));
    fs.writeFileSync(path.join(proj, '.githooks', 'pre-commit'), '#!/bin/sh\n# str65-worktree-isolation-enforcement\nexit 0\n', { mode: 0o755 });
    const env = { ...machineEnv(home), PATH };
    const res = runFgctlRaw(['init', '--from', release.dir], { cwd: proj, stateHome: state, env });
    assert.equal(res.status, 2, 'precondition, the exit-code table\'s code for a ready-later release');
    assert.match(res.stdout, /^1 check needs you:\n  1\. main-checkout-hook-wired: core\.hooksPath not wired to \.githooks/);
    assert.match(res.stderr, /not ready/);
    assert.equal(transactionStatus(state), 'ready-degraded');
    assert.ok(fs.existsSync(path.join(proj, '.fgos', 'installation', 'activation.json')), 'the release stays activated');
  });
});

// One plain init for the cases that only read the activated workspace or re-run the same release on it. Its pin names
// a release tag, so repair has a tag to keep; each case restores the workspace as the init left it.
const taggedPin = () => ({ schemaVersion: 1, projectRuntime: { policy: 'exact-digest', artifactDigest: fixture.digest, releaseVersion: 'v1.2.0', channel: null, allowPrerelease: false } });
const tagged = useInitializedWorkspace(() => fixture.releaseDir, {
  tag: 'closing-tagged',
  ownHome: true,
  prepare: ({ proj }) => {
    fs.mkdirSync(path.join(proj, '.fgos'), { recursive: true });
    fs.writeFileSync(path.join(proj, '.fgos', 'distribution.json'), JSON.stringify(taggedPin()));
  },
});

test('verify prints one line naming the short digest of the verified release', () => {
  const { home, state, proj } = tagged.restore();
  const res = runFgctlRaw(['verify'], { cwd: proj, stateHome: state, env: { HOME: home } });
  assert.equal(res.status, 0, res.stderr);
  assert.equal(res.stdout, `verified ${fixture.digest.slice(7, 19)}\n`);
});

test('status ends with one line naming the active release, or the command to run when there is none', () => {
  withProject(({ home, state, proj }) => {
    const empty = runFgctlRaw(['status'], { cwd: proj, stateHome: state, env: { HOME: home } });
    assert.equal(empty.stdout.trim().split('\n').pop(), 'no active release in this workspace; run fgctl init');
  });
  const { home, state, proj } = tagged.restore();
  const active = runFgctlRaw(['status'], { cwd: proj, stateHome: state, env: { HOME: home } });
  assert.equal(active.stdout.trim().split('\n').pop(), `active ${fixture.digest.slice(7, 19)}`);
});

test('repair keeps the release tag the committed pin already names', () => {
  const { home, state, proj } = tagged.restore();
  const pinPath = path.join(proj, '.fgos', 'distribution.json');
  const pin = taggedPin();
  assert.deepEqual(JSON.parse(fs.readFileSync(pinPath, 'utf8')), pin, 'precondition: init keeps the tag');
  const repaired = runFgctl(['repair'], { cwd: proj, stateHome: state, env: { HOME: home } });
  assert.equal(repaired.status, 0, repaired.stderr);
  assert.deepEqual(JSON.parse(fs.readFileSync(pinPath, 'utf8')), pin, 'repair re-publishes the same release, so the pin stays as committed');
});

test('an upgrade to the release that is already active names the active release digest in its up-to-date line', () => {
  const { home, state, proj } = tagged.restore();
  const res = runFgctl(['upgrade', '--from', fixture.releaseDir], { cwd: proj, stateHome: state, env: { HOME: home } });
  assert.match(res.stderr, /^fgctl: up to date with the release \(/m, res.stderr);
  assert.match(res.stderr, new RegExp(`^fgctl: up to date with the release \\(${fixture.digest.slice(7, 19)}\\)$`, 'm'), res.stderr);
});
