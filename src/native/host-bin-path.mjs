// host-bin-path.mjs -- the one Node rule for "which Rust host binary does an
// activated workspace run", identical to the fgctl shim
// (packages/distribution/rust/src/shim.rs) and the launcher
// (packages/distribution/rust/src/launcher.rs):
//
// Trust: everything under a project's `.fgos/installation/` can arrive with a
// `git clone` (Git keeps the exec bit), so the launcher executes nothing from
// the project. It reads only `status` and `artifactDigest` from the
// activation and runs `<stateRoot>/releases/<artifactDigest>/bin/fgos`, the
// same release directory `fgctl verify` checks: a release only `fgctl` puts
// into this machine's store, after verifying its digest. A digest that is not
// `sha256:` and 64 lowercase hex digits, a status other than `ready`, or a
// release missing from the store is refused. The state root follows the one
// formula (`fgos_holder_lock::state_root`): `FGOS_STATE_ROOT`,
// `FGOS_STATE_HOME` (a blank value counts as unset), then
// `XDG_STATE_HOME/fgos`, `HOME/.local/state/fgos`,
// `USERPROFILE/.local/state/fgos` (a blank `HOME` or `USERPROFILE` counts as
// unset, like the others), then the relative `.local/state/fgos`. A
// root that is not absolute is refused: it would resolve inside the project,
// which can ship its own `releases/`. A resolved release inside the project
// (including via symlink) is likewise refused.
//
// Leaf module: node:fs and node:path only, so the session-identity facade
// can import it without the 18 ms import graph of host-bin.mjs and without
// the import cycle through paths/worktree/store.

import fs from 'node:fs';
import path from 'node:path';

const INSTALLATION = path.join('.fgos', 'installation');
const DIGEST_RE = /^sha256:([0-9a-f]{64})$/;

/** The installation directory of the project at `root`. */
export function installationDir(root) {
  return path.join(root, INSTALLATION);
}

/** The project's installation shim, which outlives an upgrade (a release path would not). The parts stay
 * literal here rather than reusing INSTALLATION: the Git one-door scan evaluates this path to resolve the
 * binary spawned from it, and a computed part makes it report an unresolved binary. */
export function projectShimPath(root) {
  return path.join(root, '.fgos', 'installation', 'bin', 'fgos');
}

/** The activation record relative to the project root, with forward slashes: the form a containment check takes. */
export const ACTIVATION_RELATIVE = '.fgos/installation/activation.json';

/** The activation record of the project at `root`. */
export function activationFilePath(root) {
  return path.join(root, ...ACTIVATION_RELATIVE.split('/'));
}

/** The project shim relative to the project root, with forward slashes: the form shell commands, hook
 * tables and generated extension text carry. */
export const PROJECT_SHIM_RELATIVE = projectShimPath('').split(path.sep).join('/');

function isExecutableFile(file) {
  try {
    if (!fs.statSync(file).isFile()) return false;
    if (process.platform !== 'win32') fs.accessSync(file, fs.constants.X_OK);
    return true;
  } catch {
    return false;
  }
}

function insideRoot(file, root) {
  try {
    const realFile = fs.realpathSync(file);
    const realRoot = fs.realpathSync(root);
    if (realFile === realRoot) return true;
    const prefix = realRoot.endsWith(path.sep) ? realRoot : realRoot + path.sep;
    return realFile.startsWith(prefix);
  } catch {
    return false;
  }
}

// The one forced Node copy of the state-root formula (fgos_holder_lock::state_root): the Rust door is
// reached through driver.mjs, which imports this leaf, so this module cannot call it. A test in
// host-bin-path.test.mjs checks this copy against packages/holder-lock/contracts/state-root.vectors.v1.json.
export function stateRootFromEnv(env = process.env) {
  const nonBlank = (key) => {
    const value = env[key];
    return typeof value === 'string' && value.trim() !== '' ? value : null;
  };
  if (nonBlank('FGOS_STATE_ROOT')) return nonBlank('FGOS_STATE_ROOT');
  if (nonBlank('FGOS_STATE_HOME')) return nonBlank('FGOS_STATE_HOME');
  if (nonBlank('XDG_STATE_HOME')) return path.join(nonBlank('XDG_STATE_HOME'), 'fgos');
  if (nonBlank('HOME')) return path.join(nonBlank('HOME'), '.local', 'state', 'fgos');
  if (nonBlank('USERPROFILE')) return path.join(nonBlank('USERPROFILE'), '.local', 'state', 'fgos');
  return path.join('.local', 'state', 'fgos');
}

function projectRootFromInstallationDir(instDir) {
  const resolved = path.resolve(instDir);
  if (path.basename(resolved) !== 'installation') return resolved;
  const parent = path.dirname(resolved);
  return path.basename(parent) === '.fgos' ? path.dirname(parent) : parent;
}

/** The activation record in `activationPath` (`<installationDir>/activation.json`): the parsed object, or
 * null when no file is there. A file that cannot be read or parsed throws; each caller decides what that
 * means (the host lookup treats it as no activation, doctor reports it). The one reader of the record. */
