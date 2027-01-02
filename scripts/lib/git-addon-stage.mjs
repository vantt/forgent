// The staged Git addon and the host binary a checkout's tests run with. A leaf: the test launcher
// (run-tests.mjs) and every script that needs the addon import it, so none of them imports the launcher.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { createHash, randomBytes } from 'node:crypto';
import { execFileSync, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { nativeAddonLibraryName, hashFile, computeArtifactDigest, contentPayloadDigest } from './release-artifact.mjs';
import { DEV_ADDON_FILE, devAddonDescriptor, devHostEnv, devHostManifest, readDevAddon, withDevAddon } from './dev-host-manifest.mjs';
import { loadNativeAddon } from './native-door.mjs';
import { ensureOrtStatic } from '../ort-static.mjs';

/** The domain packs a test host stages beside itself (binary `fgos-<pack>`, `entries.packs`). */
const DOMAIN_PACKS = ['coding'];

/**
 * The toolchain and OS inputs a cargo build needs that the caller's env does not carry, from the account's own home
 * (the user database, never HOME or USERPROFILE: a test points those at a scratch folder, and a build that followed
 * them would install the toolchain and fetch every crate again). Cargo and rustup find their install through
 * CARGO_HOME and RUSTUP_HOME; ort-sys on Windows finds its download cache through the profile folders, which the
 * system resolves from USERPROFILE, APPDATA and LOCALAPPDATA. The caller's own values win: only a name the env lacks
 * is added, compared without case on Windows.
 */
export function cargoToolchainEnv(env = process.env, { platform = process.platform, home = os.userInfo().homedir } = {}) {
  const win = platform === 'win32';
  const named = new Set(Object.keys(env).map((key) => (win ? key.toUpperCase() : key)));
  const added = {};
  // Only Windows loses these: its sanitized env carries none of the profile variables a build resolves them from.
  // Elsewhere the build's own default (HOME) is the account's, and naming a home would change what a caller's build sees.
  if (!win) return added;
  const offer = (name, value) => { if (!named.has(win ? name.toUpperCase() : name) && value) added[name] = value; };
  for (const [name, dir] of [['CARGO_HOME', '.cargo'], ['RUSTUP_HOME', '.rustup']]) {
    const real = path.join(home, dir);
    if (fs.existsSync(real)) offer(name, real);
  }
  if (win) {
    const { root } = path.parse(home);
    offer('USERPROFILE', home);
    offer('HOMEDRIVE', root.replace(/[\\/]+$/, ''));
    offer('HOMEPATH', home.slice(root.length - 1));
    offer('APPDATA', path.join(home, 'AppData', 'Roaming'));
    offer('LOCALAPPDATA', path.join(home, 'AppData', 'Local'));
    offer('SystemRoot', process.env.SystemRoot || process.env.SYSTEMROOT || 'C:\\Windows');
  }
  return added;
}

export const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');

/**
 * Fingerprint every input of the staged addon and host (every Cargo workspace member) so a direct test never reuses
 * stale bytes. `lock: false` leaves out Cargo.lock, for a build that is allowed to write it.
 */
export function gitAddonSourceDigest(cwd = REPO_ROOT, { lock = true } = {}) {
  const hash = createHash('sha256');
  const files = ['Cargo.toml', ...(lock ? ['Cargo.lock'] : [])];
  const workspace = fs.readFileSync(path.join(cwd, 'Cargo.toml'), 'utf8').match(/^members\s*=\s*\[([^\]]*)\]/m)[1];
  const walk = (relative) => {
    for (const entry of fs.readdirSync(path.join(cwd, relative), { withFileTypes: true })) {
      const file = path.join(relative, entry.name);
      if (entry.isDirectory()) walk(file);
      else if (/\.(rs|toml|json)$/.test(entry.name)) files.push(file);
    }
  };
  const roots = new Set();
  for (const member of new Set([...workspace.matchAll(/"([^"]+)"/g)].map(m => m[1]))) {
    roots.add(member);
    // A crate compiles in the contracts beside it and beside the folders above it (packages/x/contracts).
    for (let dir = path.dirname(member); dir !== '.'; dir = path.dirname(dir)) {
      const contracts = path.join(dir, 'contracts');
      if (fs.existsSync(path.join(cwd, contracts))) roots.add(contracts);
    }
  }
  for (const root of roots) walk(root);
  for (const file of files.sort()) hash.update(file).update('\0').update(fs.readFileSync(path.join(cwd, file)));
  return hash.digest('hex');
}
/** Sidecar of the staged addon directory: the source digest the staged bytes were built from. */
export const GIT_ADDON_SOURCE_DIGEST_FILE = 'source-digest';
// Where fgOS's build directories lie, read from Convention's declaration. These scripts build the host, so they run
// before any host can be asked and read the contract file itself.
const CONVENTION_RULES = new URL('../../packages/convention/contracts/convention.rules.v1.json', import.meta.url);
/** The declared path of the build directory of `kind`, `/`-separated and relative to its root. */
export function buildDirectoryPath(kind) {
  const found = JSON.parse(fs.readFileSync(CONVENTION_RULES, 'utf8')).buildDirectories.find((entry) => entry.kind === kind);
  if (!found) throw new Error(`no build directory of kind ${kind} is declared in the convention rules`);
  return found.path;
}
/** The checkout's own folder of staged addons: one digest-keyed directory per build, so a rebuild never replaces bytes a running suite loaded. */
export function gitAddonRoot(cwd = REPO_ROOT) {
  // Linked checkouts can share .fgos, but their source payloads and manifests cannot.
  const checkout = createHash('sha256').update(fs.realpathSync(cwd)).digest('hex').slice(0, 16);
  return path.join(cwd, buildDirectoryPath('git-addon'), checkout);
}
/**
 * The staged directory for these sources (the current ones unless a digest is given). A tree whose sources cannot be
 * fingerprinted (no workspace, as in a launcher fixture) has the one unkeyed directory its launcher writes by hand.
 */
export function gitAddonDirectory(cwd = REPO_ROOT, digest = keyOf(cwd)) {
  return path.join(gitAddonRoot(cwd), digest.slice(0, 16));
}
const keyOf = (cwd, options) => { try { return gitAddonSourceDigest(cwd, options); } catch { return 'unkeyed'; } };
/** A superseded directory is kept this long after its last write, so a suite that started on it keeps reading it. */
export const GIT_ADDON_KEEP_MS = 6 * 60 * 60 * 1000;
function pruneUnusedAddonDirectories(cwd, keep, now = Date.now()) {
  const root = gitAddonRoot(cwd);
  for (const entry of fs.readdirSync(root, { withFileTypes: true })) {
    const dir = path.join(root, entry.name);
    if (dir === keep || !entry.isDirectory()) continue;
    try {
      if (now - fs.statSync(dir).mtimeMs > GIT_ADDON_KEEP_MS) fs.rmSync(dir, { recursive: true, force: true });
    } catch {}
  }
}

/**
 * Reuses this checkout's staged addon when it is fresh, setting the caller env through devHostEnv,
 * or returns undefined if missing, stale, or unloadable. An env that already names a staged manifest serving this
 * checkout (a test process: the runner staged it for the run) reuses that one as it is, without fingerprinting the
 * sources again, so a test process never walks the workspace and its record never lists every crate.
 */
export function reuseGitAddon(env = process.env, cwd = REPO_ROOT) {
  const inherited = inheritedGitAddon(env, cwd);
  if (inherited) return inherited;
  const digest = gitAddonSourceDigest(cwd);
  const staged = intactGitAddon(cwd, digest, true);
  if (!staged) return undefined;
  Object.assign(env, devHostEnv({}, { fgosBin: staged.hostBin, checkoutRoot: cwd, manifestPath: staged.manifest }));
  return staged;
}

/**
 * The published directory of these sources when its files agree with one another (digest, manifest, addon bytes,
 * host, legacy payload), or undefined. With `load` the addon is also loaded into this process; without it the
 * check is by hash alone, so a process that already holds another addon can still tell a good directory from a broken one.
 */
function intactGitAddon(cwd, digest, load = false) {
  const directory = gitAddonDirectory(cwd, digest);
  const manifest = path.join(directory, 'manifest.json');
  try {
    if (fs.readFileSync(path.join(directory, GIT_ADDON_SOURCE_DIGEST_FILE), 'utf8') !== digest) return undefined;
    const value = JSON.parse(fs.readFileSync(manifest, 'utf8'));
    const descriptor = readDevAddon(manifest);
    const addon = path.join(cwd, descriptor.path);
    if (load) loadNativeAddon({ descriptor: { manifest: withDevAddon(value, descriptor), releaseRoot: cwd } });
    else if (hashFile(addon).slice(7) !== descriptor.digest) return undefined;
    const hostBin = path.join(cwd, value.entries.fgos);
    if (!fs.existsSync(hostBin)) return undefined;
    return { manifest, hostBin, addon };
  } catch {
    return undefined;
  }
}

/**
 * Cargo build of the addon crate. Stdout always shows; with captureStderr the stderr is echoed
 * (after the build) and attached to the thrown error so a caller can recognise why cargo failed.
 */
function cargoBuildAddon(cargoEnv, cwd, locked, captureStderr) {
  const args = ['build', ...(locked ? ['--locked'] : []), '-p', 'fgos-node-addon'];
  if (!captureStderr) {
    execFileSync('cargo', args, { cwd, env: cargoEnv, stdio: 'inherit' });
    return;
  }
  const run = spawnSync('cargo', args, { cwd, env: cargoEnv, stdio: ['inherit', 'inherit', 'pipe'], encoding: 'utf8', maxBuffer: 256 * 1024 * 1024 });
  if (run.stderr) process.stderr.write(run.stderr);
  if (run.error) throw run.error;
  if (run.status !== 0) {
    const err = new Error(`cargo ${args.join(' ')} failed (${run.signal || `exit ${run.status}`})`);
    err.stderr = run.stderr || '';
    err.status = run.status;
    throw err;
  }
}

const ORT_STATIC_STEP = 'ort-static';
const UNWRITABLE_CODES = ['EROFS', 'EACCES'];

/** Always builds and stages the addon and host for this checkout (never reuses). */
export function ensureGitAddon(env = process.env, cwd = REPO_ROOT, locked = true, { captureStderr = false } = {}) {
  const dir = path.resolve(cwd, env.CARGO_TARGET_DIR || 'target');
  let ortEnv;
  try {
    ortEnv = ensureOrtStatic(env);
  } catch (err) {
    // The pre-cargo archive step writes the machine archive folder; its failure is named as its own step.
    err.step = ORT_STATIC_STEP;
    throw err;
  }
  const cargoEnv = { ...cargoToolchainEnv(env), ...env, CARGO_TARGET_DIR: dir, ...ortEnv };
  // Taken before cargo starts: sources that change during the build must not name the bytes built from the old ones.
  const sources = () => keyOf(cwd, { lock: locked });
  const before = sources();
  cargoBuildAddon(cargoEnv, cwd, locked, captureStderr);
  // Never an inherited FGOS_HOST_BIN: a release host predates this checkout's sources.
  const sourceHost = ensureHostBin({ ...env, FGOS_HOST_BIN: '' }, cwd);
  // The digest is read before the comparison, so an edit after it cannot reach the name these bytes go by.
  const digest = keyOf(cwd);
  if (sources() !== before) {
    const err = new Error(`git-addon-sources-changed: the sources of ${cwd} changed while they were built; nothing is published`);
    err.code = 'GIT_ADDON_SOURCES_CHANGED';
    throw err;
  }
  return { ...publishGitAddon(env, cwd, { addonFile: path.join(dir, 'debug', nativeAddonLibraryName()), hostFile: sourceHost, digest }), cargoEnv };
}

/**
 * The one door that stages built bytes for this checkout: publishes the addon at `addonFile`, the host at `hostFile`
 * and the domain packs built beside it as the digest directory of the sources `digest` names (the current ones
 * unless the caller read it around its own build), points `env` at it through
 * devHostEnv, and answers `{ addon, manifest, hostBin }`. A published digest directory is immutable: another stage of
 * the same sources (another target dir, ort env or cargo package set, which give other bytes, or a concurrent run)
 * reuses it and never writes bytes into it that a running suite has loaded or holds the manifest of.
 */
export function publishGitAddon(env, cwd, { addonFile, hostFile, digest = keyOf(cwd) }) {
  const addonDir = gitAddonDirectory(cwd, digest);
  const published = intactGitAddon(cwd, digest);
  if (published) {
    pruneUnusedAddonDirectories(cwd, addonDir);
    Object.assign(env, devHostEnv({}, { fgosBin: published.hostBin, checkoutRoot: cwd, manifestPath: published.manifest }));
    return published;
  }
  const privateDir = `${addonDir}.${process.pid}.${randomBytes(4).toString('hex')}.tmp`;
  const hostName = process.platform === 'win32' ? 'fgos.exe' : 'fgos';
  try {
    // A cage mounts the checkout's .fgos read-only: a stage that is missing there can only be made outside it.
    try {
      fs.mkdirSync(path.dirname(addonDir), { recursive: true });
      fs.mkdirSync(privateDir);
    } catch (err) {
      if (!UNWRITABLE_CODES.includes(err.code)) throw err;
      throw new Error(
        `git-addon-unavailable: the staged addon for this checkout is missing or stale: ${addonDir}, and ${path.dirname(addonDir)} is not writable here (${err.code}). Restage it from an unconfined session with node scripts/git-addon.mjs.`,
        { cause: err }
      );
    }
    fs.writeFileSync(path.join(privateDir, 'fgos.node'), fs.readFileSync(addonFile));
    fs.writeFileSync(path.join(privateDir, hostName), fs.readFileSync(hostFile), { mode: 0o755 });
    // The domain packs built beside the host: the host runs them for `fgos <pack> ...`.
    const packBins = {};
    for (const pack of DOMAIN_PACKS) {
      const name = `fgos-${pack}${process.platform === 'win32' ? '.exe' : ''}`;
      const built = path.join(path.dirname(hostFile), name);
      if (!fs.existsSync(built)) continue;
      packBins[pack] = path.join(privateDir, name);
      fs.writeFileSync(packBins[pack], fs.readFileSync(built), { mode: 0o755 });
    }
    // The complete release manifest of the staged host, the same shape `npm run fgos:dev` writes, and the addon
    // descriptor beside it; the host and the Node addon loader both read them through the one variable pair. They
    // are built over the private files, then their paths are renamed to the directory they are published as.
    const fgosBin = path.join(privateDir, hostName);
    const privateAddon = path.join(privateDir, 'fgos.node');
    const built = devHostManifest({ checkoutRoot: cwd, fgosBin, addonFile: privateAddon, packBins });
    const descriptor = devAddonDescriptor({ checkoutRoot: cwd, addonFile: privateAddon });
    const move = movedPath(cwd, privateDir, addonDir);
    fs.writeFileSync(path.join(privateDir, 'manifest.json'), `${JSON.stringify(republishedManifest(built, move), null, 2)}\n`);
    fs.writeFileSync(path.join(privateDir, DEV_ADDON_FILE), `${JSON.stringify({ ...descriptor, path: move(descriptor.path) }, null, 2)}\n`);
    fs.writeFileSync(path.join(privateDir, GIT_ADDON_SOURCE_DIGEST_FILE), digest);
    publishAddonDirectory(privateDir, addonDir, () => intactGitAddon(cwd, digest));
  } finally {
    fs.rmSync(privateDir, { recursive: true, force: true });
  }
  pruneUnusedAddonDirectories(cwd, addonDir);
  const addon = path.join(addonDir, 'fgos.node');
  const hostBin = path.join(addonDir, hostName);
  const manifest = path.join(addonDir, 'manifest.json');
  Object.assign(env, devHostEnv({}, { fgosBin: hostBin, checkoutRoot: cwd, manifestPath: manifest }));
  return { addon, manifest, hostBin };
}

/** The rename of a checkout-relative path inside `fromDir` to the same file inside `toDir`. */
function movedPath(cwd, fromDir, toDir) {
  const from = path.relative(cwd, fromDir).split(path.sep).join('/');
  const to = path.relative(cwd, toDir).split(path.sep).join('/');
  return (file) => (file.startsWith(`${from}/`) ? `${to}${file.slice(from.length)}` : file);
}

/** The manifest over staged files, rewritten by `move` to name them where they are published and re-digested. */
function republishedManifest(manifest, move) {
  const { artifactDigest, ...rest } = manifest;
  rest.entries = { ...rest.entries, fgos: move(rest.entries.fgos) };
  if (rest.entries.packs) rest.entries.packs = Object.fromEntries(Object.entries(rest.entries.packs).map(([pack, file]) => [pack, move(file)]));
  rest.files = rest.files.map(f => ({ ...f, path: move(f.path) })).sort((a, b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
  rest.components = { ...rest.components, payload: { ...rest.components.payload, digest: contentPayloadDigest(rest.files, rest.components.payload.root) } };
  return { ...rest, artifactDigest: computeArtifactDigest(rest) };
}

/**
 * Publishes `privateDir` as `target` with one rename. If another stage published first and its directory loads,
 * that one stays untouched; a published directory that no longer loads is moved aside, never written into.
 */
function publishAddonDirectory(privateDir, target, loads) {
  for (let attempt = 0; attempt < 3; attempt++) {
    try {
      fs.renameSync(privateDir, target);
      return;
    } catch (err) {
      if (!['EEXIST', 'ENOTEMPTY', 'EISDIR', 'ENOTDIR'].includes(err.code)) throw err;
    }
    if (loads()) return;
    try { fs.renameSync(target, `${privateDir}.stale`); } catch {}
    fs.rmSync(`${privateDir}.stale`, { recursive: true, force: true });
  }
  throw new Error(`git-addon-unavailable: cannot publish ${target}`);
}

/** One reuse-or-build door: reuses this checkout's staged addon if fresh, otherwise builds. */
export function ensureStagedOrBuiltGitAddon(env = process.env, cwd = REPO_ROOT, locked = true, options = {}) {
  const reused = reuseGitAddon(env, cwd);
  if (reused) return reused;
  return ensureGitAddon(env, cwd, locked, options);
}

const UNWRITABLE_TEXT = /os error (?:30|13)\b|\bEROFS\b|\bEACCES\b/;

/**
 * True only when the failure names a read-only or permission-denied cause (cargo's os error 30/13 or
 * EROFS/EACCES, or a failed ort-static step) and a write to the target directory confirms it. Anything unrecognised is not "unwritable".
 */
function isTargetUnwritable(env, cwd, err) {
  const text = `${err?.message || ''}\n${err?.stderr || ''}`;
  if (err?.step !== ORT_STATIC_STEP && !UNWRITABLE_CODES.includes(err?.code) && !UNWRITABLE_TEXT.test(text)) return false;
  let probeDir = path.resolve(cwd, env.CARGO_TARGET_DIR || 'target');
  while (!fs.existsSync(probeDir) && path.dirname(probeDir) !== probeDir) probeDir = path.dirname(probeDir);
  const probe = path.join(probeDir, `.probe-writable.${process.pid}.tmp`);
  try {
    fs.writeFileSync(probe, '');
    fs.rmSync(probe, { force: true });
    return false;
  } catch (probeErr) {
    return UNWRITABLE_CODES.includes(probeErr.code);
  }
}

/**
 * The staged files the inherited manifest names when it serves this checkout and its host exists, or undefined.
 */
function inheritedGitAddon(env, cwd) {
  if (!inheritedManifestServes(env, cwd)) return undefined;
  try {
    const manifest = env.FGOS_ACTIVE_MANIFEST_PATH;
    const value = JSON.parse(fs.readFileSync(manifest, 'utf8'));
    const releaseRoot = env.FGOS_ACTIVE_RELEASE_PATH || path.dirname(manifest);
    const hostBin = path.resolve(releaseRoot, value.entries.fgos);
    const addon = readDevAddon(manifest)?.path;
    if (!addon || !fs.existsSync(hostBin)) return undefined;
    return { manifest, hostBin, addon: path.resolve(releaseRoot, addon) };
  } catch {
    return undefined;
  }
}

/**
 * Whether the inherited FGOS_ACTIVE_MANIFEST_PATH names a release whose payload is this checkout. The
 * release root is FGOS_ACTIVE_RELEASE_PATH (the manifest's directory when unset); an activated release
 * elsewhere cannot serve this checkout, and an unreadable or malformed manifest serves nothing.
 */
function inheritedManifestServes(env, cwd) {
  const manifestPath = env.FGOS_ACTIVE_MANIFEST_PATH;
  if (!manifestPath) return false;
  try {
    const root = JSON.parse(fs.readFileSync(manifestPath, 'utf8')).components.payload.root;
    if (typeof root !== 'string') return false;
    const releaseRoot = env.FGOS_ACTIVE_RELEASE_PATH || path.dirname(manifestPath);
    return fs.realpathSync(path.resolve(releaseRoot, root)) === fs.realpathSync(cwd);
  } catch {
    return false;
  }
}

/**
 * Makes the addon loadable for a script that reads YAML from a checkout: every YAML parse goes through the
 * native door, which loads only through a staged manifest. Tries reuse first; builds if missing or stale.
 * If building fails because target is unwritable, throws a named cause.
 */
export function ensureAddonForScript(env = process.env, cwd = REPO_ROOT) {
  if (inheritedManifestServes(env, cwd)) return;
  try {
    // One line before a build, none on reuse: a build is minutes of silence otherwise.
    if (reuseGitAddon(env, cwd)) return;
    process.stderr.write(`git-addon: building the addon and host for ${cwd}\n`);
    ensureGitAddon(env, cwd, true, { captureStderr: true });
  } catch (err) {
    if (isTargetUnwritable(env, cwd, err)) {
      throw new Error(
        `The staged addon for this checkout is missing or stale: ${gitAddonDirectory(cwd)}. Restage it from an unconfined session with node scripts/git-addon.mjs.`,
        { cause: err }
      );
    }
    throw err;
  }
}

// Answers this process already proved, so a caller that prepares two runs (the canary, the suite)
// starts one check, not two. A named host is keyed by its file identity, so a rebuilt binary is
// checked again; a build by checkout and target directory.
const provenHosts = new Map();
const fileIdentity = (file) => { const st = fs.statSync(file); return `${file}:${st.size}:${st.mtimeMs}`; };

/**
 * Ensures FGOS_HOST_BIN is available and points to a runnable host binary.
 * If FGOS_HOST_BIN is already set and runnable, returns it without building.
 * Otherwise, builds fgos with cargo (debug incremental) using checkout's CARGO_TARGET_DIR.
 * Each answer is proved once per process.
 */
export function ensureHostBin(env = process.env, cwd = REPO_ROOT) {
  if (env.FGOS_HOST_BIN) {
    try {
      if (fs.existsSync(env.FGOS_HOST_BIN)) {
        const key = `named:${fileIdentity(env.FGOS_HOST_BIN)}`;
        if (!provenHosts.has(key)) {
          execFileSync(env.FGOS_HOST_BIN, ['version'], { stdio: 'ignore' });
          provenHosts.set(key, env.FGOS_HOST_BIN);
        }
        return env.FGOS_HOST_BIN;
      }
    } catch {}
  }

  const targetDir = env.CARGO_TARGET_DIR || path.join(cwd, 'target');
  const binName = process.platform === 'win32' ? 'fgos.exe' : 'fgos';
  const binPath = path.join(targetDir, 'debug', binName);
  const key = `built:${cwd}:${targetDir}`;
  if (provenHosts.has(key)) return provenHosts.get(key);

  try {
    execFileSync('cargo', ['--version'], { stdio: 'ignore' });
  } catch {
    throw new Error('cargo is required to build fgos host binary for testing, but was not found on PATH');
  }

  // stderr is captured, echoed after the build, and carried on the error like cargoBuildAddon does.
  // The domain packs build with the host: a test of `fgos <pack> ...` runs the pack the host stages beside it.
  const run = spawnSync('cargo', ['build', '-p', 'fgos', ...DOMAIN_PACKS.flatMap((pack) => ['-p', `fgos-${pack}`])], {
    cwd,
    env: { ...cargoToolchainEnv(env), ...env, CARGO_TARGET_DIR: targetDir, ...ensureOrtStatic(env) },
    stdio: ['inherit', 'inherit', 'pipe'],
    encoding: 'utf8',
    maxBuffer: 256 * 1024 * 1024,
  });
  if (run.stderr) process.stderr.write(run.stderr);
  if (run.error) throw run.error;
  if (run.status !== 0) {
    const err = new Error(`cargo build -p fgos failed (${run.signal || `exit ${run.status}`})`);
    err.stderr = run.stderr || '';
    err.status = run.status;
    throw err;
  }

  provenHosts.set(key, binPath);
  return binPath;
}
