import fs from 'node:fs';
import path from 'node:path';
import { execFileSync, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { ensureGitAddon as buildGitAddon, gitAddonDirectory, gitAddonSourceDigest, reuseGitAddon, REPO_ROOT } from './lib/git-addon-stage.mjs';
export { ensureStagedOrBuiltGitAddon as ensureGitAddon, REPO_ROOT as root } from './lib/git-addon-stage.mjs';

// fgos:git-addon-flags -- the keeper runs this script with a flag only when it finds this line.
// `--check` builds nothing: it prints the source digest and the stage directory, and exits 0 when the stage is fresh,
// 3 when it is missing or stale. `--if-stale` builds only then, and its last line says how it ended:
// `git-addon: if-stale ended fresh|built|failed|sources-changed <digest>`. Both ignore an inherited manifest, which
// would answer for a stale stage. With no flag it always builds.
const CHECK_STALE_EXIT = 3;

function dropInheritedRelease() {
  delete process.env.FGOS_ACTIVE_MANIFEST_PATH;
  delete process.env.FGOS_ACTIVE_RELEASE_PATH;
}

function check() {
  dropInheritedRelease();
  const digest = gitAddonSourceDigest(REPO_ROOT);
  // A copy: a fresh stage points the env it is given at itself.
  const fresh = reuseGitAddon({ ...process.env }, REPO_ROOT);
  console.log(`digest: ${digest}\nstage: ${gitAddonDirectory(REPO_ROOT, digest)}`);
  process.exitCode = fresh ? 0 : CHECK_STALE_EXIT;
}

function buildIfStale() {
  dropInheritedRelease();
  let digest = 'unknown';
  let outcome = 'failed';
  let why = '';
  try {
    digest = gitAddonSourceDigest(REPO_ROOT);
    if (reuseGitAddon({ ...process.env }, REPO_ROOT)) outcome = 'fresh';
    else {
      buildGitAddon({ ...process.env }, REPO_ROOT, true);
      // A new process: this one may already hold the addon of the stage it found broken.
      const after = spawnSync(process.execPath, [fileURLToPath(import.meta.url), '--check'], { encoding: 'utf8' });
      if (after.status === 0) outcome = 'built';
      else if (after.status === CHECK_STALE_EXIT && !after.stdout.includes(`digest: ${digest}\n`)) outcome = 'sources-changed';
      else why = `the built stage does not check fresh ${after.stderr || ''}`;
    }
  } catch (err) {
    if (err.code === 'GIT_ADDON_SOURCES_CHANGED') outcome = 'sources-changed';
    why = err.message;
  }
  console.log(`git-addon: if-stale ended ${outcome} ${digest}${why ? `: ${why.replace(/\s+/g, ' ').trim()}` : ''}`);
  process.exitCode = outcome === 'fresh' || outcome === 'built' ? 0 : 1;
}

const isMain = process.argv[1] === fileURLToPath(import.meta.url);
if (isMain && process.argv.includes('--check')) check();
else if (isMain && process.argv.includes('--if-stale')) buildIfStale();
else if (isMain) {
  const built = buildGitAddon(process.env, REPO_ROOT, !process.argv.includes('--update-lock'));
  if (process.argv.includes('--verify')) {
    for (const [name, args] of [
      ['rust-tests', ['test', '--locked', '-p', 'fgos-node-addon', '-p', 'fgos-git', '-p', 'fgos-event-store']],
      ['clippy', ['clippy', '--locked', '-p', 'fgos-node-addon', '-p', 'fgos-git', '-p', 'fgos-event-store', '--all-targets', '--', '-D', 'warnings']],
    ]) {
      const log = fs.openSync(path.join(built.cargoEnv.CARGO_TARGET_DIR, `addon-${name}.log`), 'w');
      try { execFileSync('cargo', args, { cwd: REPO_ROOT, env: built.cargoEnv, stdio: ['ignore', log, log] }); console.log(`${name}: green`); }
      finally { fs.closeSync(log); }
    }
    const nodeLog = fs.openSync(path.join(built.cargoEnv.CARGO_TARGET_DIR, 'addon-node.log'), 'w');
    const files = fs.readdirSync(path.join(REPO_ROOT, 'test/git')).filter(f => f.endsWith('.test.mjs')).map(f => `test/git/${f}`);
    try { execFileSync(process.execPath, ['--test', ...files, 'test/architecture.test.mjs'], { cwd: REPO_ROOT, env: process.env, stdio: ['ignore', nodeLog, nodeLog] }); console.log('node: green'); }
    finally { fs.closeSync(nodeLog); }
  }
}
