// The help door through the real Rust host: an agent in a project with no
// bin/ only has the installed `fgos`, so `fgos --help --json` and
// `fgos <verb> --help --json` must work through the host for every route
// kind, never run the verb, and keep R3 (an unlisted selector fails closed).
// The host's help renderer is proven by the unit tests of apps/fgos/src/help.rs;
// this file proves the door: the installed binary, the bytes of the committed
// manifest and no side effects.
// The cases run the installed door itself: one release staged from this
// checkout per file (real manifest, real host, real content payload), whose
// `bin/fgos` finds its own manifest. One case also goes through the `fgos:dev`
// door (scripts/run-rust-dev-host.mjs), which stages a release per call; there
// only Cargo is substituted, by a stub that links the real native addon and a
// small `sh` script (`exec`ing FGOS_HOST_BIN) so the 60 s spawn never copies the
// ~346 MB debug host binary (dev-host.test.mjs proves byte-exact host staging).
import '../helpers/process-tmp-root.mjs';
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { buildRustDistribution, listPayloadSourceFiles } from '../../scripts/build-rust-distribution.mjs';
import { nativeAddonLibraryName } from '../../scripts/lib/release-artifact.mjs';
import { ensureGitAddon } from '../helpers/git-addon.mjs';
import { parseYaml } from '../../scripts/lib/yaml.mjs';
import { windowsGap } from '../cli/helpers/windows-gaps.mjs';

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const ROUTES = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, 'packages/host-runtime/contracts/command-routes.json'), 'utf8'));
const MANIFEST_BYTES = fs.readFileSync(path.join(REPO_ROOT, 'packages/host-runtime/contracts/command-manifest.json'), 'utf8');
const MANIFEST = JSON.parse(MANIFEST_BYTES);
const BINARY_NAME = process.platform === 'win32' ? 'fgos.exe' : 'fgos';
const HOST_BIN = process.env.FGOS_HOST_BIN;

const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-help-routes-'));
after(() => fs.rmSync(scratch, { recursive: true, force: true }));
const release = path.join(scratch, 'release');
before(() => buildRustDistribution({ outDir: release, repoRoot: REPO_ROOT }));

const shQuote = (value) => `'${value.replaceAll("'", "'\\''")}'`;

function stubCargo() {
  const dir = path.join(scratch, 'cargo-stub');
  if (!fs.existsSync(dir)) {
    fs.mkdirSync(dir);
    const hostShim = path.join(dir, 'fgos-host');
    fs.writeFileSync(hostShim, `#!/bin/sh\nexec ${shQuote(HOST_BIN)} "$@"\n`, { mode: 0o755 });
    fs.writeFileSync(path.join(dir, 'package.json'), '{"type":"module"}\n');
    fs.writeFileSync(
      path.join(dir, 'cargo'),
      `#!${process.execPath}\nimport fs from 'node:fs';\nimport path from 'node:path';\nconst out = path.join(process.env.CARGO_TARGET_DIR, 'debug');\nfs.mkdirSync(out, { recursive: true });\nconst link = (source, destination) => { fs.rmSync(destination, { force: true }); fs.symlinkSync(source, destination); };\nlink(${JSON.stringify(hostShim)}, path.join(out, ${JSON.stringify(BINARY_NAME)}));\nlink(process.env.HELP_TEST_NATIVE_ADDON, path.join(out, ${JSON.stringify(nativeAddonLibraryName())}));\n`,
      { mode: 0o755 },
    );
  }
  return dir;
}

let builtAddon;
const nativeAddon = () => (builtAddon ??= ensureGitAddon().addon);

let devCheckoutDir;
function devCheckout() {
  if (devCheckoutDir) return devCheckoutDir;
  assert.ok(HOST_BIN && fs.existsSync(HOST_BIN), `set FGOS_HOST_BIN to a host built from this checkout (npm test does): ${HOST_BIN}`);
  const checkout = path.join(scratch, 'dev-checkout');
  fs.mkdirSync(checkout, { recursive: true });
  for (const relative of listPayloadSourceFiles(REPO_ROOT, HOST_BIN)) {
    const destination = path.join(checkout, relative);
    fs.mkdirSync(path.dirname(destination), { recursive: true });
    fs.copyFileSync(path.join(REPO_ROOT, relative), destination);
  }
  fs.copyFileSync(path.join(REPO_ROOT, 'Cargo.lock'), path.join(checkout, 'Cargo.lock'));
  // The payload carries no Node code: the dev door (scripts/run-rust-dev-host.mjs) and what it imports come from the
  // checkout's own trees.
  for (const tree of ['scripts', 'src', 'bin']) {
    if (fs.existsSync(path.join(REPO_ROOT, tree))) fs.cpSync(path.join(REPO_ROOT, tree), path.join(checkout, tree), { recursive: true });
  }
  return (devCheckoutDir = checkout);
}

