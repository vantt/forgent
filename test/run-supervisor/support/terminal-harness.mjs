// A project for the terminal-mode tests: a git repository, a fake herdr that keeps one real pane
// (the python stand-in the Rust supervisor tests use), a herdr "server" socket this process listens on,
// and a controller started as its own process so a test can kill it. The agent is a real process the
// gate starts in the pane; what the pane's screen shows and what an agent protocol sees is whatever the
// test writes into the fake's files.
import fs from 'node:fs';
import net from 'node:net';
import os from 'node:os';
import path from 'node:path';
import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { makeFixtureDir } from '../../helpers/fixture-dir.mjs';
import { activateGitFixture } from '../../helpers/git-fixture.mjs';
import { capabilityServedBy, writeProjectConfig } from '../../helpers/config-fixture.mjs';
import { sleep, waitUntil as pollUntil } from './direct-harness.mjs';
import { fgosProcess } from '../../helpers/cli-entry.mjs';

export const FAKE_HERDR = path.resolve('packages/run-supervisor/rust/tests/fixtures/fake-herdr-pane.py');
const AGENT = path.resolve('test/run-supervisor/fixtures/terminal-agent.mjs');

// One poll loop for both harnesses (direct-harness owns it); the pane tests wait longer and look less often.
export { sleep };
export const waitUntil = (predicate, { timeoutMs = 60_000, intervalMs = 20, ...rest } = {}) => pollUntil(predicate, { timeoutMs, intervalMs, ...rest });

export const readJson = (file) => { try { return JSON.parse(fs.readFileSync(file, 'utf8')); } catch { return null; } };
// Only whole lines: a writer may still be appending the last one, and every writer ends a line with its newline.
const readLines = (file) => { try { return fs.readFileSync(file, 'utf8').split('\n').slice(0, -1).filter(Boolean); } catch { return []; } };

const VERDICTS = {
  idle: { agent: 'claude', state: 'idle', visible_idle: true, visible_working: false, visible_blocker: false, matched_rule: { id: 'live_prompt_box', priority: 950, region: 'prompt_box_body', state: 'idle' }, evaluated_rules: [{ id: 'live_prompt_box', matched: true, evidence: { region_preview: '' } }] },
  working: { agent: 'claude', state: 'working', visible_idle: false, visible_working: true, visible_blocker: false },
  blocked: { agent: 'claude', state: 'blocked', visible_idle: false, visible_working: false, visible_blocker: true },
};

/** The environment the host, the supervisor and the controller share. */
function sharedEnv(project) {
  const env = { ...process.env };
  for (const name of ['CLAUDE_CODE_SESSION_ID', 'CODEX_THREAD_ID', 'FGOS_SESSION_ID', 'HERDR_PANE_ID', 'HERDR_TAB_ID', 'HERDR_WORKSPACE_ID', 'HERDR_SESSION']) delete env[name];
  return {
    ...env,
    FGOS_HERDR_BIN: project.herdrBin,
    HERDR_SOCKET_PATH: project.herdrSocket,
    FGOS_STATE_ROOT: project.stateRoot,
    TERMINAL_AGENT_DIR: project.agentDir,
    ...(project.registryPath ? { FGOS_CONFINEMENT_BACKEND_REGISTRY_PATH: project.registryPath } : {}),
  };
}

/** bwrap with a pid namespace works on this machine. */
export function bwrapUsable() {
  return spawnSync('/usr/bin/bwrap', ['--unshare-pid', '--as-pid-1', '--ro-bind', '/', '/', '--proc', '/proc', 'true']).status === 0;
}

/**
 * `confined`: the repository and the agent's own files live outside /tmp (a confined agent gets a private
 * tmpfs over /tmp), and the machine's bwrap backend registry is a file of the project's own.
 */