export function readActivationFile(activationPath) {
  let text;
  try {
    text = fs.readFileSync(activationPath, 'utf8');
  } catch (error) {
    if (error.code === 'ENOENT') return null;
    throw error;
  }
  return JSON.parse(text);
}

/** Binary of the activated release, or null; see activationHostBin for the reason a null carries. */
export function hostBinFromActivation(installationDir) {
  return activationHostBin(installationDir).bin;
}

/** The release binary `<installationDir>/activation.json` activates, as `{ bin, reason }`: `bin` is null
 * when there is no ready activation, its digest or state root is invalid, or the resolved release lies
 * inside the project or is not a usable file inside the release; `reason` then names why and the repair
 * (`fgctl repair`), the words the shim prints. */
export function activationHostBin(installationDir) {
  const refuse = (why) => ({ bin: null, reason: `${why} -- run fgctl repair` });
  let activation;
  try {
    activation = readActivationFile(path.join(installationDir, 'activation.json'));
  } catch {
    return refuse('activation.json cannot be read');
  }
  if (activation?.status !== 'ready') return refuse(`active runtime is not ready (${activation?.status ?? 'no activation'})`);
  const digest = activation.artifactDigest;
  const match = typeof digest === 'string' && DIGEST_RE.exec(digest);
  if (!match) return refuse('activation.json artifactDigest is missing or malformed');
  const storeRoot = stateRootFromEnv();
  if (!path.isAbsolute(storeRoot)) return refuse(`the state root ${storeRoot} is not an absolute path`);
  const projectRoot = projectRootFromInstallationDir(installationDir);
  const checkInsideProject = projectRoot !== path.parse(projectRoot).root;
  const releaseNames = process.platform === 'win32'
    ? [`sha256-${match[1]}`]
    : [digest, `sha256-${match[1]}`];
  let releaseDir = null;
  for (const releaseName of releaseNames) {
    const candidateDir = path.join(storeRoot, 'releases', releaseName);
    try {
      if (fs.statSync(candidateDir).isDirectory()) {
        releaseDir = candidateDir;
        break;
      }
    } catch {
      // try next directory spelling
    }
  }
  if (!releaseDir) return refuse(`release ${digest} is not in the store ${storeRoot}`);
  if (checkInsideProject && insideRoot(releaseDir, projectRoot)) return refuse(`refusing active release inside project (${releaseDir})`);
  const candidates = [path.join(releaseDir, 'bin', 'fgos'), path.join(releaseDir, 'bin', 'fgos.exe')];
  for (const candidate of candidates) {
    if (
      isExecutableFile(candidate)
      && insideRoot(candidate, releaseDir)
      && (!checkInsideProject || !insideRoot(candidate, projectRoot))
    ) {
      return { bin: candidate, reason: null };
    }
  }
  return refuse(`active release entry not found in ${releaseDir}`);
}

/**
 * resolveActiveHostBin({ fgosDir, cwd, ignoreEnv }) -> { bin, tried }
 *
 * Order: FGOS_HOST_BIN (unless ignoreEnv; when set it is the only answer,
 * `bin` null if it is not an executable file) -> the activation next to
 * `fgosDir` (its parent's `.fgos/installation`; the store's fgosDir is
 * already the main `.fgos`, even from a /tmp `fgos pick` worktree) -> the
 * nearest activation walking up from `cwd`, as ~/.local/bin/fgos does.
 * `bin` is null when nothing resolves; `tried` names every place looked at.
 */
export function resolveActiveHostBin({ fgosDir, cwd = process.cwd(), ignoreEnv = false } = {}) {
  const tried = [];
  const fromEnv = process.env.FGOS_HOST_BIN;
  if (!ignoreEnv && fromEnv) {
    const candidate = path.resolve(fromEnv);
    tried.push(`FGOS_HOST_BIN=${candidate}`);
    // A named host that cannot be run is an error, never a reason to look elsewhere.
    return { bin: isExecutableFile(candidate) ? candidate : null, tried };
  }
  if (typeof fgosDir === 'string' && fgosDir) {
    const installationDir = path.join(path.dirname(path.resolve(fgosDir)), INSTALLATION);
    tried.push(path.join(installationDir, 'activation.json'));
    const { bin, reason } = activationHostBin(installationDir);
    if (bin) return { bin, tried };
    tried.push(reason);
  }
  for (let dir = path.resolve(cwd); ; dir = path.dirname(dir)) {
    const installationDir = path.join(dir, INSTALLATION);
    if (fs.existsSync(path.join(installationDir, 'activation.json'))) {
      tried.push(path.join(installationDir, 'activation.json'));
      const { bin, reason } = activationHostBin(installationDir);
      if (bin) return { bin, tried };
      if (!tried.includes(reason)) tried.push(reason);
      break;
    }
    if (path.dirname(dir) === dir) {
      tried.push(`no ${INSTALLATION}/activation.json above ${path.resolve(cwd)}`);
      break;
    }
  }
  return { bin: null, tried };
}

/** This process's environment for a child that is a native route of the host: the same, minus the invocation record path, so an internal route never writes a record. */
export function routeEnv(env = process.env) {
  const child = { ...env };
  delete child.FGOS_INVOCATION_RECORD_PATH;
  return child;
}