/** The installed `fgos` of the staged release; it finds its own manifest. */
function host(args, cwd) {
  const env = { ...process.env };
  for (const key of ['CLAUDE_CODE_SESSION_ID', 'FGOS_ACTIVE_RELEASE_PATH', 'FGOS_ACTIVE_MANIFEST_PATH']) delete env[key];
  return spawnSync(path.join(release, 'bin', BINARY_NAME), args, { cwd, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024, timeout: 60000, env });
}

/** The `fgos:dev` door: stages a release from this checkout for each call. */
function devDoor(args, cwd) {
  assert.ok(HOST_BIN && fs.existsSync(HOST_BIN), `set FGOS_HOST_BIN to a host built from this checkout (npm test does): ${HOST_BIN}`);
  const env = { ...process.env };
  for (const key of ['CLAUDE_CODE_SESSION_ID', 'FGOS_ACTIVE_RELEASE_PATH', 'FGOS_ACTIVE_MANIFEST_PATH']) delete env[key];
  const checkout = devCheckout();
  // boundary: the fgos:dev door is a separate Node process that stages its own host from the checkout it lives in; no in-process call reaches that staging.
  return spawnSync(process.execPath, [path.join(checkout, 'scripts/run-rust-dev-host.mjs'), ...args], {
    cwd,
    encoding: 'utf8',
    maxBuffer: 64 * 1024 * 1024,
    timeout: 60000,
    env: {
      ...env,
      INIT_CWD: cwd,
      PATH: `${stubCargo()}${path.delimiter}${process.env.PATH}`,
      CARGO_TARGET_DIR: path.join(scratch, 'cargo-out'),
      HELP_TEST_NATIVE_ADDON: nativeAddon(),
    },
  });
}

const installedHost = () => path.join(release, 'bin', BINARY_NAME);

function emptyCwd(name) {
  const dir = path.join(scratch, name);
  fs.mkdirSync(dir);
  return dir;
}

test('fgos --help --json through the host is the whole manifest, byte-identical to the generated manifest file', () => {
  const cwd = emptyCwd('top-level');
  assert.ok(MANIFEST_BYTES.length > 64 * 1024, `manifest unexpectedly small (${MANIFEST_BYTES.length} bytes): the truncation check needs a large one`);
  for (const [door, run] of [['--help', host], ['-h', host]]) {
    const result = run([door, '--json'], cwd);
    assert.equal(result.status, 0, `${door}: ${result.stderr}`);
    assert.equal(result.stdout, MANIFEST_BYTES, `${door} --json through the host differs from the manifest file (${result.stdout.length} vs ${MANIFEST_BYTES.length} bytes)`);
    assert.ok(JSON.parse(result.stdout).commands.length > 0);
  }
  const text = host(['--help'], cwd);
  assert.equal(text.status, 0, text.stderr);
  assert.equal(text.stderr, '');
  assert.ok(text.stdout.startsWith('fgos — the fgOS work-item CLI'), text.stdout.slice(0, 80));
  for (const args of [['-h'], ['-h', '--json']]) {
    const short = host(args, cwd);
    assert.equal(short.stdout, host(args.map((a) => (a === '-h' ? '--help' : a)), cwd).stdout, `${args.join(' ')} differs from its --help form`);
  }
  assert.equal(host(['init', '-h'], cwd).stdout, host(['init', '--help'], cwd).stdout, 'a verb answers -h as --help');
  assert.deepEqual(fs.readdirSync(cwd), [], 'help wrote into the working directory');
});

test('fgos --help --json through the fgos:dev door is the whole manifest, byte-identical to the generated manifest file', { skip: windowsGap('path-shim') }, () => {
  const result = devDoor(['--help', '--json'], emptyCwd('dev-door'));
  assert.equal(result.status, 0, `--help: ${result.stderr}`);
  assert.equal(result.stdout, MANIFEST_BYTES, `--help --json through the dev door differs from the manifest file (${result.stdout.length} vs ${MANIFEST_BYTES.length} bytes)`);
});

