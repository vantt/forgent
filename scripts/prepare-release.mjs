#!/usr/bin/env node

import fs from 'node:fs';
import path from 'node:path';
import { inspectRepo, statusEntries } from './lib/git-ports.mjs';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);

const VERSION_RE = /^v?(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-([0-9A-Za-z]+(?:[.-][0-9A-Za-z]+)*))?$/;

export function parseReleaseVersion(input) {
  const raw = String(input || '').trim();
  const match = VERSION_RE.exec(raw);
  if (!match) {
    throw new Error(`Release version must be semver, with optional leading "v" and prerelease: ${raw || '(empty)'}`);
  }

  const baseVersion = `${match[1]}.${match[2]}.${match[3]}`;
  const prerelease = match[4] || '';
  const tag = prerelease ? `v${baseVersion}-${prerelease}` : `v${baseVersion}`;
  return { baseVersion, prerelease, tag };
}

export function assertIsoDate(date) {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(String(date || ''))) {
    throw new Error(`Release date must use YYYY-MM-DD: ${date || '(empty)'}`);
  }
}

export function updatePackageJsonText(text, baseVersion) {
  const parsed = JSON.parse(text);
  parsed.version = baseVersion;
  return `${JSON.stringify(parsed, null, 2)}\n`;
}

export function updatePackageLockText(text, baseVersion) {
  const parsed = JSON.parse(text);
  parsed.version = baseVersion;
  if (parsed.packages && parsed.packages['']) {
    parsed.packages[''].version = baseVersion;
  }
  return `${JSON.stringify(parsed, null, 2)}\n`;
}

// Rust crates share the npm package's version. The root manifest carries it for
// every workspace member (`version.workspace = true`); the two crates outside
// the workspace carry their own literal. Lockfiles list every path crate.
export const RUST_VERSION_MANIFESTS = ['Cargo.toml', 'apps/fgos-gateway/Cargo.toml', 'herdr-dashboard/Cargo.toml'];
export const RUST_VERSION_LOCKFILES = ['Cargo.lock', 'apps/fgos-gateway/Cargo.lock', 'herdr-dashboard/Cargo.lock'];

// Sets the literal `version` of `[package]` / `[workspace.package]`; a manifest
// that inherits the workspace version has no literal and comes back unchanged.
export function updateCargoManifestText(text, baseVersion) {
  let section = '';
  return text
    .split('\n')
    .map((line) => {
      const header = /^\[([^\]]+)\]\s*$/.exec(line);
      if (header) {
        section = header[1];
        return line;
      }
      if ((section === 'package' || section === 'workspace.package') && /^version\s*=\s*"[^"]*"\s*$/.test(line)) {
        return `version = "${baseVersion}"`;
      }
      return line;
    })
    .join('\n');
}

// Sets the version of every first-party path crate (a package block with no
// `source`). A vendored third-party crate is a path crate too, but keeps its own
// version: `vendored` holds its `name@version` pairs (see `vendoredCrates`).
export function updateCargoLockText(text, baseVersion, vendored = new Set()) {
  return text
    .split('\n[[package]]\n')
    .map((block, index) => {
      if (index === 0 || /\nsource = /.test(`\n${block}`)) {
        return block;
      }
      const id = /^name = "([^"]*)"\nversion = "([^"]*)"/.exec(block);
      if (id && vendored.has(`${id[1]}@${id[2]}`)) {
        return block;
      }
      return block.replace(/^(name = "[^"]*"\nversion = )"[^"]*"/, `$1"${baseVersion}"`);
    })
    .join('\n[[package]]\n');
}

// Third-party crates vendored as source under `packages/*/third-party/<name>-<version>/`,
// as `name@version` pairs read from each copy's own manifest.
export function vendoredCrates(root) {
  const pairs = new Set();
  const packagesDir = path.join(root, 'packages');
  if (!fs.existsSync(packagesDir)) return pairs;
  for (const pkg of fs.readdirSync(packagesDir)) {
    const thirdParty = path.join(packagesDir, pkg, 'third-party');
    if (!fs.existsSync(thirdParty)) continue;
    for (const dir of fs.readdirSync(thirdParty)) {
      const manifest = path.join(thirdParty, dir, 'Cargo.toml');
      if (!fs.existsSync(manifest)) continue;
      const text = fs.readFileSync(manifest, 'utf8');
      const name = /^name\s*=\s*"([^"]+)"/m.exec(text);
      const version = /^version\s*=\s*"([^"]+)"/m.exec(text);
      if (name && version) pairs.add(`${name[1]}@${version[1]}`);
    }
  }
  return pairs;
}

