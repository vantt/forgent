// test/workflow/case-start.test.mjs — how the case start reads the frame it is given: the --frame text and the narrowing of the guide defaults
// (moved here from propose-frame.test.mjs when `workflow propose` went native, phase 3f; the case start is still Node until 3j)

import '../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { resolveFrame, parseFrameFlag } from '../../src/workflow/case-start.mjs';

test('a frame the proposal returns is accepted by the case start as a narrowing of the guide defaults', () => {
  // What `workflow propose` sizes for three high-rigor code slices (packages/workflow/contracts/propose/propose.v1.json).
  const frame = { dispatches: 12, mutatingDispatches: 7, seatLaunchesPerDispatch: 12, fallbackPerSeat: 2, deviationsBeforeAsk: 2, rigorFloor: 'high' };
  const guide = {
    id: 'coding/feature',
    frameDefaults: {
      dispatches: 'set-at-approval', mutatingDispatches: 'set-at-approval', seatLaunchesPerDispatch: 'set-at-approval',
      fallbackPerSeat: 2, deviationsBeforeAsk: 2, rigorFloor: 'set-at-approval',
    },
  };
  const flags = Object.fromEntries(Object.entries(frame).map(([k, v]) => [k, typeof v === 'number' ? String(v) : v]));
  assert.deepEqual(resolveFrame(guide, flags), frame);
});

test('the --frame text is key=value pairs split on "," with each side trimmed, a value may hold "="', () => {
  assert.deepEqual(parseFrameFlag('dispatches=3'), { dispatches: '3' });
  assert.deepEqual(parseFrameFlag(' dispatches = 3 , rigorFloor=high '), { dispatches: '3', rigorFloor: 'high' });
  assert.deepEqual(parseFrameFlag('note=a=b'), { note: 'a=b' });
  assert.deepEqual(parseFrameFlag('rigorFloor='), { rigorFloor: '' });
});

test('a --frame pair with no key or no "=" is refused by name', () => {
  for (const text of ['=3', 'dispatches', 'dispatches=3,', ',', ' =3']) {
    assert.throws(() => parseFrameFlag(text), /--frame takes key=value pairs/, JSON.stringify(text));
  }
});

test('the case start narrows the guide defaults from the --frame text exactly as from the parsed pairs', () => {
  const guide = { id: 'g', frameDefaults: { dispatches: 5, mutatingDispatches: 2, fallbackPerSeat: 2, deviationsBeforeAsk: 1, rigorFloor: 'standard' } };
  assert.deepEqual(resolveFrame(guide, 'dispatches=3,rigorFloor=high'), resolveFrame(guide, { dispatches: '3', rigorFloor: 'high' }));
  assert.equal(resolveFrame(guide, 'dispatches=3,rigorFloor=high').dispatches, 3);
  assert.throws(() => resolveFrame(guide, 'dispatches=9'), /widens the guide's default 5/);
});
