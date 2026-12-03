// The one door through which a fgos CLI process hands work to a detached `fgos` child of its own and exits without
// waiting for it. The child is the same CLI entry (`bin/fgos.mjs`) run by the same node with the caller's environment,
// so it resolves the host, the state root and the writer identity exactly as the caller did. It leads its own session,
// has no IPC channel and holds no descriptor of the caller. A spawn that cannot start never throws: the caller gets
// `{ pid: null, error }` and decides what the missing child costs.
import fs from 'node:fs';
import { spawn } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { activationFilePath, hostBinFromActivation, installationDir, readActivationFile } from './host-bin-path.mjs';
import { releasePayloadManifest, releasePayloadRoot } from './payload-root.mjs';

/** The CLI entry a detached child runs: the entry of the release payload this module sits in. */
export const OWN_CLI = fileURLToPath(new URL('../../bin/fgos.mjs', import.meta.url));

/**
 * @param {{ args: string[], cwd?: string, env?: object, logPath?: string, logStdout?: boolean, cliPath?: string, executable?: string }} spec
 *   `args` are the CLI arguments after the entry file; `executable` runs that program (the native host) with `args`
 *   in place of node and the entry file; `logPath` collects the child's output (none: discarded),
 *   its standard output too unless `logStdout` is false (then only its standard error, where progress goes).
 * @returns {{ pid: number | null, logPath: string | null, error?: string }}
 */
export function spawnDetachedCli({ args, cwd = process.cwd(), env = process.env, logPath = null, logStdout = true, cliPath = OWN_CLI, executable = null }) {
  let logFd = null;
  try {
    if (logPath) logFd = fs.openSync(logPath, 'a');
    const out = logFd ?? 'ignore';
    // A detached child outlives its caller, so it never carries the per-call containment watch token.
    const childEnv = { ...env };
    delete childEnv.FGOS_BORROW_WATCH;
    const child = spawn(executable ?? process.execPath, executable ? args : [cliPath, ...args], { cwd, detached: true, env: childEnv, stdio: ['ignore', logStdout ? out : 'ignore', out], windowsHide: true });
    // A program that cannot start reports asynchronously; swallow it so it never ends the caller.
    child.on('error', () => {});
    child.unref();
    return { pid: child.pid ?? null, logPath };
  } catch (error) {
    return { pid: null, logPath, error: error.code ?? error.message };
  } finally {
    if (logFd !== null) fs.closeSync(logFd);
  }
}

export class ActiveReleaseError extends Error {
  constructor(code, message) {
    super(message);
    this.name = 'ActiveReleaseError';
    this.code = code;
  }
}

/** The project's activation record when it is `ready`, else null (also when the record cannot be read). The one reader of "the release the project runs now". */
export function readyActivation(projectRoot) {
  try {
    const activation = readActivationFile(activationFilePath(projectRoot));
    return activation?.status === 'ready' ? activation : null;
  } catch { return null; }
}

/**
 * The payload root, legacy-node entry and host binary of the release the project's activation names, read through
 * the activation (only its `artifactDigest`, resolved by the host-binary reader; `releasePath` is never trusted),
 * host-binary and manifest readers (`components.legacyNode.root` / `.entry`). Never falls back to the
 * running payload or to an inherited `FGOS_HOST_BIN` / `FGOS_ACTIVE_*`: an unreadable activation throws
 * `ActiveReleaseError` (`activation-unreadable`).
 * @returns {{ activationId: string | null, releasePath: string, hostBin: string, payloadRoot: string, cliPath: string }}
 */
export function activeReleaseEntry(projectRoot) {
  const refuse = (detail) => new ActiveReleaseError('activation-unreadable', `the active release of ${projectRoot} cannot be read: ${detail}`);
  try { readActivationFile(activationFilePath(projectRoot)); } catch (err) { throw refuse(err.message); }
  const activation = readyActivation(projectRoot);
  if (!activation) throw refuse('no ready activation');
  const hostBin = hostBinFromActivation(installationDir(projectRoot));
  if (!hostBin) throw refuse('the activation names no usable host binary');
  const legacy = releasePayloadManifest(hostBin, null)?.manifest?.components?.legacyNode;
  const payloadRoot = releasePayloadRoot(hostBin);
  const safe = (p) => typeof p === 'string' && p !== '' && !path.isAbsolute(p) && !p.split(/[\\/]/).includes('..');
  if (!payloadRoot || !safe(legacy?.entry)) throw refuse('the manifest names no legacy-node root and entry');
  const cliPath = path.join(payloadRoot, legacy.entry);
  for (const needed of [cliPath, path.join(payloadRoot, 'src', 'session-host', 'head-start.mjs')]) {
    if (!fs.existsSync(needed)) throw refuse(`entry ${needed} is missing`);
  }
  return { activationId: typeof activation.activationId === 'string' ? activation.activationId : null, releasePath: path.dirname(path.dirname(hostBin)), hostBin, payloadRoot, cliPath };
}

/** `env` for a child that must run on `release`: its host binary named, every inherited active-release variable dropped. */
export function envForRelease(env, release) {
  const child = { ...env, FGOS_HOST_BIN: release.hostBin };
  for (const key of Object.keys(child)) if (key.startsWith('FGOS_ACTIVE_')) delete child[key];
  return child;
}
