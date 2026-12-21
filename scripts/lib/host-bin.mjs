// host-bin.mjs -- how repository tooling (the scripts, the git hook, the test runner) finds and calls the
// Rust host. The rule for "which Rust host binary does an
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
// A leaf: node built-ins only, so the git hook and the scripts load it before any addon.

import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';

const INSTALLATION = path.join('.fgos', 'installation');
const DIGEST_RE = /^sha256:([0-9a-f]{64})$/;

/** The installation directory of the project at `root`: where its activation record and shim live. */
export function installationDir(root) {
  return path.join(root, INSTALLATION);
}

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

// The Node copy of the state-root formula (fgos_holder_lock::state_root) that finds the host before any addon
// is loaded. test/util/host-bin-path.test.mjs checks it against packages/holder-lock/contracts/state-root.vectors.v1.json.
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
function readActivationFile(activationPath) {
  let text;
  try {
    text = fs.readFileSync(activationPath, 'utf8');
  } catch (error) {
    if (error.code === 'ENOENT') return null;
    throw error;
  }
  return JSON.parse(text);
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
      return { bin: null, tried };
    }
    if (path.dirname(dir) === dir) {
      tried.push(`no ${INSTALLATION}/activation.json above ${path.resolve(cwd)}`);
      break;
    }
  }
  // A linked worktree sits beside the main checkout, not under it, so the walk never reaches the activation the
  // main checkout holds. Only the main checkout of the same repository is consulted, never another checkout.
  const main = mainCheckoutOfLinkedWorktree(cwd);
  if (main) {
    const installationDir = path.join(main, INSTALLATION);
    if (fs.existsSync(path.join(installationDir, 'activation.json'))) {
      tried.push(path.join(installationDir, 'activation.json'));
      const { bin, reason } = activationHostBin(installationDir);
      if (bin) return { bin, tried };
      if (!tried.includes(reason)) tried.push(reason);
    }
  }
  return { bin: null, tried };
}

/**
 * The main checkout of the repository `dir` is a linked worktree of, or null. Read from the files git itself writes
 * (no git process: the git one-door rule). A linked worktree's `.git` is a file naming `<common>/worktrees/<id>`;
 * that directory names the worktree back (`gitdir`) and the common directory (`commondir`). The link counts only when
 * it points back to this very worktree, so a cloned `.git` file cannot name some other checkout.
 */
export function mainCheckoutOfLinkedWorktree(dir) {
  try {
    let top = path.resolve(dir);
    while (!fs.existsSync(path.join(top, '.git'))) {
      const up = path.dirname(top);
      if (up === top) return null;
      top = up;
    }
    const dotGit = path.join(top, '.git');
    if (!fs.statSync(dotGit).isFile()) return null;
    const named = /^gitdir:\s*(.+?)\s*$/m.exec(fs.readFileSync(dotGit, 'utf8'));
    if (!named) return null;
    const gitDir = path.resolve(top, named[1]);
    const backLink = fs.readFileSync(path.join(gitDir, 'gitdir'), 'utf8').trim();
    if (fs.realpathSync(path.resolve(gitDir, backLink)) !== fs.realpathSync(dotGit)) return null;
    const commonDir = fs.realpathSync(path.resolve(gitDir, fs.readFileSync(path.join(gitDir, 'commondir'), 'utf8').trim()));
    if (path.basename(commonDir) !== '.git' || path.dirname(gitDir) !== path.join(commonDir, 'worktrees')) return null;
    return path.dirname(commonDir);
  } catch {
    return null;
  }
}

/** This process's environment for a child that is a native route of the host: the same, minus the invocation record path, so an internal route never writes a record. */
export function routeEnv(env = process.env) {
  const child = { ...env };
  delete child.FGOS_INVOCATION_RECORD_PATH;
  return child;
}

const HOST_TIMEOUT_MS = 5_000;
const CONVENTION_UNKNOWN_VERB =
  'fgos: unknown verb "convention". Usage: fgos <command> [args...]';

/**
 * The host binary of the project `dir` sits in, through the one activation reader
 * (`resolveActiveHostBin`): FGOS_HOST_BIN, else the activation at the nearest
 * `.fgos/installation` at or above `dir` (a `.fgos` path names its project). Never another
 * checkout's host, never `target/` or `$PATH`. Returns an absolute path or null.
 */
