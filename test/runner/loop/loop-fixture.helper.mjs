import '../../helpers/process-tmp-root.mjs';
import { seedStubAgentClis } from '../../helpers/agent-clis.mjs';
seedStubAgentClis('claude', 'codex', 'omp', 'pi', 'agy', 'glm', 'disallowed-provider');
import { activateGitFixture } from '../worktree-native-fixture.helper.mjs';
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { initStore, addWork } from '../../../src/state/store.mjs';
import { createWorktree, removeWorktree, createBranchRef } from '../../../src/runner/worktree.mjs';
import { runOnce as loopRunOnce, runWatch as loopRunWatch, resolveRepoRoot } from '../../../src/runner/loop.mjs';
import { confinedRunnerConfig, persistRunnerConfig, countWorkerRuns, priorUnitRunsSource } from '../loop-worker-fixture.helper.mjs';
import { seedFileLocalBwrapRegistry } from '../confinement-registry-fixture.helper.mjs';
import { confinedUnitConfig } from '../driver-unit-fixture.helper.mjs';
import { makeFixtureDir } from '../../helpers/fixture-dir.mjs';
import { invokeHost } from '../../../src/native/host-bin.mjs';


// Friction records live in the Observe record store, read through the host's own
// friction door (the store's shape is the host's), not the work event log.
export function readFrictionRecords(dir, workId) {
  const root = path.basename(dir) === '.fgos' ? path.dirname(dir) : dir;
  return invokeHost(['friction', 'show', `work:${workId}`], { dir: root }).records ?? [];
}

// Workers run confined (bwrap) as Unit runs: posture checks consult the
// machine backend registry, kept file-local here.
seedFileLocalBwrapRegistry();

/** The loop reads its worker config from the repo's own .fgos/config.json
 * (runUnit), so every config a test hands the loop is also put on disk, with
 * a confined invocation each worker can bind. */
export function withConfinedConfig(options) {
  if (!options?.config) return options;
  // The loop hands this config to its driver steps too, whose operations need a review pool.
  const config = confinedUnitConfig(confinedRunnerConfig(options.config));
  const repoRoot = options.repoRoot ?? resolveRepoRoot(options.cwd ?? process.cwd());
  persistRunnerConfig(repoRoot, config);
  return { ...options, config };
}
export const runOnce = (options) => loopRunOnce(withConfinedConfig(options));
export const runWatch = (options) => loopRunWatch(withConfinedConfig(options));

// Fake executors only — every "worker" spawned here is a node script this
// shared helper writes into a mkdtemp directory on behalf of the eight loop
// test files (test/runner/loop.test.mjs and the seven topic files under
// test/runner/loop/). Every test builds its own disposable git repo (git init
// in mkdtemp) with its own `.fgos/` inside it; nothing here ever creates a
// worktree, a branch, or a `.fgos/` entry in THIS repo (forgent itself).

export const noLog = () => {};

// Pinned to "main" (mirrors merge.test.mjs's initRepo()): cell fan-out-parallel-9
// wires createBranchRef's default baseRef ('main', worktree.mjs) into a real
// leaf dispatch path, so a leaf whose root has no branch yet forks it from
// literally "main" — a bare `git init` leaves the default branch name to this
// machine's `init.defaultBranch` (often not "main"), which would make that
// codepath fail here even though the real forgent/repo (whose default branch
// really is "main") is unaffected.
export function initTempRepo() {
  const repoRoot = fs.realpathSync.native(makeFixtureDir('fgos-loop-test-repo-'));
  execFileSync('git', ['init', '-q', '-b', 'main'], { cwd: repoRoot });
  execFileSync('git', ['config', 'user.email', 'test@example.com'], { cwd: repoRoot });
  execFileSync('git', ['config', 'user.name', 'Test'], { cwd: repoRoot });
  fs.writeFileSync(path.join(repoRoot, 'seed.txt'), 'seed\n');
  execFileSync('git', ['add', 'seed.txt'], { cwd: repoRoot });
  execFileSync('git', ['commit', '-q', '-m', 'init'], { cwd: repoRoot });
  activateGitFixture(repoRoot);
  return repoRoot;
}

