// The one wiring proof of `fgos session rotate` in the payload, the only session sub-verb still served here (phase 1g
// of plan 261124-1026 moves it to the host): the arm parses the verb, refuses a malformed call with the documented
// exit code and hands a valid one to rotateHead without logic of its own. Every other session sub-verb is the host's:
// its wiring proof is apps/fgos/tests/head_session.rs. What rotating a head does is proven in
// test/session-rotation/rotate.test.mjs.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { initGitCwd, run, tmpCwd } from './helpers/fgos-cli-harness.mjs';

const EXIT_VALIDATION = 4;
const EXIT_PRECONDITION = 2;
const unconfined = { FGOS_CONFINED: '', FGOS_HEAD_REQUEST_SOCKET: '' };

function project() {
  const cwd = tmpCwd();
  initGitCwd(cwd);
  return cwd;
}

test('a session rotate call without a persona or --name, or with a malformed one, is refused as validation naming the cause', () => {
  const cwd = project();
  const cases = [
    [['session', 'rotate', '--name', 'miu'], /persona/],
    [['session', 'rotate', 'secretary'], /--name/],
    [['session', 'rotate', 'Bad_Persona', '--name', 'miu'], /bad-persona/],
    [['session', 'rotate', 'secretary', '--name', 'miu', '--reason', 'nope'], /bad-reason/],
    [['session', 'bogus', 'secretary', '--name', 'miu'], /sub-verb/],
  ];
  for (const [args, message] of cases) {
    const result = run(cwd, args, unconfined);
    assert.equal(result.status, EXIT_VALIDATION, `${args.join(' ')}: ${result.stderr}`);
    assert.match(result.stderr, message);
  }
});

test('a confined caller without a request socket is refused as precondition by session rotate, rotating nothing', () => {
  const result = run(project(), ['session', 'rotate', 'secretary', '--name', 'miu'], { FGOS_CONFINED: '1', FGOS_HEAD_REQUEST_SOCKET: '' });
  assert.equal(result.status, EXIT_PRECONDITION, result.stderr);
  assert.match(result.stderr, /no-request-socket/);
});
