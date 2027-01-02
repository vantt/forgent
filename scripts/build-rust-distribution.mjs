#!/usr/bin/env node
/**
 * Release Tree Builder for fgOS Rust Host (Phase 09).
 *
 * Stages a self-contained release tree into a disposable directory. The release ships no Node: two native binaries
 * and one content payload, described by a release manifest of schema version 2
 * (docs/platform/packaging-distribution/contracts/release-manifest.md section 10):
 * - bin/fgos (copied from the release build output)
 * - bin/fgctl (bin/fgctl.exe on Windows), copied from the same place; `fgctl upgrade` installs it
 * - bin/fgosd (bin/fgosd.exe on Windows), the machine daemon (entries.fgosd)
 * - bin/fgos-message-bus (.exe on Windows), the part fgosd keeps (entries.messageBus)
 * - bin/fgos-<pack> for each domain pack (entries.packs), copied from the same place
 * - share/fgos/ (the content payload: the files package.json declares)
 * - manifest.json (canonical release manifest with artifactDigest)
 */

import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { releaseBinaryPath } from './lib/release-binary-path.mjs';
import { manifestTargetForHost } from './lib/release-targets.mjs';
import { refuseSymlink } from './lib/fs-safe.mjs';
import { computeArtifactDigest, contentPayloadDigest, gitCapabilitiesForHost, hashFile } from './lib/release-artifact.mjs';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
export const REPO_ROOT = path.resolve(__dirname, '..');

/** The domain packs a release ships (`domains/<pack>/pack.yaml`, binary `fgos-<pack>`, `entries.packs`). */
export const DOMAIN_PACKS = ['coding'];

/** Where the content payload sits in the release tree (`components.payload.root`). */
export const PAYLOAD_ROOT = 'share/fgos';

/** The lstat of `file`, refusing a symbolic link: a release ships files only, never a link that could point out. */
/** Where `cargo build --release` leaves its artifacts for `repoRoot`: `$CARGO_TARGET_DIR/release`, else `target/release`. */
export function releaseOutputDir(repoRoot = REPO_ROOT, env = process.env) {
  return path.resolve(repoRoot, env.CARGO_TARGET_DIR || 'target', 'release');
}

/**
 * Brings the release binaries up to the checkout before they are packaged. Cargo does nothing when they are current;
 * without this a shared or older target directory would be packaged as it stands.
 */
function compileRelease(repoRoot, env) {
  const built = spawnSync('cargo', ['build', '--release', '--locked', '--workspace'], { cwd: repoRoot, env, stdio: 'inherit' });
  if (built.error || built.status !== 0) {
    throw new Error(`cargo build --release failed${built.error ? `: ${built.error.message}` : ''}; nothing was staged`);
  }
}

/**
 * Classifies an entry path according to §5 Release Tree Canonicalization.
 */
export function classifyReleasePath(relPath) {
  if (relPath.startsWith('bin/')) {
    return 'immutable-entry';
  }
  const sub = relPath.startsWith(`${PAYLOAD_ROOT}/`)
    ? relPath.slice(PAYLOAD_ROOT.length + 1)
    : relPath;

  if (sub.startsWith('.agents/') || sub.startsWith('core/') || sub.startsWith('domains/')) {
    return 'immutable-workshop-source';
  }
  if (sub.startsWith('docs/') || sub === 'README.md' || sub === 'LICENSE') {
    if (sub.endsWith('.json')) return 'metadata';
    return 'immutable-doc';
  }
  if (sub === 'package.json') {
    return 'metadata';
  }
  return 'immutable-runtime';
}

/** The source payload of the checkout at `repoRoot`: the files `package.json` declares plus `package.json`,
 * inside a repository only the tracked and untracked non-ignored ones, as forward-slash paths relative to the
 * root. The one rule lives in the host (`fgos internal source-payload`, packages/distribution/rust/src/source_payload.rs);
 * this asks the host binary at `hostBin` (the one this build just compiled, or the suite's staged host). The same
 * answer names the HEAD commit of a checkout (null outside one), which `onHead` receives. */