test('an unlisted leading option still fails closed in the host (R3), and refused help exits 4 with nothing on stdout', () => {
  const cwd = emptyCwd('refusals');
  const madeUp = host(['--made-up', 'version'], cwd);
  assert.equal(madeUp.status, 4, madeUp.stdout);
  assert.match(madeUp.stderr, /unknown verb "--made-up"/);
  const unknownVerb = host(['bogus-verb-probe', '--help'], cwd);
  assert.equal(unknownVerb.status, 4);
  assert.equal(unknownVerb.stderr, `fgos: unknown verb "bogus-verb-probe". Usage: fgos <${MANIFEST.commands.map((c) => c.name).join('|')}> ...\n`);
  assert.equal(unknownVerb.stdout, '');
  for (const args of [
    ['-h', 'foo'],
    ['--help', 'foo', '--json'],
    ['--help', '--bogus'],
    ['-h', '--json', '--bogus'],
    ['--help', 'init', 'show'],
    ['--help', 'dispatch', 'bogus', '--json'],
  ]) {
    const result = host(args, cwd);
    assert.equal(result.status, 4, `${args.join(' ')}: ${result.stdout}`);
    assert.equal(result.stdout, '', args.join(' '));
    assert.match(result.stderr, /^fgos: /, args.join(' '));
  }
  const unknownSub = host(['dispatch', 'bogus', '--help', '--json'], cwd);
  assert.equal(unknownSub.status, 4, unknownSub.stdout);
  assert.equal(unknownSub.stdout, '');
  assert.match(unknownSub.stderr, /unknown dispatch sub-verb "bogus"/);
  assert.match(unknownSub.stderr, /decide/);
});

test('fgos <verb> --help --json through the host returns the manifest entry for every route selector, without running the verb', () => {
  const cwd = emptyCwd('per-verb');
  const entryOf = (name) => MANIFEST.commands.find((c) => c.name === name);
  const selectors = Object.keys(ROUTES);
  const native = Object.values(ROUTES).filter((r) => r.operation_id).map((r) => r.selector);
  assert.ok(native.length >= 5, `expected the native routes, got ${native}`);
  assert.equal(selectors.length, MANIFEST.commands.length, 'the route table and the manifest name the same verbs');
  // A domain pack's verb is answered from the pack the release ships (`domains/<pack>/pack.yaml`), not the entry.
  const packed = new Set(Object.values(ROUTES).filter((r) => r.pack).map((r) => r.selector));
  const cases = [
    ...selectors.filter((name) => !packed.has(name)).flatMap((name) => [
      { args: [name, '--help', '--json'], expected: entryOf(name) },
      { args: [name, '-h', '--json'], expected: entryOf(name) },
      { args: ['--help', name, '--json'], expected: entryOf(name) },
    ]),
    { args: ['metrics', 'runs', '--help', '--json'], expected: { ...entryOf('metrics'), subcommands: { runs: entryOf('metrics').subcommands.runs } } },
    { args: ['convention', 'name', '--kind', 'report', '--help', '--json'], expected: { ...entryOf('convention'), subcommands: { name: entryOf('convention').subcommands.name } } },
    { args: ['run', 'do it', '--writes', 'a.txt', '--help', '--json'], expected: entryOf('run') },
    { args: ['dispatch', 'decide', '--help', '--json'], expected: { ...entryOf('dispatch'), subcommands: { decide: entryOf('dispatch').subcommands.decide } } },
    { args: ['workflow', 'start', '--help', '--json'], expected: { ...entryOf('workflow'), subcommands: { start: entryOf('workflow').subcommands.start } } },
    { args: ['workflow', 'start', 'delphi', '--help', '--json'], expected: { ...entryOf('workflow'), subcommands: { start: entryOf('workflow').subcommands.start } } },
    // an exact help token is help even where it would be a flag's value
    { args: ['metrics', 'coverage', '--by', '-h', '--json'], expected: { ...entryOf('metrics'), subcommands: { coverage: entryOf('metrics').subcommands.coverage } } },
    { args: ['version', '--x', '-h', '--json'], expected: entryOf('version') },
  ];
  for (const { args, expected } of cases) {
    assert.ok(expected, `no manifest entry for ${args[0]}`);
    const result = host(args, cwd);
    assert.equal(result.status, 0, `${args.join(' ')}: ${result.stderr}`);
    assert.deepEqual(JSON.parse(result.stdout), expected, args.join(' '));
  }
  assert.deepEqual(fs.readdirSync(cwd), [], 'help wrote into the working directory');
});