export function resolveHostBin(dir = process.cwd()) {
  const cleanDir = typeof dir === 'string' && dir.endsWith('.fgos') ? path.dirname(dir) : dir;
  return resolveActiveHostBin({ cwd: cleanDir }).bin;
}

/**
 * Invokes the Rust host binary with `args`, measuring `dir` as given: a store client that wants the main
 * checkout resolves it before calling.
 *
 * @param {string[]} args CLI arguments for fgos (e.g. ['metrics', 'ping'])
 * @param {object} [options]
 * @param {string|Buffer} [options.input] stdin payload
 * @param {string} [options.dir] starting directory (defaults to process.cwd())
 * @param {string} [options.cwd] working directory of the host child, for a verb that acts on the caller's own directory (defaults to this process's)
 * @param {number} [options.timeoutMs] bound on a hung host (defaults to five seconds); a caller whose verb reads a whole
 *   model or runs on a loaded machine gives a longer one
 * @returns {object} data field from the returned fgos.v1 envelope
 */
export function invokeHost(args, { input, dir = process.cwd(), cwd, timeoutMs = HOST_TIMEOUT_MS } = {}) {
  const hostBin = resolveHostBin(dir);
  if (!hostBin) {
    const err = new Error('Rust host binary unavailable (FGOS_HOST_BIN unset and no active installation manifest)');
    err.code = 'host-unavailable';
    throw err;
  }

  const cleanDir = typeof dir === 'string' && dir.endsWith('.fgos') ? path.dirname(dir) : dir;
  const rootDir = path.resolve(cleanDir);
  const separator = args.indexOf('--');
  const fullArgs = separator === -1
    ? [...args, '--dir', rootDir]
    : [...args.slice(0, separator), '--dir', rootDir, ...args.slice(separator)];

  let stdout;
  try {
    // The call serves one door of the running Node verb, whose own triggers run the command's Event Store lifecycle:
    // the recursion guard (set already when the host started this payload) tells the host to run none of its own.
    stdout = execFileSync(hostBin, fullArgs, {
      input,
      cwd,
      env: { ...process.env, FGOS_RUST_HOST_RECURSION_GUARD: '1' },
      encoding: 'utf8',
      stdio: ['pipe', 'pipe', 'pipe'],
      maxBuffer: 10 * 1024 * 1024,
      timeout: timeoutMs,
    });
  } catch (err) {
    const stderr = err.stderr ? err.stderr.toString('utf8') : '';
    const versionMismatch =
      (err.status === 4 && stderr.trim() === CONVENTION_UNKNOWN_VERB)
      || (
        err.status === 4
        && args[0] === 'metrics'
        && args[1] === 'coverage'
        && stderr.trim().startsWith('fgos: unknown metrics subcommand "coverage". Available:')
      );
    if (versionMismatch) {
      const mismatchErr = new Error(`Host version mismatch: ${stderr.trim()}`);
      mismatchErr.code = 'host-version-mismatch';
      mismatchErr.stderr = stderr;
      mismatchErr.status = err.status;
      throw mismatchErr;
    }
    const timedOut = err.code === 'ETIMEDOUT';
    const hostErr = new Error(
      timedOut
        ? `Rust host timed out after ${timeoutMs}ms`
        : (stderr.trim() || err.message)
    );
    hostErr.code = 'host-exec-error';
    hostErr.causeCode = err.code;
    hostErr.timedOut = timedOut;
    hostErr.status = err.status;
    hostErr.stderr = stderr;
    throw hostErr;
  }

  let envelope;
  try {
    envelope = JSON.parse(stdout);
  } catch (parseErr) {
    const err = new Error(`Failed to parse host envelope JSON: ${parseErr.message}\nRaw stdout: ${stdout}`);
    err.code = 'host-invalid-envelope';
    throw err;
  }
  if (
    !envelope
    || typeof envelope !== 'object'
    || envelope.contract !== 'fgos.v1'
    || !Object.hasOwn(envelope, 'data')
  ) {
    const err = new Error('Host returned an invalid fgos.v1 envelope');
    err.code = 'host-invalid-envelope';
    throw err;
  }
  return envelope.data;
}
