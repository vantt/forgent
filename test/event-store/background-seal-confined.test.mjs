// A CLI Work command run by a worker inside a real bwrap domain (spec §16). The sandbox leaves the project store
// read-only, so the command is refused before it appends anything: no event exists to lose and no seal child is ever
// started in the domain. A seal child that did exist would share the fate proven in direct-crash-matrix (a session
// leader the worker leaves behind dies with the attempt domain), and the next command outside seals the backlog.
import { waitForSealChildrenOf } from '../helpers/process-tmp-root.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { seedFileLocalBwrapRegistry } from '../runner/confinement-registry-fixture.helper.mjs';
import { BIN_FGOS, bwrapUsable, createProject, readJson, startRun, waitUntil } from '../run-supervisor/support/direct-harness.mjs';
import { readProjectConfig, writeProjectConfig } from '../helpers/config-fixture.mjs';
import { prepareWorkStore } from '../../src/state/work-event-store.mjs';
import { moveWork } from '../../src/state/store.mjs';
import { scan, judge } from '../../src/native/process-identity.mjs';

const STORE_MODULE = new URL('../../src/state/store.mjs', import.meta.url).href;

seedFileLocalBwrapRegistry();
const skip = !bwrapUsable() && 'bwrap with a pid namespace is not usable on this machine';
const AGENT = path.resolve(import.meta.dirname, 'fixtures/seal-handoff-agent.mjs');

function useAgent(project, options) {
  const config = readProjectConfig(project.repoDir);
  const invocation = config.runner.executors.noisy.invocations[0];
  invocation.args = [AGENT, '{prompt}'];
  invocation.env = { AGENT_OPTS: JSON.stringify(options) };
  writeProjectConfig(project.repoDir, config);
}

test('a CLI Work command inside a confined attempt is refused read-only, starts no seal child, and the next command outside seals', { skip, timeout: 240_000 }, async () => {
  const project = createProject();
  // boundary: only a real CLI process inside a real confined attempt exercises the read-only store, so no lower layer can prove it.
  const cli = (args) => spawnSync(process.execPath, [BIN_FGOS, ...args, '--dir', project.repoDir], { cwd: project.repoDir, env: project.env, encoding: 'utf8' });
  // The item is seeded through the store door in a child of its own, under the project's identity.
  const seed = { id: 'cf-1', title: 'T', kind: 'task', status: 'todo', deps: [], risk: 'light', refs: [], verify: 'true', workflowStep: 'executing', description: 'confined seal fixture' };
  const added = spawnSync(process.execPath, ['--input-type=module', '-e', `import { addWork } from ${JSON.stringify(STORE_MODULE)}; addWork(process.argv[1], JSON.parse(process.argv[2]));`, path.join(project.repoDir, '.fgos'), JSON.stringify(seed)], { cwd: project.repoDir, env: project.env, encoding: 'utf8' });
  assert.equal(added.status, 0, added.stderr);
  waitForSealChildrenOf(project.repoDir);
  const dirOf = path.join(project.repoDir, '.fgos');
  moveWork(dirOf, { id: 'cf-1', to: 'awaiting-approval', role: 'human' });
  const store = prepareWorkStore(dirOf, dirOf).store;
  const total = () => store.read({ streams: ['project'] }, []).events.length;
  const eventsBefore = total();
  // The sandbox scrubs the environment: the worker is handed the host and identity variables the command needs.
  const env = Object.fromEntries(Object.entries(project.env).filter(([key]) => key.startsWith('FGOS_') && key !== 'FGOS_SESSION_ID'));
  useAgent(project, { bin: BIN_FGOS, repo: project.repoDir, args: ['rebuild'], env });

  await startRun(project, project.unitFile('confined-seal')).exited;
  const dir = await waitUntil(() => project.attemptDirs().find((d) => fs.existsSync(path.join(d, 'closed.json'))), { timeoutMs: 150_000, what: 'the attempt to close' });
  const command = readJson(path.join(dir, 'worker-output/outbox/command.json'));
  assert.notEqual(command.status, 0, 'the command did not succeed inside the sandbox');
  assert.match(command.stderr, /EROFS/, 'the store is read-only for the worker');
  assert.equal(total(), eventsBefore, 'the refused command appended nothing');

  const views = scan({});
  const sealChildren = views === 'unsupported' ? [] : views.filter((view) => {
    const args = Array.isArray(view.cmdline) ? view.cmdline.join(' ') : String(view.cmdline);
    return args.includes(' events seal ') && args.includes(project.repoDir) && (view.tuple === null || judge(view.tuple) !== 'dead');
  });
  assert.deepEqual(sealChildren, [], 'no seal child was started');

  // An approval is sealed on write, so the same command outside the sandbox hands the whole backlog to a seal child.
  const approved = cli(['approve', 'cf-1']);
  assert.equal(approved.status, 0, approved.stderr);
  const receipt = () => {
    const file = path.join(project.repoDir, '.git', 'fgos', 'events', 'project', 'sealed.json');
    return fs.existsSync(file) ? JSON.parse(fs.readFileSync(file)).lastSeq : 0;
  };
  await waitUntil(() => receipt() === total(), { timeoutMs: 20_000, what: 'the command outside the sandbox to seal every event' });
});
