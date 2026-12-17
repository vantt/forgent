#!/usr/bin/env node
// fgos-session-start-hook.mjs — injects the canonical fgOS paths (tsk-63j
// D1's second resolver entry point) as session context at SessionStart.
//
// NEVER THROWS, ALWAYS EXITS 0 (the discipline of the global session-init.cjs
// hook this mirrors): path injection is pure convenience, never load-bearing
// on whether a session can start. A resolution failure (not a git repo, no
// HEAD yet) degrades to silence rather than blocking or noising up every
// session opened in this repo.

import path from 'node:path';
import { mainCheckoutRoot } from './lib/git-ports.mjs';

// The skill root a Claude Code session sees: the project directory, or the nested prefix beneath it.
function skillRootOf(env) {
  if (!env.CLAUDE_PROJECT_DIR) return null;
  return env.FGOS_NESTED_PREFIX ? path.join(env.CLAUDE_PROJECT_DIR, env.FGOS_NESTED_PREFIX) : env.CLAUDE_PROJECT_DIR;
}

function main() {
  const fgosDir = path.join(mainCheckoutRoot(), '.fgos');
  const skillRoot = skillRootOf(process.env);

  const lines = [
    'fgOS canonical paths:',
    `- storage: ${fgosDir}`,
    `- logs: ${path.join(fgosDir, 'logs')}`,
  ];
  if (skillRoot) lines.push(`- skill root: ${skillRoot}`);

  console.log(lines.join('\n'));
}

try {
  main();
} catch {
  // Silent degrade — see file header. A session must still start even when
  // this repo's cwd is not (yet) a usable git checkout.
}
process.exit(0);