export async function createTerminalProject({ name = 'tp', confined = false } = {}) {
  // A unix socket path is limited to about a hundred characters; everything socket-ish lives under /tmp.
  const scratch = fs.mkdtempSync(path.join('/tmp', `fgos-${name}-`));
  const outside = confined ? makeFixtureDir(`fgos-${name}-`) : scratch;
  const repoDir = path.join(outside, 'repo');
  const herdrDir = path.join(scratch, 'herdr-files');
  const agentDir = path.join(outside, 'agent');
  const stateRoot = path.join(scratch, 'state');
  for (const dir of [repoDir, herdrDir, agentDir]) fs.mkdirSync(dir, { recursive: true });
  // The Git driver refuses a state root that is group or world writable, whatever the caller's umask.
  fs.mkdirSync(stateRoot, { recursive: true, mode: 0o700 });
  const git = (...args) => execFileSync('git', args, { cwd: repoDir, stdio: 'ignore' });
  git('init', '-b', 'main');
  git('config', 'user.name', 'Terminal Test');
  git('config', 'user.email', 'terminal@test.local');
  fs.writeFileSync(path.join(repoDir, 'README.md'), '# Terminal\n');
  git('add', 'README.md');
  git('commit', '-m', 'init');
  activateGitFixture(repoDir);

  // The supervisor reaches herdr through `FGOS_HERDR_BIN` and nothing else of this environment, so the
  // fake's own directory is baked into a wrapper instead of travelling as a variable.
  const herdrBin = path.join(scratch, 'herdr');
  fs.writeFileSync(herdrBin, `#!/bin/sh\nFAKE_HERDR_DIR=${herdrDir} exec ${FAKE_HERDR} "$@"\n`, { mode: 0o755 });

  const herdrSocket = path.join(scratch, 'herdr.sock');
  const server = net.createServer();
  await new Promise((resolve, reject) => { server.once('error', reject); server.listen(herdrSocket, resolve); });

  let registryPath = null;
  if (confined) {
    registryPath = path.join(scratch, 'confinement-backends.json');
    fs.writeFileSync(registryPath, JSON.stringify({ contract: 'confinement-backend-registry.v1', confinementBackends: { bwrap: { type: 'bwrap', enabled: true, executable: '/usr/bin/bwrap' } } }));
  }

  const project = {
    registryPath, scratch, repoDir, herdrDir, agentDir, stateRoot, herdrSocket, herdrBin,
    children: [],
    worktreeDir: null,
    env() { return sharedEnv(project); },

    /** A linked worktree of the project's repository, for a unit that declares `writes`. */
    addWorktree() {
      project.worktreeDir = path.join(outside, 'worktree');
      git('worktree', 'add', '-b', 'unit-branch', project.worktreeDir);
      return project.worktreeDir;
    },

    /** An executor whose agent is the fixture. `commandName` makes the CLI the agent protocol sees (codex, ...). */
    executor({ kind = 'claude', commandName = null, confinement = null } = {}) {
      let command = process.execPath;
      let args = [AGENT, '{prompt}'];
      if (commandName) {
        fs.mkdirSync(path.join(outside, 'bin'), { recursive: true });
        command = path.join(outside, 'bin', commandName);
        fs.writeFileSync(command, `#!/bin/sh\nexec ${process.execPath} ${AGENT} "$@"\n`, { mode: 0o755 });
        args = ['{prompt}'];
      }
      return {
        kind: 'agent',
        // The agent serves the claude family, whatever program the fixture runs: its cells are the claude ones.
        providerModel: 'claude',
        command,
        args,
        adapter: 'herdr-spawn',
        allowCrossProvider: true,
        env: { TERMINAL_AGENT_DIR: agentDir },
        interactiveMode: { exitCommand: '/exit', kind },
        ...(confinement ? { confinement } : {}),
      };
    },

    /** The controller as a process: `fgos run` for one herdr-spawn seat (live door; no dead assignment-runner fixture). */
    startController({ env: extraEnv = {}, ...job } = {}) {
      const configDir = path.join(repoDir, '.fgos');
      fs.mkdirSync(configDir, { recursive: true });
      // `fgos run` launches a seat only through an invocation a registered backend confines: the agent is the
      // project's own wrapper, as in a confined run.
      const declared = job.executor ?? project.executor({ commandName: 'claude', confinement: { backend: 'bwrap' } });
      // An executor declared by invocations[] gives its first invocation's fields, the same ones a flat executor carries.
      const executor = declared.invocations?.[0] ?? declared;
      const timeoutMs = job.timeoutMs ?? 60_000;
      writeProjectConfig(repoDir, {
        runner: {
          defaultExecutor: 'seat',
          defaults: { tier: 'standard' }, patterns: { seatBinding: { schema: 1 } },
          timeoutMs,
          ...(job.idleTimeoutMs ? { idleTimeoutMs: job.idleTimeoutMs } : {}),
          executors: {
            seat: {
              kind: 'agent',
              allowCrossProvider: true,
              providerModel: 'claude',
              invocations: [{
                id: 'seat-herdr',
                via: 'cli',
                adapter: 'herdr-spawn',
                command: executor.command,
                args: executor.args ?? ['{prompt}'],
                env: executor.env ?? { TERMINAL_AGENT_DIR: agentDir },
                interactiveMode: executor.interactiveMode ?? { exitCommand: '/exit', kind: 'claude' },
                confinement: executor.confinement ?? { backend: 'bwrap' },
                credentialStore: { use: 'agent', homeEnv: 'HOME' },
              }],
            },
          },
          modelPolicies: job.modelPolicies ?? { claude: { standard: 'sonnet' }, seat: { standard: 'sonnet' } },
          tierFallback: Object.fromEntries(['nano', 'mini', 'standard', 'advanced', 'flagship', 'frontier'].map((tier) => [tier, ['seat']])),
          capabilities: { 'docs:write': capabilityServedBy(['seat'], 'docs:write') },
        },
      });
      const unitFile = path.join(repoDir, `unit-${job.workId ?? name}.json`);
      fs.writeFileSync(unitFile, JSON.stringify({
        id: job.workId ?? `u-${name}`,
        objective: job.description ?? 'terminal mode test',
        capability: 'docs:write',
        writes: [],
      }));
      const call = fgosProcess(['run', '--unit', unitFile, '--dir', repoDir], { ...project.env(), HERDR_ENV: '1', ...extraEnv });
      const child = spawn(call.command, call.args, { cwd: repoDir, env: call.env, stdio: ['ignore', 'pipe', 'pipe'] });
      let stdout = '';
      let stderr = '';
      child.stdout.on('data', (chunk) => { stdout += chunk; });
      child.stderr.on('data', (chunk) => { stderr += chunk; });
      const exited = new Promise((resolve) => child.on('exit', (code, signal) => resolve({ code, signal })));
      const run = {
        child, exited,
        output: () => ({ stdout, stderr }),
        /** Settled attempt result shaped like the old controller JSON line. */
        answer: () => {
          const dir = project.attemptDir();
          if (!dir) return null;
          const result = readJson(path.join(dir, 'result.json'));
          if (!result) return null;
          return { ok: true, result };
        },
      };
      project.children.push(child);
      return run;
    },

    /**
     * `fgos run --unit <file>` as a real process, the door a person uses, in a project whose one executor has
     * a confined headless invocation and a confined herdr-spawn one: with herdr present bind() picks the pane.
     */
    startFgosRun({ unit = {}, executorId = 'seat', executorIds = [executorId], worktree = null, caseRef = null, herdrConfinement = { backend: 'bwrap' } } = {}) {
      const configDir = path.join(repoDir, '.fgos');
      fs.mkdirSync(configDir, { recursive: true });
      const executor = project.executor({ commandName: 'claude', confinement: herdrConfinement });
      writeProjectConfig(repoDir, {
        runner: {
          defaultExecutor: executorIds[0],
          defaults: { tier: 'standard' }, patterns: { seatBinding: { schema: 1 } },
          timeoutMs: 60_000,
          executors: Object.fromEntries(executorIds.map((id) => [id, {
            kind: 'agent',
            allowCrossProvider: true,
            providerModel: id,
            invocations: [
              { id: `${id}-cli`, via: 'cli', adapter: 'cli-spawn', confinement: { backend: 'bwrap' }, command: executor.command, args: ['{prompt}'] },
              { id: `${id}-herdr`, via: 'cli', adapter: 'herdr-spawn', confinement: herdrConfinement, command: executor.command, args: ['{prompt}'], env: executor.env, interactiveMode: executor.interactiveMode, credentialStore: { use: 'agent', homeEnv: 'HOME' } },
            ],
          }])),
          modelPolicies: Object.fromEntries(executorIds.map((id) => [id, { standard: 'sonnet' }])),
          // The walk after a limit follows the families listed here: each executor is its own family.
          tierFallback: Object.fromEntries(['nano', 'mini', 'standard', 'advanced', 'flagship', 'frontier'].map((tier) => [tier, executorIds])),
          // A bare executor id leaves the transport to bind(): a named invocation is a hard pin and herdr never replaces it.
          capabilities: { 'docs:write': capabilityServedBy(executorIds, 'docs:write') },
        },
      });
      const unitFile = path.join(repoDir, 'unit.json');
      fs.writeFileSync(unitFile, JSON.stringify({ id: 'u-1', objective: 'Inspect the docs', capability: 'docs:write', writes: [], ...unit }));
      const call = fgosProcess(['run', '--unit', unitFile, '--dir', repoDir, ...(worktree ? ['--worktree', worktree] : []), ...(caseRef ? ['--case', caseRef.caseId, '--activity', caseRef.activity] : [])], { ...project.env(), HERDR_ENV: '1' });
      const child = spawn(call.command, call.args, { cwd: repoDir, env: call.env, stdio: ['ignore', 'pipe', 'pipe'] });
      let stdout = '';
      let stderr = '';
      child.stdout.on('data', (chunk) => { stdout += chunk; });
      child.stderr.on('data', (chunk) => { stderr += chunk; });
      project.children.push(child);
      return { child, exited: new Promise((resolve) => child.on('exit', (code, signal) => resolve({ code, signal }))), output: () => ({ stdout, stderr }) };
    },

    // --- the fake herdr ---------------------------------------------------------------------------
    calls() { return readLines(path.join(herdrDir, 'calls.log')).map((l) => l.replace(/\t+$/, '').replaceAll('\t', ' ')); },
    callsStarting(prefix) { return project.calls().filter((c) => c.startsWith(prefix)); },
    paneRuns() { return project.callsStarting('pane run').filter((c) => !c.includes("printf '%s%s\\n' fgos-ok-")); },
    sent() { return readLines(path.join(herdrDir, 'sent.jsonl')).map((l) => JSON.parse(l)); },
    setVerdict(kind) { fs.writeFileSync(path.join(herdrDir, 'explain.json'), JSON.stringify(VERDICTS[kind])); },
    setFlag(flag, on = true) { const file = path.join(herdrDir, flag); if (on) fs.writeFileSync(file, ''); else fs.rmSync(file, { force: true }); },
    setScreen(text) { fs.writeFileSync(path.join(herdrDir, 'screen.txt'), text); },

    // --- the agent --------------------------------------------------------------------------------
    /** What the agent wrote: next to the test's own files, or in its private home when it is confined. */
    agentNote(name) {
      const own = path.join(agentDir, name);
      // An unconfined agent writes next to the test; the confinement homes on this machine belong to whatever else runs at the same time.
      if (fs.existsSync(own) || !confined) return own;
      const root = path.join(os.tmpdir(), 'fgos-confinement');
      // Only a home whose agent ran in this project's repository is this test's: another confined test can run at the same time.
      const ours = (home) => {
        try { return path.resolve(readJson(path.join(home, 'agent-env.json')).cwd).startsWith(repoDir); } catch { return false; }
      };
      let homes = [];
      try { homes = fs.readdirSync(root).map((d) => path.join(root, d, 'home')).filter(ours); } catch { /* none */ }
      const files = homes.map((home) => path.join(home, name)).filter((f) => fs.existsSync(f));
      return files.sort((a, b) => fs.statSync(b).mtimeMs - fs.statSync(a).mtimeMs)[0] ?? own;
    },
    agentStarts() { return readLines(project.agentNote('agent-starts.txt')).map(Number); },
    agentEnv() { return readJson(project.agentNote('agent-env.json')); },
    letAgentExit() { fs.writeFileSync(path.join(agentDir, 'exit-now'), ''); },

    // --- the attempt ------------------------------------------------------------------------------
    attemptDirs() {
      const root = path.join(repoDir, '.fgos', 'assignments');
      const found = [];
      const walk = (dir) => {
        let entries;
        try { entries = fs.readdirSync(dir, { withFileTypes: true }); } catch { return; }
        for (const entry of entries) {
          if (!entry.isDirectory()) continue;
          const child = path.join(dir, entry.name);
          // An attempt directory is `runs/NN`; admission builds it under a staging name first.
          if (path.basename(dir) === 'runs') { if (/^\d{2}$/.test(entry.name)) found.push(child); } else walk(child);
        }
      };
      walk(root);
      return found.sort();
    },
    attemptDir() { return project.attemptDirs()[0] ?? null; },
    /** Wait until the supervisor has delivered the brief at the pane: one prompt-door send (codex), or the
     * typed text and the submit key (the other CLIs). */
    async waitBriefTyped() {
      await waitUntil(() => project.sent()[0]?.kind === 'prompt' || project.sent().length >= 2, { what: 'the brief typed at the pane' });
      return project.sent()[0].text;
    },
    /** The agent shows the brief taken: the protocol reads `working`, so the supervisor confirms delivery. */
    briefTaken() { project.setVerdict('working'); },
    /** Play the agent's work: what it wrote and the result claim the brief named. */
    writeResult(briefText, { status = 'done', summary = 'terminal mode test finished.' } = {}) {
      const resultPath = /(\S*outbox\/result-1\.json)/.exec(briefText)?.[1];
      if (!resultPath) throw new Error(`the brief names no result path:\n${briefText}`);
      fs.mkdirSync(path.dirname(resultPath), { recursive: true });
      // The unit is read-only: its evidence is the report beside the claim, never a change in the repository.
      fs.writeFileSync(path.join(path.dirname(resultPath), 'report-1.md'), 'The terminal mode test ran and finished.\n');
      fs.writeFileSync(`${resultPath}.tmp`, JSON.stringify({ status, summary }));
      fs.renameSync(`${resultPath}.tmp`, resultPath);
      return resultPath;
    },

    stop() {
      for (const child of project.children) { try { child.kill('SIGKILL'); } catch { /* gone */ } }
      try {
        const pid = Number(fs.readFileSync(path.join(herdrDir, 'script.pid'), 'utf8'));
        if (pid > 0) process.kill(pid, 'SIGKILL');
      } catch { /* no pane was ever started */ }
      for (const pid of project.agentStarts()) { try { process.kill(pid, 'SIGKILL'); } catch { /* gone */ } }
      server.close();
      // FGOS_KEEP_TEST_FIXTURES=1 keeps the project for a look at what a failed run left.
      if (process.env.FGOS_KEEP_TEST_FIXTURES) process.stderr.write(`kept terminal test project: ${scratch} (${outside})\n`);
      else fs.rmSync(scratch, { recursive: true, force: true });
    },
  };
  project.setVerdict('idle');
  return project;
}

export const hostBinUsable = () => Boolean(process.env.FGOS_HOST_BIN) && fs.existsSync(process.env.FGOS_HOST_BIN);
export const noHost = !hostBinUsable() && 'FGOS_HOST_BIN must name a host binary built from this checkout';
export const tmpRoot = os.tmpdir();
