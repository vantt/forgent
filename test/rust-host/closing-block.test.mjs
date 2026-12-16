// What `fgctl init`, `upgrade` and `repair` print and exit with once the activation is done: the closing block built
// from `fgos doctor --json`. The doctor is the host's; the rows of the Node-owned layers come from the payload's
// rows bridge, which one release copy answers with canned rows, so the block's wiring (stdout, exit code,
// transaction record) is proven independently of the machine running the test; the block's wording has its own unit
// tests beside `closing_block`.
import '../helpers/process-tmp-root.mjs';
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { computeArtifactDigest, hashFile } from '../../scripts/lib/release-artifact.mjs';
import { gatewayTokenPath } from '../helpers/config-fixture.mjs';
import { useReleaseFixture, useInitializedWorkspace, fixture, runFgctl, runFgctlRaw, removeStateHome } from './fgctl-init-fixture.mjs';

useReleaseFixture();

// What the bridge answers per row id; every row it is not told about passes. Only rows the registry still bridges
// (owner `bridge:*`) reach it, so the canned ids are bridged rows. The registry decides the level of a row and the
// fix of a failing one: a fail of a row a registered fix repairs names `fgos doctor --fix`.
const CANNED = {
  ok: {},
  pending: { 'domain-registry-compiled': { passed: true, message: 'warning: compiled with drift', fixCommand: 'fgos doctor --fix' } },
  failing: {
    'domain-registry-compiled': { passed: false, message: 'the registry is not compiled' },
  },
};

/** The payload's rows bridge of a release copy, replaced by one that answers from `CANNED_DOCTOR` and logs each call. */
const CANNED_BRIDGE = `import fs from 'node:fs';
const input = JSON.parse(fs.readFileSync(0, 'utf8'));
if (process.env.CALL_LOG) fs.appendFileSync(process.env.CALL_LOG, 'doctor ' + input.phase + '\\n');
const canned = JSON.parse(process.env.CANNED_DOCTOR ?? '{}');
const write = (kind, body) => fs.writeSync(1, '\\u001eFGOS-DOCTOR-BRIDGE ' + JSON.stringify({ kind, ...body }) + '\\n');
for (const id of input.ids) {
  if (input.phase === 'fix') write('fix', { id, changed: false, message: 'canned' });
  else write('row', { id, ...(canned[id] ?? { passed: true, message: 'fine' }) });
}
write('end', { count: input.ids.length });
`;

/** A copy of the fixture release whose rows bridge answers the canned rows, and whose payload logs its own calls. */
function releaseWithCannedDoctor() {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgctl-closing-rel-'));
  fs.cpSync(fixture.releaseDir, dir, { recursive: true });
  const payload = path.join(dir, 'libexec', 'legacy-node');
  const mjs = path.join(payload, 'bin', 'fgos.mjs');
  const original = fs.readFileSync(mjs, 'utf8');
  const lineEnd = original.indexOf('\n');
  const injection = `if (process.env.CALL_LOG) (await import('node:fs')).appendFileSync(process.env.CALL_LOG, process.argv.slice(2).join(' ') + '\\n');\n`;
  fs.writeFileSync(mjs, original.slice(0, lineEnd + 1) + injection + original.slice(lineEnd + 1));
  const bridge = path.join(payload, 'src', 'setup', 'doctor-bridge.mjs');
  fs.writeFileSync(bridge, CANNED_BRIDGE);
  const manifestPath = path.join(dir, 'manifest.json');
  const manifest = JSON.parse(fs.readFileSync(manifestPath, 'utf8'));
  const digest = hashFile(mjs);
  for (const f of manifest.files) {
    if (f.path === 'libexec/legacy-node/bin/fgos.mjs') {
      f.digest = digest;
      f.size = fs.statSync(mjs).size;
    }
    if (f.path === 'libexec/legacy-node/src/setup/doctor-bridge.mjs') {
      f.digest = hashFile(bridge);
      f.size = fs.statSync(bridge).size;
    }
  }
  manifest.components.legacyNode.digest = digest;
  delete manifest.artifactDigest;
  manifest.artifactDigest = computeArtifactDigest(manifest);
  fs.writeFileSync(manifestPath, JSON.stringify(manifest, null, 2) + '\n');
  return { dir, digest: manifest.artifactDigest };
}

// One canned copy for the file: init copies it into each case's own state home and never writes into it.
let release = null;
before(() => {
  release = releaseWithCannedDoctor();
});
after(() => {
  if (release) fs.rmSync(release.dir, { recursive: true, force: true });
});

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
  return [bin, path.dirname(process.execPath), '/usr/bin', '/bin'].join(path.delimiter);
}

const transactionStatus = (state) => {
  const dir = path.join(state, 'installs');
  const [file] = fs.readdirSync(dir);
  return JSON.parse(fs.readFileSync(path.join(dir, file), 'utf8')).status;
};