// Each Rust version file that exists, with its current and release text.
function rustVersionUpdates(root, baseVersion) {
  const vendored = vendoredCrates(root);
  const updates = [];
  for (const [files, update] of [
    [RUST_VERSION_MANIFESTS, updateCargoManifestText],
    [RUST_VERSION_LOCKFILES, (text, version) => updateCargoLockText(text, version, vendored)],
  ]) {
    for (const file of files) {
      const filePath = path.join(root, file);
      if (fs.existsSync(filePath)) {
        const text = fs.readFileSync(filePath, 'utf8');
        updates.push({ file, filePath, text, next: update(text, baseVersion) });
      }
    }
  }
  return updates;
}

// Every Rust version literal in the repo that differs from `baseVersion`.
export function findRustVersionDrift(root, baseVersion) {
  return rustVersionUpdates(root, baseVersion)
    .filter(({ text, next }) => text !== next)
    .map(({ file }) => file);
}

// Every `plugins/<name>/.claude-plugin/plugin.json` carries the product's version, so a
// plugin never reads as older or newer than the release it ships in.
export function updatePluginManifestText(text, baseVersion) {
  const parsed = JSON.parse(text);
  parsed.version = baseVersion;
  return `${JSON.stringify(parsed, null, 2)}\n`;
}

function pluginManifestFiles(root) {
  const pluginsDir = path.join(root, 'plugins');
  if (!fs.existsSync(pluginsDir)) return [];
  return fs
    .readdirSync(pluginsDir, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => path.join(pluginsDir, entry.name, '.claude-plugin', 'plugin.json'))
    .filter((filePath) => fs.existsSync(filePath));
}

export const VALID_CHANGELOG_BULLET_PREFIX_RE = /^- (Added|Changed|Deprecated|Removed|Fixed|Security):(?:\s|$)/;

export function assertValidChangelogFragment(content, name = 'fragment') {
  if (!String(content || '').trim()) {
    throw new Error(`Changelog fragment is empty: ${name}`);
  }
  const firstNonBlank = String(content || '').split('\n').find((line) => line.trim().length > 0);
  if (!firstNonBlank || !VALID_CHANGELOG_BULLET_PREFIX_RE.test(firstNonBlank.trim())) {
    throw new Error(
      `Changelog fragment ${name} must start with a Keep a Changelog bullet (- Added:, - Changed:, - Deprecated:, - Removed:, - Fixed:, - Security:)`,
    );
  }
}

export function readChangelogFragments(repoRoot) {
  const dir = path.join(repoRoot, 'changelog.d');
  if (!fs.existsSync(dir)) return [];
  const entries = fs.readdirSync(dir, { withFileTypes: true });
  const files = entries
    .filter((entry) => entry.isFile() && entry.name.endsWith('.md') && entry.name.toLowerCase() !== 'readme.md')
    .map((entry) => entry.name)
    .sort();

  const fragments = [];
  for (const name of files) {
    const filePath = path.join(dir, name);
    const relPath = path.relative(repoRoot, filePath).split(path.sep).join('/');
    const content = fs.readFileSync(filePath, 'utf8');
    assertValidChangelogFragment(content, relPath);
    fragments.push({
      file: relPath,
      filePath,
      content,
    });
  }
  return fragments;
}

export function updateChangelogText(text, tag, date, fragments = []) {
  assertIsoDate(date);

  const unreleasedHeading = '## [Unreleased]';
  const start = text.indexOf(unreleasedHeading);
  if (start === -1) {
    throw new Error('CHANGELOG.md does not contain "## [Unreleased]"');
  }

  const afterHeading = start + unreleasedHeading.length;
  const nextReleaseMatch = /\n## \[[^\]]+\]/.exec(text.slice(afterHeading));
  const nextReleaseOffset = nextReleaseMatch ? afterHeading + nextReleaseMatch.index : text.length;
  const unreleasedBody = text.slice(afterHeading, nextReleaseOffset).trim();

  const fragmentBodies = [];
  for (const frag of fragments || []) {
    const isObj = frag && typeof frag === 'object';
    const content = isObj ? (frag.content ?? frag.body ?? '') : String(frag || '');
    const name = isObj && frag.file ? frag.file : 'fragment';
    assertValidChangelogFragment(content, name);
    fragmentBodies.push(content.trim());
  }

  if (!unreleasedBody && fragmentBodies.length === 0) {
    throw new Error('CHANGELOG.md has no Unreleased entries to move into the release heading');
  }

  if (text.includes(`## [${tag}]`)) {
    throw new Error(`CHANGELOG.md already contains a release heading for ${tag}`);
  }

  const before = text.slice(0, afterHeading);
  const after = text.slice(nextReleaseOffset).replace(/^\n+/, '\n');
  const releaseBody = [unreleasedBody, ...fragmentBodies].filter(Boolean).join('\n');
  return `${before}\n\n## [${tag}] - ${date}\n\n${releaseBody}\n${after}`;
}

