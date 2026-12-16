// The one entry of a CLI test's call: the staged Rust host (`FGOS_HOST_BIN`). Every verb is native and `hook` runs
// or refuses its kinds itself; there is no Node entry any more.
import { spawnSync } from 'node:child_process';

/** What a staged host needs of its caller's environment to find its release. */
const HOST_VARIABLES = ['FGOS_HOST_BIN', 'FGOS_ACTIVE_RELEASE_PATH', 'FGOS_ACTIVE_MANIFEST_PATH'];

/** The process an fgos call runs as, the staged host, as `{ command, args, env }` for `spawn` or `spawnSync`. */
export function fgosProcess(args, env = process.env) {
  const hostEnv = { ...env };
  // A variable the caller names (even as undefined) is the caller's; one it does not name comes from this process.
  for (const name of HOST_VARIABLES) if (!(name in hostEnv)) hostEnv[name] = process.env[name];
  if (!hostEnv.FGOS_HOST_BIN) {
    throw new Error(`fgos ${args.join(' ')} is answered by the Rust host, but FGOS_HOST_BIN is not set; run this file through node scripts/run-tests.mjs <file>`);
  }
  return { command: hostEnv.FGOS_HOST_BIN, args, env: hostEnv };
}

/** `spawnSync` of an fgos call on the staged host. */
export function spawnFgos(args, options = {}) {
  const { command, args: argv, env } = fgosProcess(args, options.env ?? process.env);
  return spawnSync(command, argv, { ...options, env });
}