// Outside /tmp: a confined worker sees a private tmpfs there, not these files.
export function mkTempDir(prefix) {
  return fs.realpathSync.native(makeFixtureDir(prefix));
}

export function seedItem(dir, overrides = {}) {
  const item = {
    id: 'item-x',
    title: 'Produce the output file',
    kind: 'feature',
    status: 'todo',
    deps: [],
    risk: 'light',
    refs: [],
    verify: 'test -f output.txt',
    ...overrides,
  };
  addWork(dir, item);
  return item;
}

/** A worker that behaves: produces a file and leaves it in its worktree for
 * the runner to commit. Never touches git or `.fgos/`. */
export function writeCommittingExecutor(scriptDir, counterFile, produce = 'output.txt') {
  const scriptPath = path.join(scriptDir, 'committing-executor.mjs');
  fs.writeFileSync(
    scriptPath,
    `
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
fs.writeFileSync(${JSON.stringify(produce)}, 'produced by worker ' + Date.now() + '\\n');
`,
  );
  return scriptPath;
}

/** A worker that writes several DISTINCT stdout chunks (separate write()
 * calls, keyed by the item's own produce target so two concurrent items
 * never share a marker) before producing its file — for proving the item's
 * `.fgos/logs/<id>.log` carries that worker's full stdout, and only its own. */
export function writeChunkyCommittingExecutor(scriptDir, counterFile) {
  const scriptPath = path.join(scriptDir, 'chunky-committing-executor.mjs');
  fs.writeFileSync(
    scriptPath,
    `
import fs from 'node:fs';
import { execFileSync } from 'node:child_process';
const prompt = process.argv[2] ?? '';
const match = prompt.match(/test -f (\\S+)/);
const file = match ? match[1] : 'output.txt';
process.stdout.write('chunk-1-for-' + file + '\\n');
process.stdout.write('chunk-2-for-' + file + '\\n');
fs.writeFileSync(file, 'produced by worker\\n');
`,
  );
  return scriptPath;
}

/** A worker that runs but leaves the worktree untouched. */
export function writeNoChangeExecutor(scriptDir, counterFile) {
  const scriptPath = path.join(scriptDir, 'no-change-executor.mjs');
  fs.writeFileSync(
    scriptPath,
    `
import fs from 'node:fs';
`,
  );
  return scriptPath;
}

/** A worker that produces the verify target, then holds still until the
 * test releases it: it writes `.started` in its worktree and waits (up to
 * 20s) for `.go`, then removes both. A confined worker cannot write the main
 * repo's .fgos, so a race "behind the runner's back" is played by the test
 * itself while the worker holds (see `raceWhileWorkerHolds`). */
export function writeHoldingExecutor(scriptDir) {
  const scriptPath = path.join(scriptDir, 'holding-executor.mjs');
  fs.writeFileSync(
    scriptPath,
    `
import fs from 'node:fs';
fs.writeFileSync('output.txt', 'produced by worker\\n');
fs.writeFileSync('.started', '');
const until = Date.now() + 20000;
while (!fs.existsSync('.go') && Date.now() < until) Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 50);
fs.rmSync('.go', { force: true });
fs.rmSync('.started', { force: true });
`,
  );
  return scriptPath;
}

/** Run `race()` once the holding worker of `id` has started, then release it. */
export async function raceWhileWorkerHolds(worktreeDir, id, race) {
  const until = Date.now() + 20000;
  for (;;) {
    const started = fs.readdirSync(worktreeDir).find((name) => name.includes(id) && fs.existsSync(path.join(worktreeDir, name, '.started')));
    if (started) {
      await race();
      fs.writeFileSync(path.join(worktreeDir, started, '.go'), '');
      return;
    }
    if (Date.now() > until) throw new Error(`the holding worker for "${id}" never started`);
    await new Promise((r) => setTimeout(r, 50));
  }
}

