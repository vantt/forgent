import './process-tmp-root.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { KNOWN_MACOS_GAPS, MACOS_GAPS, macosGap } from './macos-gaps.mjs';

test('macosGap returns a reason naming the cause and backlog row on darwin', () => {
  assert.equal(Object.isFrozen(MACOS_GAPS), true);
  assert.equal(Object.isFrozen(KNOWN_MACOS_GAPS), true);
  // A known gap with no entry is lifted (the git WAL landed); only open entries carry a reason.
  for (const name of Object.keys(MACOS_GAPS)) {
    assert.ok(KNOWN_MACOS_GAPS.includes(name), `${name} is a known gap`);
    const entry = MACOS_GAPS[name];
    assert.equal(Object.isFrozen(entry), true);
    const reason = macosGap(name, { platform: 'darwin' });
    assert.equal(typeof reason, 'string');
    assert.ok(reason.includes(entry.refusal), `${name} reason includes refusal`);
    assert.ok(reason.includes(entry.row), `${name} reason includes row id`);
  }
  assert.equal(macosGap('git-wal', { platform: 'darwin' }), false);
  const combined = macosGap('lock-driver', 'event-store', { platform: 'darwin' });
  assert.ok(combined.includes('holders are not listable on macOS'));
  assert.ok(combined.includes('p-ciwn2xwl4i'));
  assert.ok(combined.includes('event-store-unsupported-platform'));
  assert.ok(combined.includes('p-udfc3pk6f2'));
});

test('macosGap returns false off macOS', () => {
  for (const platform of ['linux', 'win32']) {
    for (const name of KNOWN_MACOS_GAPS) {
      assert.equal(macosGap(name, { platform }), false);
    }
    assert.equal(macosGap('git-wal', 'event-store', { platform }), false);
  }
});

test('macosGap throws on an unknown gap name even off macOS', () => {
  assert.throws(() => macosGap('no-such-gap', { platform: 'linux' }), /Unknown macOS gap/);
  assert.throws(() => macosGap('git-wal', 'typo', { platform: 'darwin' }), /Unknown macOS gap/);
  assert.throws(() => macosGap(), /at least one gap name/);
});

test('macosGap returns false on darwin when a known gap entry is removed', () => {
  const withoutGitWal = { ...MACOS_GAPS };
  delete withoutGitWal['git-wal'];
  assert.equal(macosGap('git-wal', { platform: 'darwin', gaps: withoutGitWal }), false);
  const partial = macosGap('git-wal', 'event-store', { platform: 'darwin', gaps: withoutGitWal });
  assert.equal(typeof partial, 'string');
  assert.ok(!partial.includes('p-l3hszu75mw'));
  assert.ok(partial.includes('p-udfc3pk6f2'));
});