function readText(filePath) {
  return fs.readFileSync(filePath, 'utf8');
}

function writeText(filePath, text) {
  fs.writeFileSync(filePath, text);
}

const readStatus = (repoRoot) => statusEntries(inspectRepo(repoRoot), 'normal');

function assertCleanGitStatus(repoRoot, read = readStatus) {
  let entries;
  try {
    entries = read(repoRoot);
  } catch (err) {
    throw new Error(`Unable to read git status before preparing release: ${err.message}`);
  }
  if (entries.length) {
    throw new Error('Refusing to prepare a release with a dirty working tree. Commit or stash existing changes first.');
  }
}

export function prepareRelease({
  repoRoot = process.cwd(),
  version,
  date = new Date().toISOString().slice(0, 10),
  dryRun = false,
  skipCleanCheck = false,
  readStatus: read = readStatus,
} = {}) {
  const { baseVersion, tag } = parseReleaseVersion(version);
  assertIsoDate(date);
  const root = path.resolve(repoRoot);

  if (!skipCleanCheck) {
    assertCleanGitStatus(root, read);
  }

  const fragments = readChangelogFragments(root);

  const packagePath = path.join(root, 'package.json');
  const packageLockPath = path.join(root, 'package-lock.json');
  const changelogPath = path.join(root, 'CHANGELOG.md');

  const updates = [
    [packagePath, updatePackageJsonText(readText(packagePath), baseVersion)],
    [packageLockPath, updatePackageLockText(readText(packageLockPath), baseVersion)],
    [changelogPath, updateChangelogText(readText(changelogPath), tag, date, fragments)],
  ];

  for (const { filePath, next } of rustVersionUpdates(root, baseVersion)) {
    updates.push([filePath, next]);
  }
  for (const filePath of pluginManifestFiles(root)) {
    updates.push([filePath, updatePluginManifestText(readText(filePath), baseVersion)]);
  }
  for (const frag of fragments) {
    updates.push([frag.filePath, null]);
  }

  if (!dryRun) {
    for (const [filePath, nextText] of updates) {
      if (nextText === null) {
        fs.rmSync(filePath, { force: true });
      } else {
        writeText(filePath, nextText);
      }
    }
  }

  return {
    tag,
    baseVersion,
    date,
    dryRun,
    changedFiles: updates.map(([filePath]) => path.relative(root, filePath).split(path.sep).join('/')),
    nextCommands: [
      `git add ${updates.map(([filePath]) => path.relative(root, filePath).split(path.sep).join('/')).join(' ')}`,
      `git commit -m "chore: prepare ${tag}"`,
      `git tag ${tag}`,
      `git push origin HEAD ${tag}`,
    ],
  };
}

function parseArgs(argv) {
  const opts = {
    dryRun: false,
    skipCleanCheck: false,
    date: new Date().toISOString().slice(0, 10),
    version: null,
  };

  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === '--dry-run') {
      opts.dryRun = true;
    } else if (arg === '--skip-clean-check') {
      opts.skipCleanCheck = true;
    } else if (arg === '--date') {
      opts.date = argv[++i];
    } else if (arg.startsWith('--date=')) {
      opts.date = arg.slice('--date='.length);
    } else if (arg === '--help' || arg === '-h') {
      opts.help = true;
    } else if (!opts.version) {
      opts.version = arg;
    } else {
      throw new Error(`Unexpected argument: ${arg}`);
    }
  }

  return opts;
}

function printHelp() {
  console.log(`Usage: node scripts/prepare-release.mjs <vX.Y.Z[-pre.N]> [--date YYYY-MM-DD] [--dry-run]

Updates package.json, package-lock.json, CHANGELOG.md, the Rust crate versions
(Cargo.toml, the Cargo.lock files) and every plugins/*/.claude-plugin/plugin.json for a release.
Assembles fragments from changelog.d/ into CHANGELOG.md and deletes them.
The script refuses a dirty working tree unless --skip-clean-check is passed.
It never creates or pushes the git tag; it prints the exact commands to run next.`);
}

function main() {
  const opts = parseArgs(process.argv.slice(2));
  if (opts.help) {
    printHelp();
    return;
  }
  if (!opts.version) {
    throw new Error('Missing release version. Example: npm run release:prepare -- v0.2.0');
  }

  const result = prepareRelease(opts);
  const mode = result.dryRun ? 'would update' : 'updated';
  console.log(`Release ${result.tag} (${result.date}) ${mode}:`);
  for (const file of result.changedFiles) {
    console.log(`- ${file}`);
  }
  console.log('\nNext commands:');
  for (const command of result.nextCommands) {
    console.log(command);
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === __filename) {
  try {
    main();
  } catch (err) {
    console.error(err.message);
    process.exitCode = 1;
  }
}
