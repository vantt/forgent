import '../helpers/process-tmp-root.mjs';
import { initializeWorkRepository } from '../helpers/work-store-release.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import {
  foldKnowledgeEvents,
  assertActiveDocCardinality,
  resolveDocId,
  KnowledgeValidationError,
} from '../../src/state/knowledge-registry.mjs';
import {
  initStore,
  registerTopicStore,
  registerDocStore,
  promoteDocStore,
  demoteDocStore,
  reserveDocStore,
  renameTopicStore,
  splitTopicStore,
  mergeTopicStore,
  retireTopicStore,
  markDocRenderedStore,
  supersedeDocStore,
  retireDocStore,
  attestDocStore,
  handoffCaptureStore,
  appendKnowledgeEvent,
  moveDocPathStore,
  addWork,
  rebuild,
} from '../../src/state/store.mjs';

test('foldKnowledgeEvents - basic topic and doc fold', () => {
  const events = [
    {
      type: 'topic.register',
      ts: 1000,
      payload: { topicId: 't1', purposeSlug: 'worktree-reclaim', purposeTitle: 'Worktree Reclaim' },
    },
    {
      type: 'doc.register',
      ts: 1001,
      payload: { topicId: 't1', role: 'guide', currentPath: 'docs/worktree-reclaim/guide.md', docLifecycle: 'active' },
    },
  ];

  const view = foldKnowledgeEvents(events);
  assert.equal(view.topics.t1.purposeSlug, 'worktree-reclaim');
  assert.equal(view.topics.t1.status, 'active');
  assert.equal(view.docs['t1:guide'].docLifecycle, 'active');
  assert.equal(view.docs['t1:guide'].currentPath, 'docs/worktree-reclaim/guide.md');
});

test('activeDoc(topicId, role) <= 1 - second active doc throws', () => {
  const events = [
    {
      type: 'topic.register',
      ts: 1000,
      payload: { topicId: 't1', purposeSlug: 'worktree-reclaim' },
    },
    {
      type: 'doc.register',
      ts: 1001,
      payload: { docId: 'd1', topicId: 't1', role: 'guide', currentPath: 'docs/worktree-reclaim/guide1.md', docLifecycle: 'active' },
    },
  ];

  const view = foldKnowledgeEvents(events);
  assert.throws(() => {
    foldKnowledgeEvents([
      ...events,
      {
        type: 'doc.register',
        ts: 1002,
        payload: { docId: 'd2', topicId: 't1', role: 'guide', currentPath: 'docs/worktree-reclaim/guide2.md', docLifecycle: 'active' },
      },
    ]);
  }, KnowledgeValidationError);
});

test('topic.split keeps lineage and source capture ids', () => {
  const events = [
    {
      type: 'topic.register',
      ts: 1000,
      payload: { topicId: 't1', purposeSlug: 'worktree-all', entities: ['e1', 'e2'] },
    },
    {
      type: 'doc.register',
      ts: 1001,
      payload: {
        docId: 'd1',
        topicId: 't1',
        role: 'guide',
        currentPath: 'docs/worktree-all/guide.md',
        docLifecycle: 'active',
        sourceCaptureIds: ['cap1', 'cap2'],
      },
    },
    {
      type: 'topic.split',
      ts: 1002,
      payload: {
        topicId: 't1',
        newTopics: [
          { topicId: 't2', purposeSlug: 'worktree-reclaim', rolesToMove: ['guide'] },
          { topicId: 't3', purposeSlug: 'worktree-cleanup' },
        ],
      },
    },
  ];

  const view = foldKnowledgeEvents(events);
  assert.equal(view.topics.t1.status, 'retired');
  assert.equal(view.topics.t2.status, 'active');
  assert.equal(view.topics.t2.lineage.splitFrom, 't1');
  assert.equal(view.docs.d1.topicId, 't2');
  assert.deepEqual(view.docs.d1.sourceCaptureIds, ['cap1', 'cap2']);
});

test('doc.promote from reserved is rejected', () => {
  const events = [
    {
      type: 'topic.register',
      ts: 1000,
      payload: { topicId: 't1', purposeSlug: 'test-topic' },
    },
    {
      type: 'doc.reserve',
      ts: 1001,
      payload: { topicId: 't1', role: 'concept', currentPath: 'docs/test/concept.md' },
    },
  ];

  assert.throws(() => {
    foldKnowledgeEvents([
      ...events,
      {
        type: 'doc.promote',
        ts: 1002,
        payload: { topicId: 't1', role: 'concept' },
      },
    ]);
  }, KnowledgeValidationError);
});

test('docLifecycle rejects draft', () => {
  assert.throws(() => {
    foldKnowledgeEvents([
      {
        type: 'doc.register',
        ts: 1000,
        payload: { topicId: 't1', role: 'guide', currentPath: 'docs/test/guide.md', docLifecycle: 'draft' },
      },
    ]);
  }, KnowledgeValidationError);
});

