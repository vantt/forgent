// A real owner caller and a real agent caller of a host verb, with no test seam: the doors that only the owner may
// pass (a human gate grant, an owner answer) tell the two apart by process ancestry, and the test runner itself may run
// under an agent CLI. Mirrors `recover_as_owner` and `recover_under_agent` of apps/fgos/tests/git_recover_confirm_dead.rs.
//
// - `runAsOwner`: the command runs from a shell that exits at once, so it is re-parented away from this process's
//   ancestors and no agent CLI is among its own.
// - `runUnderAgent`: the command runs as the child of a copy of /bin/sh named `claude`, which the kernel names as such.

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';

import { readCaseProjection } from '../../src/workflow/case-projection.mjs';
import { stepSubjectDigest } from '../../src/workflow/ref-digests.mjs';
import { workflowStepSubject } from '../../src/workflow/case-admission.mjs';
import { answerWorkflow } from '../../src/workflow/case-verbs.mjs';

const OWNER_WAIT_MS = 60_000;
const sleep = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);

function hostBin() {
  const bin = process.env.FGOS_HOST_BIN;
  if (!bin) throw new Error('owner-and-agent-callers: FGOS_HOST_BIN is not set; run through scripts/run-tests.mjs');
  return bin;
}

/**
 * Runs `argv` (program first) as the owner: from an orphaned background subshell. Synchronous.
 *
 * @param {string[]} argv
 * @param {{ cwd?: string, input?: string, env?: object }} [options]
 * @returns {{ status: number, stdout: string, stderr: string }}
 */
export function runAsOwner(argv, { cwd = process.cwd(), input = '', env = process.env } = {}) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-owner-call-'));
  const files = { IN: path.join(dir, 'in'), OUT: path.join(dir, 'out'), ERR: path.join(dir, 'err'), RC: path.join(dir, 'rc') };
  fs.writeFileSync(files.IN, input);
  const script = '( sleep 0.5; "$@" < "$IN" > "$OUT" 2> "$ERR"; echo $? > "$RC.tmp"; mv "$RC.tmp" "$RC" ) < /dev/null > /dev/null 2>&1 &';
  const shell = spawnSync('sh', ['-c', script, 'sh', ...argv], { cwd, env: { ...env, ...files }, stdio: 'ignore' });
  if (shell.status !== 0) throw new Error(`owner-and-agent-callers: the owner's shell failed (${shell.status ?? shell.signal})`);
  const until = Date.now() + OWNER_WAIT_MS;
  while (!fs.existsSync(files.RC)) {
    if (Date.now() > until) throw new Error(`owner-and-agent-callers: the owner's call never finished: ${argv.join(' ')}`);
    sleep(100);
  }
  const answer = {
    status: Number(fs.readFileSync(files.RC, 'utf8').trim()),
    stdout: fs.readFileSync(files.OUT, 'utf8'),
    stderr: fs.readFileSync(files.ERR, 'utf8'),
  };
  fs.rmSync(dir, { recursive: true, force: true });
  return answer;
}

/**
 * Runs `argv` (program first) under a process the kernel names `claude`. Synchronous.
 *
 * @param {string[]} argv
 * @param {{ cwd?: string, input?: string, env?: object }} [options]
 * @returns {{ status: number, stdout: string, stderr: string }}
 */
export function runUnderAgent(argv, { cwd = process.cwd(), input = '', env = process.env } = {}) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-agent-call-'));
  const agent = path.join(dir, 'claude');
  fs.copyFileSync(fs.realpathSync('/bin/sh'), agent);
  fs.chmodSync(agent, 0o755);
  const out = spawnSync(agent, ['-c', '"$@"', 'claude', ...argv], { cwd, env, input, encoding: 'utf8' });
  fs.rmSync(dir, { recursive: true, force: true });
  return { status: out.status ?? -1, stdout: out.stdout ?? '', stderr: out.stderr ?? '' };
}

/** `fgos gate <args> --json --dir <root>` through the host, by `run` (`runAsOwner` or `runUnderAgent`). */
export function gateVerb(run, root, args, input = '') {
  return run([hostBin(), 'gate', ...args, '--json', '--dir', root], { cwd: root, input });
}

/** A decision question of the human gate door's shape: its first option approves. */
export const GATE_QUESTION = {
  stage: 'planning',
  headline: 'Approve this plan?',
  blocks: 'writing the plan',
  parts: {
    what: 'The engine proposes to write the plan.',
    cause: 'Writing a plan needs a grant.',
    options: [
      { label: 'approve this split', does: 'grants the plan', gain: 'it goes on', harm: 'no second look', cost: 'none', recommended: true },
      { label: 'decline', does: 'keeps it parked', gain: 'nothing written', harm: 'it waits', cost: 'a new round' },
    ],
    recommendation: 'approve this split',
    default: 'Without an answer nothing is written.',
    scope: { allows: 'this plan', forbids: 'any other' },
  },
};

/** `fgos gate ask` about `subject` with `GATE_QUESTION`, as any caller (asking is not owner-only); returns the q- id. */
export function askGate(root, subject, env = process.env) {
  const out = spawnSync(hostBin(), ['gate', 'ask', '--subject', '-', '--input', '-', '--json', '--dir', root], {
    cwd: root, env, input: JSON.stringify({ subject, input: GATE_QUESTION }), encoding: 'utf8',
  });
  if (out.status !== 0) throw new Error(`gate ask was refused (${out.status}): ${out.stderr}`);
  return JSON.parse(out.stdout).data.askId;
}

/** The door subject of a Workflow gate step, at the digest of what its question shows now. */
export function workflowGateSubject(repoRoot, caseId, stepId) {
  const { state } = readCaseProjection(repoRoot, caseId);
  return workflowStepSubject(caseId, stepId, stepSubjectDigest({ state, workflow: state.workflow, stepId, mainRoot: repoRoot }));
}

/**
 * The owner grants `subject` through the human gate door of the project at `root`, as `fgos gate grant` does from the
 * owner's terminal. Returns the grant's q- id; throws with the door's answer when it refuses.
 */
export function grantAsOwner(root, subject) {
  const answer = gateVerb(runAsOwner, root, ['grant', '--subject', '-'], JSON.stringify(subject));
  if (answer.status !== 0) throw new Error(`the owner's gate grant was refused (${answer.status}): ${answer.stderr}${answer.stdout}`);
  return JSON.parse(answer.stdout).data.askId;
}

/** The owner grants a parked Workflow gate through the human gate door, as `fgos workflow answer --approve` does. */
export function grantWorkflowGateAsOwner(repoRoot, caseId, stepId) {
  return grantAsOwner(repoRoot, workflowGateSubject(repoRoot, caseId, stepId));
}

/**
 * `answerWorkflow` after the owner granted an approval through the door: the answer verb then records the round
 * under the owner's grant, whoever runs it (this test process may itself run under an agent CLI). A clarification
 * (no `approved`) asks the door nothing.
 */
export function answerWorkflowAsOwner(workflowRunId, params) {
  if (params.approved === true) grantWorkflowGateAsOwner(params.repoRoot ?? params.cwd, workflowRunId, params.stepId);
  return answerWorkflow(workflowRunId, params);
}
