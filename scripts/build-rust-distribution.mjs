#!/usr/bin/env node
/**
 * Release Tree Builder for fgOS Rust Host (Phase 09).
 *
 * Stages a self-contained release tree into a disposable directory:
 * - bin/fgos (copied from target/release/fgos)
 * - bin/fgctl (bin/fgctl.exe on Windows), copied from target/release; `fgctl upgrade` installs it
 * - bin/fgos-runner (POSIX sh shim) and, on a Windows host, bin/fgos-runner.cmd
 * - libexec/legacy-node/ (package.json files array payload)
 * - manifest.json (canonical release manifest with artifactDigest)
 */

import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { execFileSync, spawnSync } from 'node:child_process';
import { createGitInspect, gitPortOptions } from '../src/git/inspect.mjs';
import { loadNativeAddon } from '../src/git/native.mjs';
import { scan, writeMutationCensus } from './git-one-door-scan.mjs';
import { fileURLToPath } from 'node:url';
import { releaseBinaryPath } from '../src/setup/release-binary-path.mjs';
import { releaseTargetForHost, manifestTargetForHost } from '../src/setup/release-targets.mjs';
import { refuseSymlink } from '../src/util/refuse-symlink.mjs';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
export const REPO_ROOT = path.resolve(__dirname, '..');

/** C5 scan and atomic fence placement exist on Linux and Windows x64; other targets stay dormant. */
export function gitCapabilitiesForHost(platform = process.platform, arch = process.arch) {
  const target = releaseTargetForHost(platform, arch);
  return target?.manifestTarget.os === 'linux' || target?.manifestTarget.os === 'windows' ? ['git-wal-v1'] : [];
}

/**
 * Deterministic, key-sorted canonical JSON serializer (RFC 8785 / JCS compatible).
 * Formats objects with lexicographically sorted keys at all depths and no extra whitespace.
 */
// Not the door's canonicalJson: this producer digests the manifest before any addon exists to load, so it cannot reach the door without a staged addon (a packaging decision).
export function canonicalJson(value) {
  if (value === null || typeof value !== 'object') {
    return JSON.stringify(value);
  }
  if (Array.isArray(value)) {
    return '[' + value.map(canonicalJson).join(',') + ']';
  }
  const keys = Object.keys(value).sort();
  const pairs = keys.map((k) => JSON.stringify(k) + ':' + canonicalJson(value[k]));
  return '{' + pairs.join(',') + '}';
}

/**
 * Computes sha256 of file bytes formatted as "sha256:<hex>".
 */
export function hashFile(filePath) {
  const content = fs.readFileSync(filePath);
  return 'sha256:' + crypto.createHash('sha256').update(content).digest('hex');
}

/** Where `cargo build --release` leaves its artifacts for `repoRoot`: `$CARGO_TARGET_DIR/release`, else `target/release`. */
export function releaseOutputDir(repoRoot = REPO_ROOT, env = process.env) {
  return path.resolve(repoRoot, env.CARGO_TARGET_DIR || 'target', 'release');
}

/** Native library name emitted by Cargo on the selected host. */
export function nativeAddonLibraryName(platform = process.platform) {
  return platform === 'win32' ? 'fgos_node_addon.dll' : platform === 'darwin' ? 'libfgos_node_addon.dylib' : 'libfgos_node_addon.so';
}

/** ABI provenance shared by release staging and the development host. */
export function nativeAddonComponent(file, relativePath, repoRoot = REPO_ROOT) {
  const target = releaseTargetForHost();
  if (!target) throw new Error('Native addon release target unsupported');
  const lock = fs.readFileSync(path.join(repoRoot, 'Cargo.lock'), 'utf8');
  const crateChecksums = {};
  for (const block of lock.split('[[package]]')) {
    const field = (name) => block.match(new RegExp(`^${name} = "([^"\\n]+)"$`, 'm'))?.[1];
    const name = field('name');
    if (['napi', 'napi-derive', 'napi-build'].includes(name)) {
      const version = field('version');
      const checksum = field('checksum');
      if (!version || !/^[0-9a-f]{64}$/.test(checksum ?? '')) throw new Error(`Missing locked checksum: ${name}`);
      crateChecksums[`${name}@${version}`] = checksum;
    }
  }
  if (Object.keys(crateChecksums).length !== 3) throw new Error('Expected three locked napi crates');
  return { path: relativePath, digest: hashFile(file).slice(7), target: `${target.platform}-${target.arch}`, napiVersion: 8, crateChecksums, capabilities: gitCapabilitiesForHost() };
}