export function listPayloadSourceFiles(repoRoot, hostBin = process.env.FGOS_HOST_BIN, onHead = () => {}) {
  if (!hostBin) throw new Error('listPayloadSourceFiles needs a host binary (FGOS_HOST_BIN)');
  const result = spawnSync(hostBin, ['internal', 'source-payload', path.resolve(repoRoot), '--protocol', '1'], {
    encoding: 'utf8', maxBuffer: 64 << 20, stdio: ['ignore', 'pipe', 'pipe'],
  });
  if (result.error) throw result.error;
  let answer;
  try { answer = JSON.parse(result.stdout.trim().split('\n').pop()); } catch { /* reported below */ }
  if (result.status !== 0 || answer?.result !== 'ok') {
    throw new Error(answer?.message ?? `the host could not list the source payload (exit ${result.status}): ${result.stderr.trim()}`);
  }
  onHead(answer.head);
  return answer.files;
}

/**
 * Stages the release tree into outDir. A failed run removes what it staged: outDir was absent or empty when
 * the call began (a non-empty one is refused untouched), so everything in it at failure is this call's, and
 * the next attempt starts from the same virgin directory the first one did.
 */
export function buildRustDistribution(options = {}) {
  const { outDir } = options;
  if (!outDir) {
    return stageReleaseTree(options);
  }
  const resolvedOut = path.resolve(outDir);
  const virgin = !fs.existsSync(resolvedOut) || fs.readdirSync(resolvedOut).length === 0;
  const existed = fs.existsSync(resolvedOut);
  try {
    return stageReleaseTree(options);
  } catch (err) {
    if (virgin && fs.existsSync(resolvedOut)) {
      if (existed) {
        for (const entry of fs.readdirSync(resolvedOut)) {
          fs.rmSync(path.join(resolvedOut, entry), { recursive: true, force: true });
        }
      } else {
        fs.rmSync(resolvedOut, { recursive: true, force: true });
      }
    }
    throw err;
  }
}

