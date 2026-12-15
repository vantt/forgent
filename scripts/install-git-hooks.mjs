#!/usr/bin/env node
// install-git-hooks.mjs -- the `npm run setup:hooks` entry point: wires this repository's .githooks/ as
// core.hooksPath of its main checkout, fill only (a custom hook directory is always preserved). Repository
// tooling: Git's RepositoryConfig owns the config write, its locking and its provenance; this file only
// translates its reports. The doctor row `main-checkout-hook-wired` is the host's (Rust), never this file.

import { existsSync } from 'node:fs';
import path from 'node:path';
import { randomUUID } from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { createGitInspect, gitPortOptions } from '../src/git/inspect.mjs';
import { createGitRepositoryConfig } from '../src/git/config.mjs';
import { nativeError } from '../src/git/native.mjs';
import { isMainModule } from './lib/is-main-module.mjs';

function hooksContext(cwd) {
  const options = gitPortOptions(cwd);
  const facts = createGitInspect(options).resolveRepo();
  if (facts.notARepository) return null;
  const ownedPath = path.join(facts.trustedMainRoot, '.githooks');
  return { port: createGitRepositoryConfig({ ...options, trustedMain: facts.trustedMainRoot }), ownedPath };
}

// Whether the hooks path is wired to the owned directory is RepositoryConfig's answer (`wired` of its report).
const wired = (report) => report.wired === true;

/** Fill only: a custom hook directory is always preserved. */
export function installGitHooks(repoRoot) {
  if (!existsSync(path.join(repoRoot, '.git'))) return { wired: false, skippedExisting: null };
  const context = hooksContext(repoRoot);
  if (!context) return { wired: false, skippedExisting: null };
  const before = context.port.inspectHooks({ ownedPath: context.ownedPath });
  if (wired(before)) return { wired: true, skippedExisting: null };
  if (before.configuredPath) return { wired: false, skippedExisting: before.configuredPath };
  if (!existsSync(context.ownedPath)) return { wired: false, skippedExisting: null };
  const after = context.port.ensureHooks({ ownedPath: context.ownedPath, operationId: randomUUID() });
  return { wired: wired(after), skippedExisting: after.status === 'skippedExisting' ? after.configuredPath : null };
}

function runCli() {
  const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
  try {
    installGitHooks(repoRoot);
  } catch (error) {
    // A RepositoryConfig refusal is a typed report (code + cause), not a crash:
    // name it and fail; anything else is a real bug and keeps its stack.
    const report = nativeError(error);
    if (typeof report.code !== 'string') throw error;
    process.stderr.write(`install-git-hooks: Git RepositoryConfig refused to wire core.hooksPath in ${repoRoot}: ${report.cause ?? report.code} (${report.code})\n`);
    process.exitCode = 1;
  }
}

if (isMainModule(import.meta.url)) {
  runCli();
}
