// A project of the test's own for tests that compose start text from this repository's personas and rules: the
// working `core/` and `domains/` trees, plus the compiled rule set and held outside text read from the Git index.
// A linked worktree made by fgOS carries no `.fgos`, and a checkout that does may be rewriting it.

import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { makeFixtureDir } from './fixture-dir.mjs';

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');

/** The fixture project's root; its directory name is the project name. */
export function startContextProject() {
  const root = path.join(makeFixtureDir('fgos-start-context-'), 'forgent');
  for (const dir of ['core', 'domains']) fs.cpSync(path.join(REPO_ROOT, dir), path.join(root, dir), { recursive: true });
  const git = (args, input) => execFileSync('git', ['-C', REPO_ROOT, ...args], { input });
  git(
    ['checkout-index', '--ignore-skip-worktree-bits', `--prefix=${root}/`, '-z', '--stdin'],
    git(['ls-files', '-z', '--', '.fgos/instructions']),
  );
  return root;
}