/**
 * Classifies an entry path according to §5 Release Tree Canonicalization.
 */
export function classifyReleasePath(relPath) {
  if (relPath.startsWith('bin/')) {
    return 'immutable-entry';
  }
  const sub = relPath.startsWith('libexec/legacy-node/')
    ? relPath.slice('libexec/legacy-node/'.length)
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

/**
 * Computes artifactDigest from manifest payload without artifactDigest.
 */
export function computeArtifactDigest(manifestWithoutDigest) {
  const serialized = canonicalJson(manifestWithoutDigest);
  return 'sha256:' + crypto.createHash('sha256').update(serialized).digest('hex');
}

/** The source payload of the checkout at `repoRoot`: the files `package.json` declares plus `package.json`,
 * inside a repository only the tracked and untracked non-ignored ones, as forward-slash paths relative to the
 * root. The one rule lives in the host (`fgos internal source-payload`, packages/distribution/rust/src/source_payload.rs);
 * this asks the host binary at `hostBin` (the one this build just compiled, or the suite's staged host). */
export function listLegacyNodeSourceFiles(repoRoot, hostBin = process.env.FGOS_HOST_BIN) {
  if (!hostBin) throw new Error('listLegacyNodeSourceFiles needs a host binary (FGOS_HOST_BIN)');
  const result = spawnSync(hostBin, ['internal', 'source-payload', path.resolve(repoRoot), '--protocol', '1'], {
    encoding: 'utf8', maxBuffer: 64 << 20, stdio: ['ignore', 'pipe', 'pipe'],
  });
  if (result.error) throw result.error;
  let answer;
  try { answer = JSON.parse(result.stdout.trim().split('\n').pop()); } catch { /* reported below */ }
  if (result.status !== 0 || answer?.result !== 'ok') {
    throw new Error(answer?.message ?? `the host could not list the source payload (exit ${result.status}): ${result.stderr.trim()}`);
  }
  return answer.files;
}

/**
 * Finds the installed directory of every production dependency (and of their own dependencies),
 * so the staged legacy-node payload can load them without a checkout around it.
 *
 * A dependency that is not installed is a build error, never a silently thinner payload: the
 * released CLI would then fail at the first verb that imports it. Two different installed copies
 * of one name are refused too, since the staged tree keeps one flat copy per name.
 *
 * @returns {Map<string, string>} package name to its real directory
 */
export function resolveProductionDependencies(repoRoot, pkg) {
  const resolvedRepo = fs.realpathSync(repoRoot);
  const found = new Map();
  const queue = Object.keys(pkg.dependencies ?? {}).map((name) => ({ name, from: resolvedRepo }));
  while (queue.length > 0) {
    const { name, from } = queue.shift();
    let dir = null;
    for (let at = from; ; at = path.dirname(at)) {
      const candidate = path.join(at, 'node_modules', name);
      if (fs.existsSync(path.join(candidate, 'package.json'))) {
        dir = fs.realpathSync(candidate);
        break;
      }
      if (at === resolvedRepo || at === path.dirname(at)) break;
    }
    if (!dir) {
      throw new Error(`Production dependency "${name}" is not installed; run "npm ci" before building the release tree`);
    }
    if (!dir.startsWith(resolvedRepo + path.sep)) {
      throw new Error(`Production dependency "${name}" resolves outside the checkout: ${dir}`);
    }
    if (found.has(name)) {
      if (found.get(name) !== dir) {
        throw new Error(`Production dependency "${name}" is installed in two places; the staged tree keeps one copy per name`);
      }
      continue;
    }
    found.set(name, dir);
    const own = JSON.parse(fs.readFileSync(path.join(dir, 'package.json'), 'utf8'));
    for (const child of Object.keys(own.dependencies ?? {})) {
      queue.push({ name: child, from: dir });
    }
  }
  return found;
}

/**
 * Copies every production dependency into <legacyNodeRoot>/node_modules/<name>/, files only,
 * refusing symlinks like the rest of the payload.
 */
function stageProductionDependencies(repoRoot, pkg, legacyNodeRoot) {
  const copyTree = (srcDir, dstDir) => {
    fs.mkdirSync(dstDir, { recursive: true });
    for (const ent of fs.readdirSync(srcDir).sort()) {
      if (ent === 'node_modules' || ent === '.bin') continue;
      const src = path.join(srcDir, ent);
      const dst = path.join(dstDir, ent);
      const stat = refuseSymlink(src, 'release payload dependency');
      if (stat.isDirectory()) {
        copyTree(src, dst);
      } else if (stat.isFile()) {
        fs.copyFileSync(src, dst);
        fs.chmodSync(dst, stat.mode & 0o111 ? 0o755 : 0o644);
      }
    }
  };
  for (const [name, dir] of resolveProductionDependencies(repoRoot, pkg)) {
    copyTree(dir, path.join(legacyNodeRoot, 'node_modules', ...name.split('/')));
  }
}

/**
 * The release tree's `bin/fgos-runner` launcher: it runs the legacy Node runner
 * entry beside it. `sh` is the POSIX form, `cmd` the batch form PowerShell and
 * cmd.exe resolve; the cmd form is CRLF like every batch file.
 */
export function runnerShimContent(form) {
  if (form === 'cmd') {
    return ['@echo off', 'node "%~dp0..\\libexec\\legacy-node\\bin\\fgos-runner.mjs" %*', ''].join('\r\n');
  }
  return ['#!/bin/sh', 'exec node "$(dirname "$0")/../libexec/legacy-node/bin/fgos-runner.mjs" "$@"', ''].join('\n');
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

/**
 * Builds the addon into the release target and refuses unless cargo succeeded and reported the library that
 * will be shipped as a compiled artifact (cargo's own record, not file times: a fresh addon may predate the binary).
 */
function buildNativeAddon(repoRoot, addonLibrary, env = process.env) {
  const result = spawnSync('cargo', ['build', '--locked', '--release', '-p', 'fgos-node-addon', '--message-format=json'], {
    cwd: repoRoot,
    env,
    stdio: ['ignore', 'pipe', 'inherit'],
    encoding: 'utf8',
    maxBuffer: 256 * 1024 * 1024,
  });
  if (result.error || result.status !== 0) {
    throw new Error(`Building the native addon at ${addonLibrary} failed (${result.error ? result.error.message : `exit ${result.status}`})`);
  }
  const want = path.resolve(addonLibrary);
  const reported = String(result.stdout).split('\n').some((line) => {
    if (!line.startsWith('{')) return false;
    try {
      const record = JSON.parse(line);
      return record.reason === 'compiler-artifact' && Array.isArray(record.filenames) && record.filenames.some((f) => path.resolve(f) === want);
    } catch {
      return false;
    }
  });
  if (!reported) {
    throw new Error(`Cargo did not report a compiled native addon at ${addonLibrary}; refusing to package a stale or misplaced one`);
  }
}

function stageReleaseTree({
  outDir,
  repoRoot = REPO_ROOT,
  releaseVersion = null,
  stateSchemas = { read: ['1'], write: ['1'], migrations: [] },
  buildAddon = buildNativeAddon,
  env = process.env,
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

  const outputDir = releaseOutputDir(resolvedRepo, env);
  const releaseBin = releaseBinaryPath(outputDir, 'fgos');
  const addonLibrary = path.join(outputDir, nativeAddonLibraryName());
  if (!fs.existsSync(releaseBin)) {
    throw new Error(`Compiled Rust binary not found at ${releaseBin}. Run "cargo build --release --workspace" first.`);
  }
  const fgctlBin = releaseBinaryPath(outputDir, 'fgctl');
  if (!fs.existsSync(fgctlBin)) {
    throw new Error(`Compiled fgctl not found at ${fgctlBin}. Run "cargo build --release --workspace" first.`);
  }
  // The addon shipped must come from the tree being built: compile it into the same target as the binaries
  // (cargo's freshness check makes this a no-op when nothing changed); the builder refuses when cargo does not report it.
  buildAddon(resolvedRepo, addonLibrary, env);
  if (!fs.existsSync(addonLibrary) || !fs.lstatSync(addonLibrary).isFile()) {
    throw new Error(`Compiled native addon not found at ${addonLibrary}`);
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

  // 2. Stage bin/fgos-runner shim (and its .cmd form for a Windows host)
  const stagedRunner = path.join(stagedBinDir, 'fgos-runner');
  fs.writeFileSync(stagedRunner, runnerShimContent('sh'), { mode: 0o755 });
  if (process.platform === 'win32') {
    fs.writeFileSync(path.join(stagedBinDir, 'fgos-runner.cmd'), runnerShimContent('cmd'));
  }

  // 3. Stage libexec/legacy-node/ from package.json files
  const pkgPath = path.join(resolvedRepo, 'package.json');
  if (!fs.existsSync(pkgPath)) {
    throw new Error(`package.json not found at ${pkgPath}`);
  }
  const pkg = JSON.parse(fs.readFileSync(pkgPath, 'utf8'));
  const legacyNodeRoot = path.join(resolvedOut, 'libexec', 'legacy-node');
  fs.mkdirSync(legacyNodeRoot, { recursive: true });

  // The release manifest owns this single physical copy, outside the Node sources. It is staged
  // first so the build loads the addon it just compiled through the same `.node` file the release
  // ships: Node loads a native module by that extension and parses any other name as JavaScript.
  const stagedAddon = path.join(resolvedOut, ADDON_RELATIVE);
  fs.mkdirSync(path.dirname(stagedAddon), { recursive: true });
  fs.copyFileSync(addonLibrary, stagedAddon);
  fs.chmodSync(stagedAddon, 0o644);
  const nativeAddon = nativeAddonComponent(stagedAddon, ADDON_RELATIVE, resolvedRepo);
  // That addon reads the checkout's file list (no `git` child of our own) and writes the census.
  const sourceFiles = readCheckoutWithAddon(resolvedRepo, resolvedOut, releaseBin);

  for (const rel of sourceFiles) {
    const srcFull = path.join(resolvedRepo, rel);
    const dstFull = path.join(legacyNodeRoot, rel);
    const stat = refuseSymlink(srcFull, 'release payload');
    fs.mkdirSync(path.dirname(dstFull), { recursive: true });
    fs.copyFileSync(srcFull, dstFull);
    // Copy executable bit if set
    if (stat.mode & 0o111) {
      fs.chmodSync(dstFull, 0o755);
    } else {
      fs.chmodSync(dstFull, 0o644);
    }
  }

  // 3b. The payload's production dependencies. The source copy above skips node_modules on
  // purpose (the checkout's tree holds dev tooling too); without this the staged CLI cannot
  // import them and every verb that does (workflow, setup registrations) fails after install.
  stageProductionDependencies(resolvedRepo, pkg, legacyNodeRoot);

  // 4. Build files[] descriptor array over the staged tree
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

  // 5. Build manifest
  const legacyNodeEntryPath = path.join(legacyNodeRoot, 'bin', 'fgos.mjs');
  if (!fs.existsSync(legacyNodeEntryPath)) {
    throw new Error(`Legacy node entry missing at ${legacyNodeEntryPath}`);
  }
  const legacyNodeDigest = hashFile(legacyNodeEntryPath);

  const manifestWithoutDigest = {
    schemaVersion: 1,
    entries: {
      fgos: 'bin/fgos',
      fgosRunner: 'bin/fgos-runner',
      fgctl: fgctlEntry,
    },
    capabilities: gitCapabilitiesForHost(),
    components: {
      nativeAddon,
      legacyNode: {
        root: 'libexec/legacy-node',
        entry: 'bin/fgos.mjs',
        digest: legacyNodeDigest,
      },
    },
    requires: {
      node: pkg.engines?.node ?? '>=18',
    },
    target: manifestTargetForHost(),
    stateSchemas,
    files: fileEntries,
  };

  if (releaseVersion) {
    manifestWithoutDigest.releaseVersion = releaseVersion;
  }

  const artifactDigest = computeArtifactDigest(manifestWithoutDigest);

  const manifest = {
    schemaVersion: manifestWithoutDigest.schemaVersion,
    artifactDigest,
    ...(manifestWithoutDigest.releaseVersion
      ? { releaseVersion: manifestWithoutDigest.releaseVersion }
      : {}),
    entries: manifestWithoutDigest.entries,
    components: manifestWithoutDigest.components,
    capabilities: manifestWithoutDigest.capabilities,
    requires: manifestWithoutDigest.requires,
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

/**
 * The payload's source files, read with the addon at `descriptor`, after writing the one-door
 * census of the product this checkout declares (Git spec §12, V-GATE; the
 * census test checks it is empty and was built from the payload it sits in). It runs in
 * a child process: a process loads one addon (Git spec §4), and the caller may already hold its own.
 */
function readCheckoutWithAddon(repoRoot, releaseRoot, hostBin) {
  const out = execFileSync(process.execPath, [__filename, READ_CHECKOUT, repoRoot, releaseRoot], {
    // The host this build just compiled is the only one a clean checkout outside an activated workspace has.
    env: { ...process.env, FGOS_HOST_BIN: hostBin },
    encoding: 'utf8', maxBuffer: 64 << 20, stdio: ['ignore', 'pipe', 'inherit'],
  });
  return JSON.parse(out);
}
const READ_CHECKOUT = '--read-checkout-with-addon';
const ADDON_RELATIVE = 'libexec/native/fgos.node';

// CLI entry point
if (process.argv[2] === READ_CHECKOUT && fileURLToPath(import.meta.url) === path.resolve(process.argv[1])) {
  const [repoRoot, releaseRoot] = process.argv.slice(3);
  const nativeAddon = nativeAddonComponent(path.join(releaseRoot, ADDON_RELATIVE), ADDON_RELATIVE, repoRoot);
  const descriptor = { manifest: { components: { nativeAddon } }, releaseRoot };
  // This child runs from a checkout, so its own release is not the one it was started from: it takes the state
  // root from the addon it was just handed (the host's own formula) and pins it for every port it opens.
  if (!process.env.FGOS_STATE_ROOT?.trim()) process.env.FGOS_STATE_ROOT = loadNativeAddon({ descriptor }).holderLock.stateRoot({ ...process.env }).stateRoot;
  const openInspect = () => createGitInspect(gitPortOptions(repoRoot), { descriptor });
  writeMutationCensus(repoRoot, scan({ root: repoRoot, openInspect }));
  process.stdout.write(JSON.stringify(listLegacyNodeSourceFiles(repoRoot)));
} else if (process.argv[1] && fileURLToPath(import.meta.url) === path.resolve(process.argv[1])) {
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
    const result = buildRustDistribution({ outDir, repoRoot });
    console.log(`Release tree staged successfully to ${result.outDir}`);
    console.log(`artifactDigest: ${result.artifactDigest}`);
    console.log(`Staged files: ${result.fileCount}`);
  } catch (err) {
    console.error(`Build failed: ${err.message}`);
    process.exit(1);
  }
}
