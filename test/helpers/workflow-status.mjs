// `fgos workflow status <id> --dir <root>` and `fgos workflow records --dir <root>` as a Workflow test reads them: the
// host's answer (the read side is the host's, packages/workflow/rust), its `data` on success, else an error carrying
// the refusal's code where the text names one (`case-not-found`, `invalid-case-id`).
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnFgos } from './cli-entry.mjs';

const FGOS = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../bin/fgos.mjs');

function read(args, { repoRoot, cwd } = {}) {
  const root = repoRoot ?? cwd ?? process.cwd();
  const result = spawnFgos(FGOS, ['workflow', ...args, '--json', '--dir', root], { cwd: cwd ?? root, encoding: 'utf8' });
  if (result.status === 0) return JSON.parse(result.stdout).data;
  const message = (result.stderr || result.stdout).trim().replace(/^fgos: /, '');
  const error = new Error(message);
  if (/^Workflow run ".*" not found$/.test(message)) error.code = 'case-not-found';
  else if (/\(invalid-case-id\)/.test(message)) error.code = 'invalid-case-id';
  throw error;
}

/** The status of one case, as the host answers it. */
export const statusWorkflow = (workflowRunId, options) => read(['status', workflowRunId], options);

/** The scheduling records of every case, as the host answers them. */
export const workflowRecords = (options) => read(['records'], options);