/** A worker that proves it runs at the same moment as another one: it marks
 * its own worktree `.running` (naming the file its item's `test -f <file>`
 * verify wants), then waits until a sibling worktree under `worktreeDir`
 * carries a running mark for a different file, and only then writes its proof
 * file. It prints which peer it saw (stdout, since a confined worker writes
 * nothing outside its worktree; the item's log keeps it). Under sequential
 * dispatch the first worker never sees a peer: it writes nothing, fails
 * goal-check and the item parks. No wall-clock bound decides the outcome, so
 * a slow machine only makes the wait longer, never the proof weaker. */
export function writeRendezvousExecutor(scriptDir, worktreeDir, waitMs = 20000) {
  const scriptPath = path.join(scriptDir, 'rendezvous-executor.mjs');
  fs.writeFileSync(
    scriptPath,
    `
import fs from 'node:fs';
import path from 'node:path';
const prompt = process.argv[2] ?? '';
const match = prompt.match(/test -f (\\S+)/);
const file = match ? match[1] : 'output.txt';
fs.writeFileSync('.running', file);
const worktrees = ${JSON.stringify(worktreeDir)};
let peer = null;
for (const until = Date.now() + ${waitMs}; !peer && Date.now() < until;) {
  for (const name of fs.readdirSync(worktrees)) {
    let mark = null;
    try { mark = fs.readFileSync(path.join(worktrees, name, '.running'), 'utf8'); } catch { continue; }
    if (mark !== file) { peer = mark; break; }
  }
  if (!peer) Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 20);
}
process.stdout.write('peer-running=' + (peer ?? 'none') + '\\n');
if (peer) fs.writeFileSync(file, 'produced by worker\\n');
`,
  );
  return scriptPath;
}

/** A worker that fails verify on its first attempt (commits junk.txt, not
 * the output the seeded item's verify demands) then succeeds on its retry
 * (commits output.txt) — proves a retry's reset target: whichever attempt
 * this is decided purely from how many runs the counter file already
 * recorded, so it needs no state beyond what dispatchClaimedItem's own
 * retry loop already drives. */
export function writeFlakyThenFixingExecutor(scriptDir, counterFile) {
  const scriptPath = path.join(scriptDir, 'flaky-then-fixing-executor.mjs');
  // A confined worker cannot keep a counter of its own; it counts the unit
  // runs the runner already made for this repo (read-only to the worker).
  fs.writeFileSync(
    scriptPath,
    `
import fs from 'node:fs';
const priorRuns = ${priorUnitRunsSource(repoOfCounter(counterFile))};
if (priorRuns === 0) {
  fs.writeFileSync('junk.txt', 'wrong output from the failed first attempt\\n');
} else {
  fs.writeFileSync('output.txt', 'correct output from the retry\\n');
}
`,
  );
  return scriptPath;
}

export const DUMMY_CONFIG = {
  executor: { providerModel: 'claude', allowCrossProvider: true, command: '/no/such/executor-binary-xyz', args: ['{prompt}'] },
  modelPolicies: {
    claude: { nano: 'haiku', standard: 'sonnet', frontier: 'opus' },
    node: { nano: 'haiku', standard: 'sonnet', frontier: 'opus' },
  },
  timeoutMs: 30000,
};

export function configFor(scriptPath) {
  return {
    executor: { allowCrossProvider: true, providerModel: 'node', command: process.execPath, args: [scriptPath, '{prompt}', '--model', '{model}'] },
    modelPolicies: {
      node: { nano: 'haiku', standard: 'sonnet', frontier: 'opus' },
      claude: { nano: 'haiku', standard: 'sonnet', frontier: 'opus' },
    },
    timeoutMs: 30000,
  };
}

export function branchExists(repoRoot, branch) {
  try {
    execFileSync('git', ['rev-parse', '--verify', '--quiet', `refs/heads/${branch}`], {
      cwd: repoRoot,
      encoding: 'utf8',
    });
    return true;
  } catch {
    return false;
  }
}