function stageReleaseTree({
  outDir,
  repoRoot = REPO_ROOT,
  releaseVersion = null,
  stateSchemas = { read: ['1'], write: ['1'], migrations: [] },
  env = process.env,
  compile = false,
} = {}) {
  if (!outDir) {
    throw new Error('outDir is required (--out)');
  }

  const resolvedOut = path.resolve(outDir);
  const resolvedRepo = path.resolve(repoRoot);

  // Refuse if outDir is inside checkout (unless it is under dist/ disposable build output)
  const isDist =
    resolvedOut === path.join(resolvedRepo, 'dist') ||
    resolvedOut.startsWith(path.join(resolvedRepo, 'dist') + path.sep);
  if (!isDist && (resolvedOut === resolvedRepo || resolvedOut.startsWith(resolvedRepo + path.sep))) {
    throw new Error(`Refusing to stage release tree inside checkout directory: ${resolvedOut}`);
  }

  if (compile) compileRelease(resolvedRepo, env);

  const outputDir = releaseOutputDir(resolvedRepo, env);
  const releaseBin = releaseBinaryPath(outputDir, 'fgos');
  if (!fs.existsSync(releaseBin)) {
    throw new Error(`Compiled Rust binary not found at ${releaseBin}. Run "cargo build --release --workspace" first.`);
  }
  const fgctlBin = releaseBinaryPath(outputDir, 'fgctl');
  if (!fs.existsSync(fgctlBin)) {
    throw new Error(`Compiled fgctl not found at ${fgctlBin}. Run "cargo build --release --workspace" first.`);
  }
  const fgosdBin = releaseBinaryPath(outputDir, 'fgosd');
  if (!fs.existsSync(fgosdBin)) {
    throw new Error(`Compiled fgosd not found at ${fgosdBin}. Run "cargo build --release --workspace" first.`);
  }
  const busBin = releaseBinaryPath(outputDir, 'fgos-message-bus');
  if (!fs.existsSync(busBin)) {
    throw new Error(`Compiled fgos-message-bus not found at ${busBin}. Run "cargo build --release --workspace" first.`);
  }
  // The domain packs this release ships: each binary the host runs for `fgos <pack> ...` (domains/<pack>/pack.yaml).
  const packBins = Object.fromEntries(DOMAIN_PACKS.map((pack) => [pack, releaseBinaryPath(outputDir, `fgos-${pack}`)]));
  for (const [pack, bin] of Object.entries(packBins)) {
    if (!fs.existsSync(bin)) {
      throw new Error(`Compiled domain pack ${pack} not found at ${bin}. Run "cargo build --release --workspace" first.`);
    }
  }
  // Refuse a non-empty pre-existing --out: silently absorbing stale or
  // planted content into the staged tree (and its artifactDigest) breaks
  // the "reproducible from a virgin directory" property P11/P12 stage and
  // verify against. An empty pre-existing directory (e.g. from
  // fs.mkdtempSync) is still fine.
  if (fs.existsSync(resolvedOut) && fs.readdirSync(resolvedOut).length > 0) {
    throw new Error(`Refusing to stage release tree into non-empty directory: ${resolvedOut}`);
  }

  fs.mkdirSync(resolvedOut, { recursive: true });

  // 1. Stage bin/fgos
  const stagedBinDir = path.join(resolvedOut, 'bin');
  fs.mkdirSync(stagedBinDir, { recursive: true });

  const stagedFgos = path.join(stagedBinDir, 'fgos');
  fs.copyFileSync(releaseBin, stagedFgos);
  fs.chmodSync(stagedFgos, 0o755);
  if (process.platform === 'win32') {
    fs.copyFileSync(releaseBin, path.join(stagedBinDir, 'fgos.exe'));
  }

  // 1b. Stage the fgctl this release ships, so an upgrade can bring the machine's fgctl along.
  const fgctlEntry = `bin/${path.basename(fgctlBin)}`;
  const stagedFgctl = path.join(resolvedOut, fgctlEntry);
  fs.copyFileSync(fgctlBin, stagedFgctl);
  fs.chmodSync(stagedFgctl, 0o755);

  // 1c. Stage the machine daemon.
  const fgosdEntry = `bin/${path.basename(fgosdBin)}`;
  const stagedFgosd = path.join(resolvedOut, fgosdEntry);
  fs.copyFileSync(fgosdBin, stagedFgosd);
  fs.chmodSync(stagedFgosd, 0o755);

  const busEntry = `bin/${path.basename(busBin)}`;
  const stagedBus = path.join(resolvedOut, busEntry);
  fs.copyFileSync(busBin, stagedBus);
  fs.chmodSync(stagedBus, 0o755);

  // 1d. Stage each domain pack binary beside fgos, under its real basename (`fgos-coding.exe` on Windows).
  const packEntries = {};
  for (const [pack, bin] of Object.entries(packBins)) {
    packEntries[pack] = `bin/${path.basename(bin)}`;
    const staged = path.join(resolvedOut, packEntries[pack]);
    fs.copyFileSync(bin, staged);
    fs.chmodSync(staged, 0o755);
  }

  // 2. Stage the content payload: the checkout's files package.json declares, listed by the host just built.
  const payloadRoot = path.join(resolvedOut, ...PAYLOAD_ROOT.split('/'));
  fs.mkdirSync(payloadRoot, { recursive: true });
  let head = null;
  for (const rel of listPayloadSourceFiles(resolvedRepo, releaseBin, (commit) => { head = commit; })) {
    const srcFull = path.join(resolvedRepo, rel);
    const dstFull = path.join(payloadRoot, rel);
    const stat = refuseSymlink(srcFull, 'release payload');
    fs.mkdirSync(path.dirname(dstFull), { recursive: true });
    fs.copyFileSync(srcFull, dstFull);
    fs.chmodSync(dstFull, stat.mode & 0o111 ? 0o755 : 0o644);
  }

  // 3. Build files[] descriptor array over the staged tree
  const stagedFiles = [];
  function collectStagedFiles(dir, prefix) {
    const entries = fs.readdirSync(dir).sort();
    for (const ent of entries) {
      const full = path.join(dir, ent);
      const rel = prefix ? prefix + '/' + ent : ent;
      const lstat = refuseSymlink(full, 'staged tree');
      if (lstat.isDirectory()) {
        collectStagedFiles(full, rel);
      } else if (lstat.isFile()) {
        if (path.isAbsolute(rel)) {
          throw new Error(`Absolute path refused in manifest files: ${rel}`);
        }
        if (rel === 'manifest.json') {
          // Ratified (round-1 review MEDIUM-3): manifest.json cannot list
          // its own digest in files[], since files[] is itself part of
          // the payload artifactDigest hashes -- including manifest.json
          // with a digest of its own not-yet-final content is circular.
          // manifest.json's identity IS artifactDigest; that is its
          // digest, expressed at the top level instead of a self-entry.
          continue;
        }
        stagedFiles.push(rel);
      }
    }
  }
  collectStagedFiles(resolvedOut, '');

  // Check case collision
  const seenLower = new Set();
  for (const p of stagedFiles) {
    const lower = p.toLowerCase();
    if (seenLower.has(lower)) {
      throw new Error(`Case-insensitive path collision detected: ${p}`);
    }
    seenLower.add(lower);
  }

  // Normalize and sort
  const normalizedFiles = stagedFiles
    .map((p) => p.replaceAll('\\', '/').normalize('NFC'))
    .sort();

  const fileEntries = normalizedFiles.map((relPath) => {
    const full = path.join(resolvedOut, relPath);
    const stat = fs.statSync(full);
    const isExec = Boolean(stat.mode & 0o111) || relPath.startsWith('bin/');
    return {
      path: relPath,
      kind: 'file',
      digest: hashFile(full),
      mode: isExec ? '755' : '644',
      class: classifyReleasePath(relPath),
    };
  });

  // 4. Build manifest (schema version 2): the one payload entry, whose digest binds the files[] rows under its root.
  const manifestWithoutDigest = {
    schemaVersion: 2,
    entries: {
      fgos: 'bin/fgos',
      fgctl: fgctlEntry,
      fgosd: fgosdEntry,
      messageBus: busEntry,
      packs: packEntries,
    },
    // `store-database`: every store door of this release reads the database, so activating it converts the clone's
    // store, and a release without it is refused over a converted clone.
    capabilities: [...gitCapabilitiesForHost(), 'store-database'],
    components: {
      payload: {
        root: PAYLOAD_ROOT,
        digest: contentPayloadDigest(fileEntries, PAYLOAD_ROOT),
      },
    },
    target: manifestTargetForHost(),
    stateSchemas,
    files: fileEntries,
  };

  if (releaseVersion) {
    manifestWithoutDigest.releaseVersion = releaseVersion;
  }
  // The commit packaged, at the commit's own time, so one commit always gives the same manifest.
  const source = head ? { sourceRevision: head.revision, createdAt: new Date(head.committedAt * 1000).toISOString() } : {};
  Object.assign(manifestWithoutDigest, source);

  const artifactDigest = computeArtifactDigest(manifestWithoutDigest);

  const manifest = {
    schemaVersion: manifestWithoutDigest.schemaVersion,
    artifactDigest,
    ...(manifestWithoutDigest.releaseVersion
      ? { releaseVersion: manifestWithoutDigest.releaseVersion }
      : {}),
    ...source,
    entries: manifestWithoutDigest.entries,
    components: manifestWithoutDigest.components,
    capabilities: manifestWithoutDigest.capabilities,
    target: manifestWithoutDigest.target,
    ...(manifestWithoutDigest.stateSchemas
      ? { stateSchemas: manifestWithoutDigest.stateSchemas }
      : {}),
    files: manifestWithoutDigest.files,
  };

  const manifestPath = path.join(resolvedOut, 'manifest.json');
  fs.writeFileSync(manifestPath, JSON.stringify(manifest, null, 2) + '\n');

  return {
    outDir: resolvedOut,
    artifactDigest,
    fileCount: fileEntries.length,
    manifestPath,
  };
}

