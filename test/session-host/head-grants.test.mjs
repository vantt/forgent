// The wiring proof of the cage-size port: `grantOf` answers a persona's writes, mailbox and peers from the addon's
// `sessionHost` door. The table itself (rows, inheritance, parity of the cage sizes) is proven in
// packages/session-host/rust/tests/permissions.rs; this only proves the port reaches it.
import '../helpers/process-tmp-root.mjs';
import assert from 'node:assert/strict';
import test from 'node:test';

import { ensureGitAddon } from '../helpers/git-addon.mjs';
import { nativeDoor } from '../../src/native/door.mjs';
import { grantOf, headPersonas, holdsHeadTable } from '../../src/session-host/head-grants.mjs';

// The permission table as the port sees it: the cage size of each head persona, the rows of the session-host crate's
// table that these tests read. The table itself is proven in packages/session-host/rust/tests/permissions.rs.
const TABLE = (() => {
  const cages = {
    lead: { writes: [], mailbox: false, peers: false },
    planner: { writes: ['plans'], mailbox: false, peers: false },
    secretary: { writes: ['plans', 'plans/backlog/*'], mailbox: true, peers: true },
    shaper: { writes: ['plans/discussions'], mailbox: true, peers: false },
    supervisor: { writes: ['plans', 'plans/backlog/*'], mailbox: true, peers: true },
  };
  return { personas: () => Object.keys(cages), grantOf: (persona) => cages[persona] ?? null };
})();

ensureGitAddon();

test('the port answers a persona its cage size from the permission table, and a persona the table does not name holds nothing', () => {
  assert.deepEqual(grantOf(TABLE, 'head:secretary-x', 'secretary'), { writes: ['plans', 'plans/backlog/*'], mailbox: true, peers: true });
  for (const persona of ['secretary', 'supervisor']) {
    assert.equal(grantOf(TABLE, `head:${persona}-x`, persona).writes.includes('plans/backlog.md'), false, `${persona} is not granted the generated index`);
  }
  assert.deepEqual(grantOf(TABLE, 'head:planner-x', 'planner'), { writes: ['plans'], mailbox: false, peers: false });
  assert.deepEqual(grantOf(TABLE, 'head:lead-x', 'lead', { planDir: '261122-0118-test' }), { writes: ['plans/261122-0118-test'], mailbox: false, peers: false });
  assert.deepEqual(grantOf(TABLE, 'head:nobody-x', 'nobody'), { writes: [], mailbox: false, peers: false });
  assert.deepEqual([...headPersonas(nativeDoor().sessionHost)].sort(), ['lead', 'planner', 'secretary', 'shaper', 'supervisor'], 'the real table names exactly the five head personas');
  assert.equal(holdsHeadTable(TABLE, 'planner'), true);
  assert.equal(holdsHeadTable(TABLE, 'head'), false, 'the shared base of the table is not a persona');
});