/** The repo a `setup()` counter path names (`<repo>/.fgos/worker-runs`). */
export function repoOfCounter(counterFile) {
  return path.dirname(path.dirname(counterFile));
}

/** How many workers the loop launched: one settled run directory per launch. */
export function countRuns(counterFile) {
  return countWorkerRuns(repoOfCounter(counterFile));
}

/** Plant a real commit directly on `branch` via a throwaway worktree
 * checkout (mirrors worktree.test.mjs's `commitOnWorktree`), synthesizing
 * "a branch that already carries content" without a real merge/dispatch —
 * exactly what cell fan-out-parallel-9's own tests need to prove
 * fork-from-tip/branch-reuse without the (still deferred) approve-side
 * leaf-to-root merge mechanism. */
export function plantCommit(repoRoot, worktreeDir, id, filename, contents) {
  const wt = createWorktree(repoRoot, id, { worktreeDir });
  const fullPath = path.join(wt.path, filename);
  fs.mkdirSync(path.dirname(fullPath), { recursive: true });
  fs.writeFileSync(fullPath, contents);
  execFileSync('git', ['add', filename], { cwd: wt.path });
  execFileSync('git', ['commit', '-q', '-m', `planted: ${filename}`], { cwd: wt.path });
  removeWorktree(repoRoot, wt.path);
}

/** True when `ref` contains `filename` at its tip — used to prove a branch's
 * ACTUAL fork point/content (which base ref its history includes), not just
 * its name. */
export function fileAtRef(repoRoot, ref, filename) {
  try {
    // stderr silenced (mirrors branchExists's `--quiet` rev-parse above): a
    // missing path is an expected, asserted-on outcome in these tests, not a
    // real failure worth printing "fatal: path ... does not exist" for.
    execFileSync('git', ['show', `${ref}:${filename}`], { cwd: repoRoot, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] });
    return true;
  } catch {
    return false;
  }
}

export function setup() {
  const repoRoot = initTempRepo();
  const dir = path.join(repoRoot, '.fgos');
  initStore(dir);
  const scriptDir = mkTempDir('fgos-loop-test-exec-');
  const worktreeDir = mkTempDir('fgos-loop-test-wt-');
  // Never written: a confined worker cannot reach it. It only names the repo
  // whose runner-made run directories `countRuns` counts.
  const counterFile = path.join(dir, 'worker-runs');
  return { repoRoot, dir, scriptDir, worktreeDir, counterFile };
}

// ---------------------------------------------------------------------------

/** Fake executor for the validate-plan happy path: assignment prompts (the
 * "Write structured JSON to ...result-1.json" instruction) get a valid
 * READY claim + a substantive report into the run dir parsed from the prompt;
 * any other prompt (the drain run's primary worker, when the planning edge
 * actually advances) produces and commits output.txt so the engine's own
 * verify can pass. Never touches `.fgos/`. */
export function writeValidatePlanHappyExecutor(scriptDir) {
  const scriptPath = path.join(scriptDir, 'validate-plan-happy-executor.mjs');
  fs.writeFileSync(
    scriptPath,
    `
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
const prompt = process.argv.slice(2).join(' ');
// The loop's own worker prompt (# Goal) carries the claim line too, since it
// runs as a Unit; only a driver operation's prompt is answered with a claim.
const match = /Write structured JSON to (\\S+result-1\\.json)/.exec(prompt);
const operationPrompt = match && !prompt.includes('# Goal');
if (operationPrompt) {
  const runDir = path.dirname(match[1]);
  fs.mkdirSync(runDir, { recursive: true });
  fs.writeFileSync(
    path.join(runDir, 'report-1.md'),
    '# Validation Report\\nReality gate: all six dimensions PASS with citations (src/index.mjs).\\nFeasibility matrix: the medium risk row is backed by src/index.mjs.\\nConclusion: the plan is sound and ready.\\n',
  );
  fs.writeFileSync(
    path.join(runDir, 'result-1.json'),
    JSON.stringify({
      status: 'done',
      verdict: 'READY',
      summary: 'Plan sound',
      realityGate: {
        modeFit: { status: 'PASS', citation: 'src/index.mjs' },
        repoFit: { status: 'PASS', citation: 'src/index.mjs' },
        assumptions: { status: 'PASS', citation: 'src/index.mjs' },
        smallerPath: { status: 'PASS', citation: 'src/index.mjs' },
        proofSurface: { status: 'PASS', citation: 'src/index.mjs' },
        impactAnalysisPosture: { status: 'PASS', citation: 'src/index.mjs' },
      },
      feasibilityMatrix: [{ risk: 'medium risk', backing: 'src/index.mjs' }],
    }),
  );
} else {
  fs.writeFileSync('output.txt', 'produced by worker\\n');
  const statusStr = execFileSync('git', ['status', '--porcelain'], { encoding: 'utf8' });
  if (statusStr.trim().length > 0) {
  }
}
process.exit(0);
`,
  );
  return scriptPath;
}

