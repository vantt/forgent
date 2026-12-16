// release-artifact.mjs -- the digest and naming rules a release manifest and the development host share: file and
// manifest digests, the native addon's library name, its ABI provenance and the Git capabilities of a host.
// A leaf: the release builder (scripts/build-rust-distribution.mjs), the dev-host manifest and the addon stager all
// import it, so loading the addon for a test never loads the builder and everything the builder imports.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { releaseTargetForHost } from '../../src/setup/release-targets.mjs';

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');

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

/** Native library name emitted by Cargo on the selected host. */
export function nativeAddonLibraryName(platform = process.platform) {
  return platform === 'win32' ? 'fgos_node_addon.dll' : platform === 'darwin' ? 'libfgos_node_addon.dylib' : 'libfgos_node_addon.so';
}

/**
 * Removes the build-host provenance a linked ELF library carries, so two machines that build the same commit with
 * the same pinned compiler produce the same bytes. The `.comment` section lists, one string each, every compiler
 * and linker that touched an input: the system gcc's crt objects add `GCC: (Ubuntu 11.4.0-1ubuntu1~22.04.N)`, and N
 * moves with every runner image update, so an unchanged source tree digested differently across runner images.
 * The section is not loaded at run time. Other platforms carry no such section; a Linux build without `objcopy`
 * (binutils, which linking with gcc already needs) fails here rather than ship bytes that differ by machine.
 */
export function normalizeNativeAddon(file, platform = process.platform) {
  if (platform !== 'linux') return;
  execFileSync('objcopy', ['--remove-section=.comment', file], { stdio: ['ignore', 'inherit', 'inherit'] });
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
 * Computes artifactDigest from manifest payload without artifactDigest.
 */
export function computeArtifactDigest(manifestWithoutDigest) {
  const serialized = canonicalJson(manifestWithoutDigest);
  return 'sha256:' + crypto.createHash('sha256').update(serialized).digest('hex');
}