// The tail steps only: the payload also logs the hook calls that `doctor --fix` makes, and the bridge each of its calls.
// The bridge runs each stretch of fixes it still owns as one call, and the host runs the others itself, so a doctor
// that fixes calls it once per stretch: consecutive `doctor fix` entries are one step here.
const calls = (log) => (fs.existsSync(log) ? fs.readFileSync(log, 'utf8').trim().split('\n') : [])
  .filter((c) => /^(init|doctor)\b/.test(c))
  .filter((call, at, all) => !(call === 'doctor fix' && all[at - 1] === 'doctor fix'));

test('init ends on Ready and one runnable next step, exits 0 and completes the transaction when doctor is ok; a clean doctor ends the tail after init and one doctor run, and a rerun of the active release says nothing to do', () => {
  withProject(({ home, state, proj }) => {
    const PATH = withHostPackagingRows(home, proj);
    const log = path.join(home, 'calls.log');
    const env = { ...machineEnv(home), PATH, CANNED_DOCTOR: JSON.stringify(CANNED.ok), CALL_LOG: log };
    const first = runFgctlRaw(['init', '--from', release.dir], { cwd: proj, stateHome: state, env });
    assert.equal(first.status, 0, first.stderr);
    const lines = first.stdout.trim().split('\n');
    assert.match(lines[0], new RegExp(`^Ready: fgOS (.+ )?active \\(${release.digest.slice(7, 19)}\\)$`));
    assert.match(lines[1], /^Next: .*fgos run "<prompt>"$/);
    assert.equal(lines.length, 2);
    assert.equal(transactionStatus(state), 'complete');
    // `init` creates the Git journal, so a fresh project's first doctor is clean: init, then one doctor run.
    assert.deepEqual(calls(log), ['doctor work-store-init', 'doctor check'], 'init always runs (it asks the bridge for the Work store)');
    fs.rmSync(log);

    for (const args of [['init', '--from', release.dir], ['upgrade', '--from', release.dir]]) {
      const again = runFgctlRaw(args, { cwd: proj, stateHome: state, env });
      assert.equal(again.status, 0, `${args[0]}: ${again.stderr}`);
      assert.match(again.stdout, /^nothing to do: fgOS (.+ )?already active, doctor ok\nNext: .*fgos run "<prompt>"\n$/, args[0]);
      assert.deepEqual(calls(log), ['doctor work-store-init', 'doctor check'], `${args[0]} runs init and one doctor`);
      fs.rmSync(log);
    }
    assert.equal(transactionStatus(state), 'complete');

    const repaired = runFgctlRaw(['repair'], { cwd: proj, stateHome: state, env });
    assert.equal(repaired.status, 0, repaired.stderr);
    assert.match(repaired.stdout, /^Ready: fgOS (.+ )?active /, 'repair re-publishes, so it is never a no-op');
    assert.deepEqual(calls(log), ['doctor work-store-init', 'doctor check']);
  });
});

test('a doctor that still names a fix runs doctor --fix (its fixes, then its rows) and a second doctor before the closing block', () => {
  withProject(({ home, state, proj }) => {
    const PATH = withHostPackagingRows(home, proj);
    const log = path.join(home, 'calls.log');
    const env = { ...machineEnv(home), PATH, CANNED_DOCTOR: JSON.stringify(CANNED.pending), CALL_LOG: log };
    assert.equal(runFgctlRaw(['init', '--from', release.dir], { cwd: proj, stateHome: state, env }).status, 0);
    fs.rmSync(log);
    const again = runFgctlRaw(['init', '--from', release.dir], { cwd: proj, stateHome: state, env });
    assert.equal(again.status, 0, again.stderr);
    assert.match(again.stdout, /^Ready: already up to date at /);
    // No fix is bridged any more, so the --fix run reaches the bridge only for its rows: three row judgments, the
    // first doctor's, the --fix run's and the second doctor's.
    assert.deepEqual(calls(log), ['doctor work-store-init', 'doctor check', 'doctor check', 'doctor check']);
  });
});

test('init lists each failing check with its fix, exits 2 (precondition) and marks the transaction degraded when doctor is not ok', () => {
  withProject(({ home, state, proj }) => {
    const PATH = withHostPackagingRows(home, proj);
    const env = { ...machineEnv(home), PATH, CANNED_DOCTOR: JSON.stringify(CANNED.failing) };
    const res = runFgctlRaw(['init', '--from', release.dir], { cwd: proj, stateHome: state, env });
    assert.equal(res.status, 2, 'precondition, the exit-code table\'s code for a ready-later release');
    assert.equal(res.stdout, '1 check needs you:\n  1. domain-registry-compiled: the registry is not compiled\n');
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
