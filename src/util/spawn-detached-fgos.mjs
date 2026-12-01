// The one door through which a fgos CLI process hands work to a detached `fgos` child of its own and exits without
// waiting for it. The child is the same CLI entry (`bin/fgos.mjs`) run by the same node with the caller's environment,
// so it resolves the host, the state root and the writer identity exactly as the caller did. It leads its own session,
// has no IPC channel and holds no descriptor of the caller. A spawn that cannot start never throws: the caller gets
// `{ pid: null, error }` and decides what the missing child costs.
import fs from 'node:fs';
import { spawn } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { installationDir, readActivationFile } from './host-bin-path.mjs';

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
    const child = spawn(executable ?? process.execPath, executable ? args : [cliPath, ...args], { cwd, detached: true, env, stdio: ['ignore', logStdout ? out : 'ignore', out], windowsHide: true });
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

/**
 * The payload root and legacy-node entry of the release the project's activation names, read from the activation
 * record and that release's manifest (`components.legacyNode.root` / `.entry`). Never falls back to the running
 * payload: an unreadable activation throws `ActiveReleaseError` (`activation-unreadable`).
 * @returns {{ activationId: string | null, releasePath: string, payloadRoot: string, cliPath: string }}
 */
export function activeReleaseEntry(projectRoot) {
  const refuse = (detail) => new ActiveReleaseError('activation-unreadable', `the active release of ${projectRoot} cannot be read: ${detail}`);
  let activation;
  try { activation = readActivationFile(path.join(installationDir(projectRoot), 'activation.json')); } catch (err) { throw refuse(err.message); }
  if (activation?.status !== 'ready' || typeof activation.releasePath !== 'string' || !activation.releasePath) throw refuse('no ready activation');
  const releasePath = path.resolve(activation.releasePath);
  let legacy;
  try { legacy = JSON.parse(fs.readFileSync(path.join(releasePath, 'manifest.json'), 'utf8')).components?.legacyNode; } catch (err) { throw refuse(`manifest: ${err.message}`); }
  const safe = (p) => typeof p === 'string' && p !== '' && !path.isAbsolute(p) && !p.split(/[\\/]/).includes('..');
  if (!safe(legacy?.root) || !safe(legacy?.entry)) throw refuse('the manifest names no legacy-node root and entry');
  const payloadRoot = path.join(releasePath, legacy.root);
  const cliPath = path.join(payloadRoot, legacy.entry);
  if (!fs.existsSync(cliPath)) throw refuse(`entry ${cliPath} is missing`);
  return { activationId: typeof activation.activationId === 'string' ? activation.activationId : null, releasePath, payloadRoot, cliPath };
}