test('help for a pack verb lists the pack verbs with its version and renders a verb entry from the shipped pack', () => {
  const cwd = emptyCwd('pack-help');
  const pack = parseYaml(fs.readFileSync(path.join(REPO_ROOT, 'domains/coding/pack.yaml'), 'utf8'));
  const listed = host(['coding', '--help', '--json'], cwd);
  assert.equal(listed.status, 0, listed.stderr);
  const entry = JSON.parse(listed.stdout);
  assert.deepEqual(Object.keys(entry.subcommands), pack.verbs.map((v) => v.name));
  assert.ok(entry.description.endsWith(`(pack coding ${pack.version})`), entry.description);

  const verb = host(['--help', 'coding', 'authority', '--json'], cwd);
  assert.equal(verb.status, 0, verb.stderr);
  const authority = pack.verbs.find((v) => v.name === 'authority');
  assert.deepEqual(JSON.parse(verb.stdout), { ...authority, name: 'coding authority' });

  const text = host(['coding', 'authority', 'check', '--help'], cwd);
  assert.equal(text.status, 0, text.stderr);
  assert.ok(text.stdout.includes('fgos coding authority check'), text.stdout.slice(0, 200));
  assert.deepEqual(fs.readdirSync(cwd), [], 'help wrote into the working directory');
});

test('help never runs the verb: write and spawn forms, and a help token after a value-taking flag, leave the directory untouched', () => {
  const cwd = emptyCwd('never-runs');
  for (const args of [
    ['init', '--help', '--json'],
    ['init', '-h'],
    ['worktree', 'create', '--help', '--json'],
    ['gateway', 'start', '-h'],
    ['run', 'do something', '--writes', 'x.txt', '--help', '--json'],
    ['init', '--json', '-h'],
    ['init', '--foo', '-h'],
    ['init', '--', '-h'],
    ['init', '--dir', '-h'],
    ['worktree', 'create', '--json', '-h'],
    ['dispatch', 'decide', '--help', '-h'],
  ]) {
    const result = host(args, cwd);
    assert.equal(result.status, 0, `${args.join(' ')}: ${result.stderr}`);
    assert.doesNotMatch(result.stdout, /"contract":\s*"fgos\.v1"/, `${args.join(' ')} returned an envelope`);
    assert.ok(result.stdout.includes('fgos '), args.join(' '));
  }
  assert.deepEqual(fs.readdirSync(cwd), [], 'help wrote into the working directory (init made no .fgos store)');
});

// The `fgos` shell function (scripts/fgos-shell-integration.sh) appends `--dir <root>` to every call that lacks
// one, and `fgos doctor` probes the shell setup with exactly `fgos --help` through it.
test('help accepts the --dir the shell function appends, through the real shell function', { skip: process.platform === 'win32' }, () => {
  const cwd = emptyCwd('shell-function');
  const entryOf = (name) => MANIFEST.commands.find((c) => c.name === name);
  for (const args of [['--help', '--json', '--dir', cwd], ['--help', 'init', '--json', '--dir', cwd]]) {
    const result = host(args, cwd);
    assert.equal(result.status, 0, `${args.join(' ')}: ${result.stderr}`);
    assert.deepEqual(JSON.parse(result.stdout), args.includes('init') ? entryOf('init') : MANIFEST, args.join(' '));
  }
  spawnSync('git', ['init', '-q'], { cwd });
  // The function runs the installed `fgos` it finds on PATH.
  const onPath = path.join(scratch, 'shell-function-path');
  fs.mkdirSync(onPath, { recursive: true });
  fs.symlinkSync(installedHost(), path.join(onPath, 'fgos'));
  const integration = path.join(REPO_ROOT, 'scripts/fgos-shell-integration.sh');
  const env = { ...process.env, PATH: `${onPath}${path.delimiter}${process.env.PATH}` };
  delete env.CLAUDE_CODE_SESSION_ID;
  for (const line of ['fgos --help', 'fgos --help --json', 'fgos -h dispatch --json']) {
    const result = spawnSync('bash', ['-c', `source "${integration}" && ${line}`], { cwd, encoding: 'utf8', env });
    assert.equal(result.status, 0, `${line}: ${result.stderr}`);
    assert.ok(result.stdout.length > 0, line);
  }
});

test('a native verb with sub-verbs refuses an unknown sub-verb the same way with or without --help', () => {
  const cwd = emptyCwd('native-unknown-sub');
  const plain = host(['metrics', 'bogus'], cwd);
  assert.equal(plain.status, 4, plain.stdout);
  const text = host(['metrics', '--help'], cwd);
  assert.equal(text.status, 0, text.stderr);
  assert.ok(text.stdout.includes('fgos metrics'), text.stdout.slice(0, 120));
});