test('concurrent registerDocStore enforces lock serialization', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'concurrent-test' });

    // Attempt two active registrations for same (topicId, role)
    registerDocStore(tmpDir, {
      docId: 'd1',
      topicId: 't1',
      role: 'guide',
      currentPath: 'docs/test/guide1.md',
      docLifecycle: 'active',
    });

    assert.throws(() => {
      registerDocStore(tmpDir, {
        docId: 'd2',
        topicId: 't1',
        role: 'guide',
        currentPath: 'docs/test/guide2.md',
        docLifecycle: 'active',
      });
    }, KnowledgeValidationError);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('doc slot cardinality - a second non-retired/non-superseded doc for the same (topicId, role) is refused even below active', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'slot-test' });

    reserveDocStore(tmpDir, { topicId: 't1', role: 'guide', currentPath: 'docs/test/guide1.md', docId: 'd1' });

    // Different docId, same (topicId, role), both still 'reserved'/'provisional' -- neither
    // is 'active' so assertActiveDocCardinality alone would miss this.
    assert.throws(() => {
      registerDocStore(tmpDir, {
        docId: 'd2',
        topicId: 't1',
        role: 'guide',
        currentPath: 'docs/test/guide2.md',
        docLifecycle: 'provisional',
      });
    }, /already occupied/);

    assert.throws(() => {
      reserveDocStore(tmpDir, { topicId: 't1', role: 'guide', currentPath: 'docs/test/guide3.md', docId: 'd3' });
    }, /already occupied/);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('doc.reserve is create-only - reserving an existing docId again is refused', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'reserve-test' });
    reserveDocStore(tmpDir, { topicId: 't1', role: 'guide', currentPath: 'docs/test/guide.md', docId: 'd1' });

    assert.throws(() => {
      reserveDocStore(tmpDir, { topicId: 't1', role: 'guide', currentPath: 'docs/test/guide.md', docId: 'd1' });
    }, /create-only/);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('topic.register is create-only - re-registering an existing topicId is refused and does not wipe lineage', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'topic-test' });

    assert.throws(() => {
      registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'topic-test-overwritten' });
    }, /create-only/);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('topic.merge refuses a role collision atomically -- nothing mutates when it throws', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 'target', purposeSlug: 'target-topic' });
    registerTopicStore(tmpDir, { topicId: 'source', purposeSlug: 'source-topic' });
    registerDocStore(tmpDir, { docId: 'dt', topicId: 'target', role: 'guide', currentPath: 'docs/t/guide.md', docLifecycle: 'active' });
    registerDocStore(tmpDir, { docId: 'ds', topicId: 'source', role: 'guide', currentPath: 'docs/s/guide.md', docLifecycle: 'active' });

    assert.throws(() => {
      mergeTopicStore(tmpDir, { sourceTopicIds: ['source'], targetTopicId: 'target' });
    }, /would have two live docs/);

    // Merge must fail whole -- neither topic's status nor either doc's topicId moved.
    const view = rebuild(tmpDir);
    assert.equal(view.topics.source.status, 'active');
    assert.equal(view.topics.target.lineage, null);
    assert.equal(view.docs.dt.topicId, 'target');
    assert.equal(view.docs.ds.topicId, 'source');
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('topic.merge succeeds when the colliding source doc is already superseded', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 'target', purposeSlug: 'target-topic' });
    registerTopicStore(tmpDir, { topicId: 'source', purposeSlug: 'source-topic' });
    registerDocStore(tmpDir, { docId: 'dt', topicId: 'target', role: 'guide', currentPath: 'docs/t/guide.md', docLifecycle: 'active' });
    registerDocStore(tmpDir, { docId: 'ds', topicId: 'source', role: 'guide', currentPath: 'docs/s/guide.md', docLifecycle: 'superseded' });

    mergeTopicStore(tmpDir, { sourceTopicIds: ['source'], targetTopicId: 'target' });

    const view = rebuild(tmpDir);
    assert.equal(view.topics.source.status, 'retired');
    assert.equal(view.docs.ds.topicId, 'target');
    assert.equal(view.docs.dt.docLifecycle, 'active');
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('a retired topic refuses new doc writes (reserve, register, mark-rendered, promote)', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'dead-topic' });
    reserveDocStore(tmpDir, { topicId: 't1', role: 'pitfall', currentPath: 'docs/t1/pitfall.md', docId: 'd-pitfall' });
    retireTopicStore(tmpDir, { topicId: 't1' });

    assert.throws(() => {
      reserveDocStore(tmpDir, { topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md', docId: 'd-guide' });
    }, /is retired/);

    assert.throws(() => {
      registerDocStore(tmpDir, { topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md', docId: 'd-guide2', docLifecycle: 'provisional' });
    }, /is retired/);

    assert.throws(() => {
      markDocRenderedStore(tmpDir, { docId: 'd-pitfall' });
    }, /is retired/);

    assert.throws(() => {
      promoteDocStore(tmpDir, { docId: 'd-pitfall' });
    }, /is retired/);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('resolveDocId finds a doc by (topicId, role) after topic.split moved its topicId without renaming its docId', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'worktree-all' });
    // Default docId, derived from the OLD topicId -- this is the common case
    // (no explicit --doc-id), and exactly what a split leaves stale.
    reserveDocStore(tmpDir, { topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md' });
    splitTopicStore(tmpDir, {
      topicId: 't1',
      newTopics: [
        { topicId: 't2', purposeSlug: 'worktree-reclaim', rolesToMove: ['guide'] },
        { topicId: 't3', purposeSlug: 'worktree-cleanup' },
      ],
    });

    const view = rebuild(tmpDir);
    assert.equal(view.docs['t1:guide'].topicId, 't2', 'docId stays stable even though topicId moved');

    const found = resolveDocId(view, { topicId: 't2', role: 'guide' });
    assert.equal(found, 't1:guide');

    // The stale reconstruction a naive caller would build no longer resolves.
    assert.equal(view.docs['t2:guide'], undefined);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('framework/mode/role vocabulary - unknown framework, unknown mode, and role-vs-mode collisions are refused', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'vocab-test' });

    assert.throws(() => {
      reserveDocStore(tmpDir, { topicId: 't1', role: 'guide', currentPath: 'docs/t1/a.md', framework: 'not-a-real-framework' });
    }, /Invalid framework/);

    assert.throws(() => {
      reserveDocStore(tmpDir, { topicId: 't1', role: 'guide', currentPath: 'docs/t1/b.md', mode: 'not-a-real-mode' });
    }, /Invalid mode/);

    // Rule 1 (docs/platform/proposals/knowledge-registry-redesign.md §7.2): a role
    // name must not equal a framework mode name.
    assert.throws(() => {
      reserveDocStore(tmpDir, { topicId: 't1', role: 'reference', currentPath: 'docs/t1/c.md' });
    }, /must not equal a Diataxis mode name/);

    // A real role, real mode, real framework -- must still succeed.
    reserveDocStore(tmpDir, { topicId: 't1', role: 'pitfall', currentPath: 'docs/t1/d.md', mode: 'explanation' });
    const view = rebuild(tmpDir);
    assert.equal(view.docs['t1:pitfall'].mode, 'explanation');
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('topic.split refuses a self-referencing successor, a duplicate successor id, and an existing topicId -- atomically', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'source-topic' });
    registerTopicStore(tmpDir, { topicId: 'existing-active', purposeSlug: 'already-here' });

    // Successor id equal to the source.
    assert.throws(() => {
      splitTopicStore(tmpDir, {
        topicId: 't1',
        newTopics: [{ topicId: 't1', purposeSlug: 'self' }, { topicId: 't2', purposeSlug: 'other' }],
      });
    }, /cannot equal the source topicId/);

    // Duplicate successor id within the same split call.
    assert.throws(() => {
      splitTopicStore(tmpDir, {
        topicId: 't1',
        newTopics: [{ topicId: 't2', purposeSlug: 'a' }, { topicId: 't2', purposeSlug: 'b' }],
      });
    }, /listed more than once/);

    // Successor id that already names an existing (active) topic.
    assert.throws(() => {
      splitTopicStore(tmpDir, {
        topicId: 't1',
        newTopics: [{ topicId: 'existing-active', purposeSlug: 'clobber' }, { topicId: 't3', purposeSlug: 'other' }],
      });
    }, /already exists/);

    // A single-successor split is a rename, not a split.
    assert.throws(() => {
      splitTopicStore(tmpDir, { topicId: 't1', newTopics: [{ topicId: 't2', purposeSlug: 'only-one' }] });
    }, /at least 2 successor/);

    // None of the above mutated anything -- source is still active, no
    // successor topics or docs exist.
    const view = rebuild(tmpDir);
    assert.equal(view.topics.t1.status, 'active');
    assert.equal(view.topics['existing-active'].purposeSlug, 'already-here');
    assert.equal(view.topics.t2, undefined);
    assert.equal(view.topics.t3, undefined);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('topic.merge refuses a self-merge, a missing source, and a duplicate source -- atomically', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 'target', purposeSlug: 'target-topic' });
    registerTopicStore(tmpDir, { topicId: 'source', purposeSlug: 'source-topic' });

    // Source equal to target: would retire the target (srcTopic === targetTopic).
    assert.throws(() => {
      mergeTopicStore(tmpDir, { sourceTopicIds: ['target'], targetTopicId: 'target' });
    }, /cannot equal targetTopicId/);

    // Source that doesn't exist at all -- must not silently land in lineage.mergedFrom.
    assert.throws(() => {
      mergeTopicStore(tmpDir, { sourceTopicIds: ['does-not-exist'], targetTopicId: 'target' });
    }, /not found/);

    // Duplicate source in one merge call.
    assert.throws(() => {
      mergeTopicStore(tmpDir, { sourceTopicIds: ['source', 'source'], targetTopicId: 'target' });
    }, /listed more than once/);

    // A retired source is not mergeable.
    retireTopicStore(tmpDir, { topicId: 'source' });
    assert.throws(() => {
      mergeTopicStore(tmpDir, { sourceTopicIds: ['source'], targetTopicId: 'target' });
    }, /must be 'active'/);

    // None of the above mutated the target.
    const view = rebuild(tmpDir);
    assert.equal(view.topics.target.status, 'active');
    assert.equal(view.topics.target.lineage, null);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('doc.register refuses to change an existing docId\'s topicId, role, or currentPath', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 'topic-a', purposeSlug: 'topic-a' });
    registerTopicStore(tmpDir, { topicId: 'topic-b', purposeSlug: 'topic-b' });
    registerDocStore(tmpDir, { docId: 'd', topicId: 'topic-a', role: 'guide', currentPath: 'docs/a/guide.md', docLifecycle: 'active' });

    // Same docId, different topicId AND role -- the exact repro: this must
    // never silently move the doc; topic/role changes go through
    // topic.split/topic.merge, which carry real lineage.
    assert.throws(() => {
      registerDocStore(tmpDir, { docId: 'd', topicId: 'topic-b', role: 'pitfall', currentPath: 'docs/b/pitfall.md', docLifecycle: 'active' });
    }, /register cannot change a doc's identity or path/);

    // Same docId, same topicId/role, only currentPath differs -- path
    // changes go through doc.path-move (which preserves the old path as an
    // alias), never register.
    assert.throws(() => {
      registerDocStore(tmpDir, { docId: 'd', topicId: 'topic-a', role: 'guide', currentPath: 'docs/a/guide-renamed.md', docLifecycle: 'active' });
    }, /register cannot change a doc's identity or path/);

    // Identity-preserving update (lifecycle only) still works.
    registerDocStore(tmpDir, { docId: 'd', topicId: 'topic-a', role: 'guide', currentPath: 'docs/a/guide.md', docLifecycle: 'active' });

    const view = rebuild(tmpDir);
    assert.equal(view.docs.d.topicId, 'topic-a');
    assert.equal(view.docs.d.role, 'guide');
    assert.equal(view.docs.d.currentPath, 'docs/a/guide.md');
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('doc.supersede and doc.retire fail closed (throw) when the doc does not exist, instead of silently no-oping', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);

    assert.throws(() => {
      supersedeDocStore(tmpDir, { docId: 'does-not-exist' });
    }, /doc\.supersede: doc 'does-not-exist' not found/);

    assert.throws(() => {
      retireDocStore(tmpDir, { docId: 'does-not-exist' });
    }, /doc\.retire: doc 'does-not-exist' not found/);

    assert.throws(() => {
      supersedeDocStore(tmpDir, { topicId: 'no-such-topic', role: 'guide' });
    }, /not found/);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('doc.attest rejects a retired doc and a doc under a retired topic -- enforced in the reducer, not only the CLI', () => {
  // docs/platform/proposals/knowledge-registry-redesign.md §14.3: "attestation
  // rejects retired topics and retired documents". The CLI's own
  // resolveDocPath-based pre-check already excludes these, but any caller
  // using the write facade directly (attestDocStore) must be refused here
  // too, or that pre-check is just a CLI-only suggestion.
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'topic-one' });
    registerDocStore(tmpDir, { docId: 'd1', topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md', docLifecycle: 'active' });
    retireDocStore(tmpDir, { docId: 'd1' });

    assert.throws(() => {
      attestDocStore(tmpDir, { docId: 'd1', captureId: 'tsk-x' });
    }, /doc\.attest: doc 'd1' is retired/);

    registerTopicStore(tmpDir, { topicId: 't2', purposeSlug: 'topic-two' });
    registerDocStore(tmpDir, { docId: 'd2', topicId: 't2', role: 'guide', currentPath: 'docs/t2/guide.md', docLifecycle: 'active' });
    retireTopicStore(tmpDir, { topicId: 't2' });

    assert.throws(() => {
      attestDocStore(tmpDir, { docId: 'd2', captureId: 'tsk-y' });
    }, /is retired/);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('doc.register never moves lifecycle on an existing docId except the reserved -> provisional bridge', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'topic-one' });

    // The one legitimate register-driven transition: reserve creates the
    // slot, register with real content advances it to provisional.
    reserveDocStore(tmpDir, { topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md', docId: 'd1' });
    registerDocStore(tmpDir, { topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md', docId: 'd1', docLifecycle: 'provisional' });
    let view = rebuild(tmpDir);
    assert.equal(view.docs.d1.docLifecycle, 'provisional');

    promoteDocStore(tmpDir, { docId: 'd1' });
    view = rebuild(tmpDir);
    assert.equal(view.docs.d1.docLifecycle, 'active');

    // Bare re-register with no --lifecycle must NOT silently demote an
    // active doc back to provisional.
    registerDocStore(tmpDir, { topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md', docId: 'd1' });
    view = rebuild(tmpDir);
    assert.equal(view.docs.d1.docLifecycle, 'active', 'omitting --lifecycle on re-register must preserve the current lifecycle');

    // An explicit lifecycle that disagrees with the current one (outside
    // the reserved -> provisional bridge) must be refused, not silently
    // applied -- doc.promote/supersede/retire are the only doors.
    assert.throws(() => {
      registerDocStore(tmpDir, { topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md', docId: 'd1', docLifecycle: 'provisional' });
    }, /register cannot change lifecycle/);

    // Resurrecting a retired/superseded doc back to active through
    // register must also be refused.
    retireDocStore(tmpDir, { docId: 'd1' });
    view = rebuild(tmpDir);
    assert.equal(view.docs.d1.docLifecycle, 'retired');
    assert.throws(() => {
      registerDocStore(tmpDir, { topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md', docId: 'd1', docLifecycle: 'active' });
    }, /register cannot change lifecycle/);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('doc.attest rejects a superseded doc the same way it rejects a retired one', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'topic-one' });
    registerDocStore(tmpDir, { docId: 'd1', topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md', docLifecycle: 'active' });
    supersedeDocStore(tmpDir, { docId: 'd1' });

    assert.throws(() => {
      attestDocStore(tmpDir, { docId: 'd1', captureId: 'tsk-x' });
    }, /doc\.attest: doc 'd1' is superseded/);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('topic.merge refuses a non-active target; topic.split refuses a non-active source', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 'source', purposeSlug: 'source-topic' });
    registerTopicStore(tmpDir, { topicId: 'target', purposeSlug: 'target-topic' });
    retireTopicStore(tmpDir, { topicId: 'target' });

    // Merging into a retired target must be refused -- otherwise the
    // source's docs move onto a topic that can never be written to again.
    assert.throws(() => {
      mergeTopicStore(tmpDir, { sourceTopicIds: ['source'], targetTopicId: 'target' });
    }, /topic\.merge: target topic 'target' is 'retired', must be 'active'/);

    // Splitting an already-retired topic must be refused -- it would
    // create a new active successor out of an ended lineage.
    registerTopicStore(tmpDir, { topicId: 'old', purposeSlug: 'old-topic' });
    retireTopicStore(tmpDir, { topicId: 'old' });
    assert.throws(() => {
      splitTopicStore(tmpDir, { topicId: 'old', newTopics: [{ topicId: 'a', purposeSlug: 'a' }, { topicId: 'b', purposeSlug: 'b' }] });
    }, /topic\.split: source topic 'old' is 'retired', must be 'active'/);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('topic.retire fails closed on a nonexistent topicId instead of a silent no-op', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    assert.throws(() => {
      retireTopicStore(tmpDir, { topicId: 'does-not-exist' });
    }, /topic\.retire: topic 'does-not-exist' not found/);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('doc.supersede validates supersededBy -- refuses missing, self, and dead-doc targets', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'topic-one' });
    registerDocStore(tmpDir, { docId: 'd1', topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md', docLifecycle: 'active' });
    registerDocStore(tmpDir, { docId: 'd-dead', topicId: 't1', role: 'pitfall', currentPath: 'docs/t1/pitfall.md', docLifecycle: 'active' });
    retireDocStore(tmpDir, { docId: 'd-dead' });

    assert.throws(() => {
      supersedeDocStore(tmpDir, { docId: 'd1', supersededBy: 'does-not-exist' });
    }, /doc\.supersede: supersededBy doc 'does-not-exist' not found/);

    assert.throws(() => {
      supersedeDocStore(tmpDir, { docId: 'd1', supersededBy: 'd1' });
    }, /doc\.supersede: doc 'd1' cannot be supersededBy itself/);

    assert.throws(() => {
      supersedeDocStore(tmpDir, { docId: 'd1', supersededBy: 'd-dead' });
    }, /doc\.supersede: supersededBy doc 'd-dead' is 'retired' — must be a live doc, not another dead one/);
    let view = rebuild(tmpDir);
    assert.equal(view.docs.d1.docLifecycle, 'active', 'every refused supersede above must not have mutated d1');

    // Real sequencing: the replacement doc can only be registered once d1's
    // own (topicId, role) slot is freed, so supersede first (no pointer
    // yet), register the successor, then supersede again (idempotent
    // re-supersede) to attach the now-real supersededBy pointer.
    supersedeDocStore(tmpDir, { docId: 'd1' });
    registerDocStore(tmpDir, { docId: 'd2', topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide2.md', docLifecycle: 'provisional' });
    supersedeDocStore(tmpDir, { docId: 'd1', supersededBy: 'd2' });
    view = rebuild(tmpDir);
    assert.equal(view.docs.d1.docLifecycle, 'superseded');
    assert.equal(view.docs.d1.supersededBy, 'd2');
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('doc.supersede refuses a supersededBy target whose doc lifecycle is live but whose OWN topic is retired', () => {
  // src/report/knowledge-resolver.mjs's own "live" is doc-live AND
  // topic-active -- a successor passing only the doc-lifecycle check
  // would still never be resolvable by any reader, the same "write
  // something no reader can use" shape assertTopicWritable already
  // closes elsewhere in this reducer.
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'topic-one' });
    registerTopicStore(tmpDir, { topicId: 't2', purposeSlug: 'topic-two' });
    registerDocStore(tmpDir, { docId: 'd1', topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md', docLifecycle: 'active' });
    registerDocStore(tmpDir, { docId: 'd2', topicId: 't2', role: 'guide', currentPath: 'docs/t2/guide.md', docLifecycle: 'active' });
    retireTopicStore(tmpDir, { topicId: 't2' });
    // d2 itself is still 'active' -- topic.retire never force-retires its
    // own docs -- but its topic is now retired.

    assert.throws(() => {
      supersedeDocStore(tmpDir, { docId: 'd1', supersededBy: 'd2' });
    }, /doc\.supersede: supersededBy doc 'd2' is under topic 't2', which is 'retired' \(not active\)/);

    const view = rebuild(tmpDir);
    assert.equal(view.docs.d1.docLifecycle, 'active', 'a refused supersede must not have mutated d1');
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('doc.mark-rendered fails closed on a doc that is not reserved, instead of a silent no-op', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'topic-one' });
    registerDocStore(tmpDir, { docId: 'd1', topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md', docLifecycle: 'provisional' });

    assert.throws(() => {
      markDocRenderedStore(tmpDir, { docId: 'd1' });
    }, /doc\.mark-rendered: doc 'd1' is 'provisional', must be 'reserved'/);

    const view = rebuild(tmpDir);
    assert.equal(view.docs.d1.docLifecycle, 'provisional', 'a refused mark-rendered must not have moved the state');
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('doc.demote moves an active doc back to provisional; refuses any other lifecycle', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'topic-one' });
    registerDocStore(tmpDir, { docId: 'd1', topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md', docLifecycle: 'active' });

    demoteDocStore(tmpDir, { docId: 'd1' });
    let view = rebuild(tmpDir);
    assert.equal(view.docs.d1.docLifecycle, 'provisional');

    assert.throws(() => {
      demoteDocStore(tmpDir, { docId: 'd1' });
    }, /doc\.demote: doc 'd1' is 'provisional', must be 'active'/);

    registerTopicStore(tmpDir, { topicId: 't2', purposeSlug: 'topic-two' });
    registerDocStore(tmpDir, { docId: 'd2', topicId: 't2', role: 'guide', currentPath: 'docs/t2/guide.md', docLifecycle: 'reserved' });
    assert.throws(() => {
      demoteDocStore(tmpDir, { docId: 'd2' });
    }, /doc\.demote: doc 'd2' is 'reserved', must be 'active'/);
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('doc.demote refuses under a retired topic, same as reserve/register/mark-rendered/promote', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'dead-topic' });
    // Doc reaches 'active' while the topic is still active -- topic.retire
    // never force-retires its docs, so this is the real repro shape: an
    // active doc left in place under a topic retired directly afterward.
    registerDocStore(tmpDir, { docId: 'd1', topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md', docLifecycle: 'active' });
    retireTopicStore(tmpDir, { topicId: 't1' });

    assert.throws(() => {
      demoteDocStore(tmpDir, { docId: 'd1' });
    }, /is retired/);

    const view = rebuild(tmpDir);
    assert.equal(view.docs.d1.docLifecycle, 'active', 'a refused demote must not have moved the state');
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('topic.register/rename/split refuse a path-traversal or multi-segment purposeSlug/topicId', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);

    for (const bad of ['../evil', 'a/b', '..', '.']) {
      assert.throws(() => {
        registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: bad });
      }, /must be a safe single path segment/, `purposeSlug ${JSON.stringify(bad)} must be refused`);
    }
    for (const bad of ['../evil-topic', 'a/b']) {
      assert.throws(() => {
        registerTopicStore(tmpDir, { topicId: bad, purposeSlug: 'ok' });
      }, /must be a safe single path segment/, `topicId ${JSON.stringify(bad)} must be refused`);
    }

    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'ok-topic' });
    assert.throws(() => {
      renameTopicStore(tmpDir, { topicId: 't1', newPurposeSlug: '../escape' });
    }, /must be a safe single path segment/);

    assert.throws(() => {
      splitTopicStore(tmpDir, { topicId: 't1', newTopics: [{ topicId: '../evil', purposeSlug: 'ok' }, { topicId: 't2', purposeSlug: 'ok2' }] });
    }, /must be a safe single path segment/);
    assert.throws(() => {
      splitTopicStore(tmpDir, { topicId: 't1', newTopics: [{ topicId: 't2', purposeSlug: '../escape' }, { topicId: 't3', purposeSlug: 'ok2' }] });
    }, /must be a safe single path segment/);

    const view = rebuild(tmpDir);
    assert.equal(view.topics.t1.purposeSlug, 'ok-topic', 'no refused mutation must have taken effect');
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('doc.reserve/register/path-move refuse a path-traversal, absolute, or out-of-docs currentPath, and an unsafe role', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'topic-one' });

    const badPaths = ['docs/../evil/guide.md', 'docs/ok/../escape.md', '/etc/passwd', 'docs\\evil\\guide.md', 'not-under-docs/guide.md'];
    for (const bad of badPaths) {
      assert.throws(() => {
        reserveDocStore(tmpDir, { topicId: 't1', role: 'guide', currentPath: bad });
      }, /must (be a non-empty string|not contain backslashes|be repo-relative|live under 'docs\/'|not contain '\.', '\.\.')/, `currentPath ${JSON.stringify(bad)} must be refused`);
    }

    for (const badRole of ['../evil', 'a/b']) {
      assert.throws(() => {
        reserveDocStore(tmpDir, { topicId: 't1', role: badRole, currentPath: 'docs/t1/guide.md' });
      }, /must be a safe single path segment/, `role ${JSON.stringify(badRole)} must be refused`);
    }

    reserveDocStore(tmpDir, { topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md', docId: 'd1' });
    assert.throws(() => {
      moveDocPathStore(tmpDir, { docId: 'd1', newPath: 'docs/../evil/guide.md' });
    }, /must not contain '\.', '\.\.'/);

    const view = rebuild(tmpDir);
    assert.equal(view.docs.d1.currentPath, 'docs/t1/guide.md', 'a refused path-move must not have moved the doc');
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('topic.split refuses a live doc left unassigned by every successor\'s rolesToMove, and a role duplicated across successors', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'source-topic' });
    registerDocStore(tmpDir, { docId: 'd-guide', topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md', docLifecycle: 'active' });
    registerDocStore(tmpDir, { docId: 'd-pitfall', topicId: 't1', role: 'pitfall', currentPath: 'docs/t1/pitfall.md', docLifecycle: 'provisional' });

    // 'pitfall' is never listed in any successor's rolesToMove -- it would
    // be stranded under the now-retired source topic.
    assert.throws(() => {
      splitTopicStore(tmpDir, {
        topicId: 't1',
        newTopics: [{ topicId: 't2', purposeSlug: 'reclaim', rolesToMove: ['guide'] }, { topicId: 't3', purposeSlug: 'cleanup' }],
      });
    }, /1 live doc\(s\) under source topic 't1' are not assigned.*d-pitfall \(role 'pitfall'\)/);

    let view = rebuild(tmpDir);
    assert.equal(view.topics.t1.status, 'active', 'a refused split must not have retired the source');
    assert.equal(view.docs['d-guide'].topicId, 't1');

    // Same role listed in two DIFFERENT successors' rolesToMove.
    assert.throws(() => {
      splitTopicStore(tmpDir, {
        topicId: 't1',
        newTopics: [
          { topicId: 't2', purposeSlug: 'reclaim', rolesToMove: ['guide', 'pitfall'] },
          { topicId: 't3', purposeSlug: 'cleanup', rolesToMove: ['pitfall'] },
        ],
      });
    }, /role 'pitfall' is listed in more than one successor's rolesToMove/);

    view = rebuild(tmpDir);
    assert.equal(view.topics.t1.status, 'active', 'a refused split must not have retired the source');

    // A correct assignment (every live doc covered exactly once) succeeds.
    splitTopicStore(tmpDir, {
      topicId: 't1',
      newTopics: [
        { topicId: 't2', purposeSlug: 'reclaim', rolesToMove: ['guide'] },
        { topicId: 't3', purposeSlug: 'cleanup', rolesToMove: ['pitfall'] },
      ],
    });
    view = rebuild(tmpDir);
    assert.equal(view.topics.t1.status, 'retired');
    assert.equal(view.docs['d-guide'].topicId, 't2');
    assert.equal(view.docs['d-pitfall'].topicId, 't3');
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test('capture.handoff records the material handed to an existing request item and refuses an incomplete or dangling record', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    addWork(tmpDir, { id: 'request-1', title: 'Admit a claim', kind: 'task', status: 'todo', deps: [], risk: 'light', refs: [], verify: 'npm test' });
    const locate = {
      query: 'reclaim keeps the branch',
      candidates: [{ path: 'docs/worktree/guide.md', section: 'Reclaim > Branches', why_not: 'covers deletion, not keeping' }],
      places: ['docs/worktree/'],
    };
    const record = { captureId: 'retro-1', requestId: 'request-1', claim: 'Reclaim keeps the branch.', material: 'Drafted text.', locate };

    for (const field of ['captureId', 'requestId', 'claim', 'material']) {
      assert.throws(() => handoffCaptureStore(tmpDir, { ...record, [field]: '  ' }), new RegExp(`capture\\.handoff requires ${field}`));
    }
    assert.throws(() => handoffCaptureStore(tmpDir, { ...record, locate: { candidates: [] } }), /capture\.handoff requires locate\.query/);
    assert.throws(() => handoffCaptureStore(tmpDir, { ...record, locate: undefined }), /capture\.handoff requires locate\.query/);
    assert.throws(
      () => handoffCaptureStore(tmpDir, { ...record, locate: { query: 'q', candidates: [{ path: 'docs/a.md' }] } }),
      /locate\.candidates\[0\] requires why_not/,
    );
    assert.throws(() => handoffCaptureStore(tmpDir, { ...record, requestId: 'no-such-item' }), /request item 'no-such-item' is not an existing work item/);
    assert.equal(rebuild(tmpDir).handoffsByCapture, undefined, 'a refused handoff writes nothing');

    handoffCaptureStore(tmpDir, record);
    handoffCaptureStore(tmpDir, { ...record, claim: 'A second claim.', locate: { query: 'second claim' } });
    const handoffs = rebuild(tmpDir).handoffsByCapture['retro-1'];
    assert.equal(handoffs.length, 2, 'one item may hand off several claims');
    assert.deepEqual(
      { requestId: handoffs[0].requestId, claim: handoffs[0].claim, material: handoffs[0].material, locate: handoffs[0].locate },
      { requestId: 'request-1', claim: 'Reclaim keeps the branch.', material: 'Drafted text.', locate },
      'section and places are kept as given',
    );
    assert.deepEqual(handoffs[1].locate, { query: 'second claim', candidates: [] }, 'an empty candidate list is valid with a query');
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

// The host's `fgos knowledge handoff` accepts a backlog row as the request item and judges it at its own door.
// No other test folds a handoff whose request the stream never added: the case above proves only that the Node
// store door refuses one.
test('a recorded handoff whose request item is not a work item of the stream still folds', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    appendKnowledgeEvent(tmpDir, 'capture.handoff', {
      captureId: 'retro-1', requestId: 'p-backlogrow1', claim: 'A claim.', material: 'Text.', locate: { query: 'q', candidates: [] },
    });
    assert.equal(rebuild(tmpDir).handoffsByCapture['retro-1'][0].requestId, 'p-backlogrow1');
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

// The writer's locate decision rides the events the registry already holds: grow on
// doc.attest, create or no-place on capture.handoff. Appended through the store's
// event door so the reducer, not a wrapper, is what these cases prove.
test('the writer locate decision is recorded on attest (grow) and handoff (create or no-place), with its mentions checked on both', () => {
  const tmpDir = initializeWorkRepository(fs.mkdtempSync(path.join(os.tmpdir(), 'fgos-knowledge-test-')));
  try {
    initStore(tmpDir);
    registerTopicStore(tmpDir, { topicId: 't1', purposeSlug: 'topic-one' });
    registerDocStore(tmpDir, { docId: 'd1', topicId: 't1', role: 'guide', currentPath: 'docs/t1/guide.md', docLifecycle: 'active' });
    addWork(tmpDir, { id: 'request-1', title: 'Admit a claim', kind: 'task', status: 'todo', deps: [], risk: 'light', refs: [], verify: 'npm test' });
    const mentions = [
      { path: 'docs/t1/other.md', section: 'Reclaim', missedBySearch: true, handling: 'updated' },
      { path: 'docs/t1/third.md', missedBySearch: false, handling: 'too-common', note: 'the term is a common word' },
    ];
    const grow = {
      query: 'reclaim keeps the branch',
      candidates: [
        { path: 'docs/t1/guide.md', section: 'Reclaim' },
        { path: 'docs/t1/other.md', why_not: 'states deletion only' },
      ],
      mentions,
    };

    // attest without a locate replays as before
    appendKnowledgeEvent(tmpDir, 'doc.attest', { docId: 'd1', captureId: 'retro-0' });
    assert.equal(rebuild(tmpDir).attestsByCapture, undefined);

    // a candidate other than the grown document needs why_not
    assert.throws(
      () => appendKnowledgeEvent(tmpDir, 'doc.attest', { docId: 'd1', captureId: 'retro-1', locate: { query: 'q', candidates: [{ path: 'docs/t1/other.md' }] } }),
      /doc\.attest: locate\.candidates\[0\] requires why_not/,
    );
    appendKnowledgeEvent(tmpDir, 'doc.attest', { docId: 'd1', captureId: 'retro-1', locate: grow });
    const [attest] = rebuild(tmpDir).attestsByCapture['retro-1'];
    assert.equal(attest.decision, 'grow');
    assert.equal(attest.docId, 'd1');
    assert.deepEqual(attest.locate, grow, 'candidates and mentions are kept as given');

    const handoff = { captureId: 'retro-2', requestId: 'request-1', claim: 'A claim.', material: 'Text.', locate: { query: 'q', candidates: [] } };
    appendKnowledgeEvent(tmpDir, 'capture.handoff', handoff);
    appendKnowledgeEvent(tmpDir, 'capture.handoff', { ...handoff, decision: 'no-place', locate: { query: 'q', candidates: [], mentions } });
    const handoffs = rebuild(tmpDir).handoffsByCapture['retro-2'];
    assert.deepEqual(handoffs.map((h) => h.decision), ['create', 'no-place'], 'an event without a decision reads as create');
    assert.deepEqual(handoffs[1].locate.mentions, mentions);
    assert.throws(() => appendKnowledgeEvent(tmpDir, 'capture.handoff', { ...handoff, decision: 'grow' }), /decision must be create or no-place/);

    for (const [event, base] of [
      ['doc.attest', { docId: 'd1', captureId: 'retro-3' }],
      ['capture.handoff', handoff],
    ]) {
      const refuse = (mention, pattern) => assert.throws(
        () => appendKnowledgeEvent(tmpDir, event, { ...base, locate: { query: 'q', candidates: [], mentions: [mention] } }),
        pattern,
        `${event}: ${JSON.stringify(mention)}`,
      );
      refuse({ path: 'docs/a.md', missedBySearch: false }, /locate\.mentions\[0\] \(docs\/a\.md\) requires handling/);
      refuse({ path: 'docs/a.md', missedBySearch: false, handling: 'ignored' }, /\(docs\/a\.md\) requires handling/);
      refuse({ path: 'docs/a.md', missedBySearch: false, handling: 'too-common' }, /\(docs\/a\.md\) handling too-common requires note/);
    }
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});