// CLI entry point
if (process.argv[1] && fileURLToPath(import.meta.url) === path.resolve(process.argv[1])) {
  const args = process.argv.slice(2);
  let outDir = null;
  let repoRoot = REPO_ROOT;

  for (let i = 0; i < args.length; i++) {
    if (args[i] === '--out' && args[i + 1]) {
      outDir = args[i + 1];
      i++;
    } else if (args[i] === '--repo-root' && args[i + 1]) {
      repoRoot = path.resolve(args[i + 1]);
      i++;
    }
  }

  // A release run's stage command names the directory its apply takes the tree from.
  if (!outDir && process.env.FGOS_RELEASE_STAGE_DIR) outDir = process.env.FGOS_RELEASE_STAGE_DIR;

  if (!outDir) {
    console.error('Usage: node scripts/build-rust-distribution.mjs --out <output-directory> (or set FGOS_RELEASE_STAGE_DIR)');
    process.exit(1);
  }

  try {
    const result = buildRustDistribution({ outDir, repoRoot, compile: true });
    console.log(`Release tree staged successfully to ${result.outDir}`);
    console.log(`artifactDigest: ${result.artifactDigest}`);
    console.log(`Staged files: ${result.fileCount}`);
  } catch (err) {
    console.error(`Build failed: ${err.message}`);
    process.exit(1);
  }
}
