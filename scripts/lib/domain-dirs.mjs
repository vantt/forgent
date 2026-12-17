// domain-dirs.mjs — the repo tooling's one walk over a `domains/` directory and its one domain catalog: the skill
// wrappers, the domain registry build and the tests read the payload's domains through it. node:fs, node:path and
// node:url only. The host reads a domain through its own compiled registry (fgos_work_item), never through this.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

/** The fgOS payload this script belongs to: the directory above `scripts/`. Domain doctrine is read from here and nowhere
 * else (owner decision 79 Q4); a project's own `domains/` directory is never doctrine. */
export const PAYLOAD_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');

/** The domain every item without an explicit `domain` field belongs to, as the repo tooling names it (the host's one
 * place is `fgos_work_item::render::DEFAULT_DOMAIN`). */
export const DEFAULT_DOMAIN = 'coding';

/** The contract a `compiled.json` carries; the host's reader refuses another major version by name. */
export const DOMAIN_COMPILED_CONTRACT = Object.freeze({ id: 'domain-compiled', version: 1 });

/**
 * The sorted names of the domain directories directly under `domainsDir`
 * (the `domains/` folder itself). A file or a link is not a domain; an absent
 * `domainsDir` is an empty list. Filters that belong to one caller (a dot name,
 * a `registry.yaml`, a `skills/` subdir) stay at that caller.
 */
export function listDomainDirs(domainsDir) {
  let entries;
  try {
    entries = fs.readdirSync(domainsDir, { withFileTypes: true });
  } catch (err) {
    if (err.code === 'ENOENT' || err.code === 'ENOTDIR') return [];
    throw err;
  }
  return entries
    .filter((entry) => entry.isDirectory())
    .map((entry) => entry.name)
    .sort((a, b) => a.localeCompare(b));
}

/**
 * The domains of the running payload and where each one keeps its parts, answered once:
 * `{ root, domainsDir, domains: [{ name, dir, registryPath, compiledPath, sliceKindsPath, agentsDir, workflowsDir, skillsDir,
 * taskSpecsDir, promptTemplatesDir }] }`, sorted by name. The directories are named, not checked for existence.
 * `payloadRoot` is a seam for tests and the build of the payload itself; a caller that reads doctrine passes nothing.
 */
export function domainCatalog({ payloadRoot = PAYLOAD_ROOT } = {}) {
  const domainsDir = path.join(payloadRoot, 'domains');
  const domains = listDomainDirs(domainsDir).map((name) => {
    const dir = path.join(domainsDir, name);
    return {
      name,
      dir,
      registryPath: path.join(dir, 'registry.yaml'),
      compiledPath: path.join(dir, 'compiled.json'),
      sliceKindsPath: path.join(dir, 'slice-kinds.yaml'),
      agentsDir: path.join(dir, 'agents'),
      workflowsDir: path.join(dir, 'workflows'),
      skillsDir: path.join(dir, 'skills'),
      taskSpecsDir: path.join(dir, 'task-specs'),
      promptTemplatesDir: path.join(dir, 'prompt-templates'),
    };
  });
  return { root: payloadRoot, domainsDir, domains };
}