/** Cell 6.1 fixture: temp repo with the validate-plan task-spec stub, a real
 * src/index.mjs citation target, a committed docsRef/plan.md (`planModeLine`
 * optionally declares tiny/small mode so resolvePlan's runner pass-through
 * edge is reachable), and the seeded planning/todo item. `executorFactory`
 * swaps the fake executor for cell 6.2 negative variants. */
export function setupValidatePlanFixture({ planModeLine = '', executorFactory = writeValidatePlanHappyExecutor } = {}) {
  const base = setup();
  const id = 'cell61-plan-item';
  const taskSpecDir = path.join(base.repoRoot, 'domains', 'coding', 'task-specs');
  fs.mkdirSync(taskSpecDir, { recursive: true });
  fs.writeFileSync(path.join(taskSpecDir, 'validate-plan.md'), '# validate-plan\n');
  fs.mkdirSync(path.join(base.repoRoot, 'src'), { recursive: true });
  fs.writeFileSync(path.join(base.repoRoot, 'src', 'index.mjs'), '// citation target\n');

  const docsRef = 'docs/history/cell61-plan-item';
  const planContent = `${planModeLine}## Reality gate\n- Mode fit: PASS (src/index.mjs)\n- Repo fit: PASS (src/index.mjs)\n- Assumptions: PASS (src/index.mjs)\n- Smaller path: PASS (src/index.mjs)\n- Proof surface: PASS (src/index.mjs)\n- Impact-analysis posture: PASS (src/index.mjs)\n## Feasibility matrix\n- medium risk: src/index.mjs\n`;
  fs.mkdirSync(path.join(base.repoRoot, docsRef), { recursive: true });
  fs.writeFileSync(path.join(base.repoRoot, docsRef, 'plan.md'), planContent);
  execFileSync('git', ['add', docsRef, 'src'], { cwd: base.repoRoot });
  execFileSync('git', ['commit', '-q', '-m', 'add plan.md and citation target'], { cwd: base.repoRoot });

  const executorScript = executorFactory(base.scriptDir);
  const cfg = configFor(executorScript);

  seedItem(base.dir, {
    id,
    workflowStep: 'planning',
    status: 'todo',
    domain: 'coding',
    workflow: 'feature',
    docsRef,
  });
  return { ...base, id, docsRef, cfg };
}

// Each validate-plan dispatch is its own Unit run; its operation lives on the producer seat
// (`<unitRunId>/producer/1`). Oldest first: unit run ids start with their creation time.
export function validatePlanDispatches(repoRoot) {
  const assignmentsDir = path.join(repoRoot, '.fgos', 'assignments');
  const asgnIds = fs.readdirSync(assignmentsDir)
    .filter((d) => d.startsWith('unit-run-'))
    .sort()
    .map((unitRunId) => `${unitRunId}/producer/1`)
    .filter((asgnId) => {
      try {
        return JSON.parse(fs.readFileSync(path.join(assignmentsDir, asgnId, 'assignment.json'), 'utf8')).operation === 'validate-plan';
      } catch {
        return false;
      }
    });
  return { assignmentsDir, asgnIds };
}

