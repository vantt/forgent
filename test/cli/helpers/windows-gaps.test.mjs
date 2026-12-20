import '../../helpers/process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { KNOWN_WINDOWS_GAPS, WINDOWS_GAPS, windowsGap } from './windows-gaps.mjs';

test('windowsGap names the cause and the backlog row of every open gap on win32 and is false elsewhere', () => {
  for (const name of Object.keys(WINDOWS_GAPS)) {
    assert.ok(KNOWN_WINDOWS_GAPS.includes(name), `${name} is a known gap`);
    const reason = windowsGap(name, { platform: 'win32' });
    assert.ok(reason.includes(WINDOWS_GAPS[name].refusal) && reason.includes(WINDOWS_GAPS[name].row), reason);
    for (const platform of ['linux', 'darwin']) assert.equal(windowsGap(name, { platform }), false);
  }
  assert.equal(windowsGap('confinement', { platform: 'win32', gaps: {} }), false, 'a gap with no entry is lifted');
});

test('windowsGap refuses an unknown gap name and an empty call, even off Windows', () => {
  assert.throws(() => windowsGap('no-such-gap', { platform: 'linux' }), /Unknown Windows gap/);
  assert.throws(() => windowsGap(), /at least one gap name/);
});
